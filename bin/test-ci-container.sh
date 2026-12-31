# shellcheck shell=sh
# Sourced by bin/test-ci-local to share its assertions and temporary directory.
# All signatures use disposable keys. No real registry or container engine is used.

# Container supply-chain pin checks (spec/containerization-with-podman rule 4)
(
    check_container="$REPO_ROOT/bin/check-container-pins"
    "$check_container" || fail "the repository's own container supply-chain files"

    cf="$TMP_BASE/Containerfile.bad"
    ci="$TMP_BASE/.containerignore.bad"
    sc="$TMP_BASE/script.bad"
    wf="$TMP_BASE/workflow.bad"

    printf '*\n!Cargo.toml\n' > "$ci"
    cat > "$cf" <<'EOF'
ARG BASE_IMAGE=registry.fedoraproject.org/fedora@sha256:d6fed9d867dfa666f09fb8b1a2447b8e80bc63fefd59c6b2e1860232f19605e3 # Fedora 45
FROM ${BASE_IMAGE} AS build
FROM scratch
USER 65532:65532
ENTRYPOINT ["/usr/bin/loinc"]
EOF
    "$check_container" --containerfile "$cf" --containerignore "$ci" || fail "valid Containerfile fixture rejected"

    printf 'IMG="example.org/db:1"\n' > "$sc"
    if "$check_container" --script "$sc" >"$sc.log" 2>&1; then fail "unpinned IMG"; fi
    assert_contains "$(cat "$sc.log")" "image variable" "image assignment"

    # Missing deny-by-default wildcard in .containerignore.
    printf 'target/\n' > "$ci"
    if "$check_container" --containerfile "$cf" --containerignore "$ci" >/dev/null 2>&1; then
        fail ".containerignore without leading '*' must be refused"
    fi
    printf '*\n' > "$ci"

    # Unpinned base image, root USER, shell ENTRYPOINT, secret ARG.
    for bad in \
        'FROM registry.fedoraproject.org/fedora:45
FROM scratch
USER 65532:65532
ENTRYPOINT ["/usr/bin/loinc"]' \
        'FROM scratch
USER 0:0
ENTRYPOINT ["/usr/bin/loinc"]' \
        'FROM scratch
USER 65532:65532
ENTRYPOINT /usr/bin/loinc' \
        'ARG API_TOKEN=nope
FROM scratch
USER 65532:65532
ENTRYPOINT ["/usr/bin/loinc"]'; do
        printf '%s\n' "$bad" > "$cf"
        if "$check_container" --containerfile "$cf" --containerignore "$ci" >/dev/null 2>&1; then
            fail "invalid Containerfile fixture must be refused: $bad"
        fi
    done

    printf 'FROM scratch AS builder\nUSER 65532:65532\nFROM scratch\nENTRYPOINT ["loinc"]\n' > "$cf"
    if "$check_container" --containerfile "$cf" >"$cf.log" 2>&1; then fail "inherited builder USER"; fi
    assert_contains "$(cat "$cf.log")" "final USER" "stage-local USER"
    printf 'services:\n  db:\n    image: example.org/db:1\n' > "$wf"
    if "$check_container" --workflow "$wf" >"$wf.log" 2>&1; then fail "unpinned service"; fi
    assert_contains "$(cat "$wf.log")" "image must be digest-pinned" "service pin"
    printf 'podman run --rm example.org/db:1\n' > "$sc"
    if "$check_container" --script "$sc" >"$sc.log" 2>&1; then fail "unpinned run"; fi
    assert_contains "$(cat "$sc.log")" "image must be digest-pinned" "literal image pin"

    # Forbidden registry and action in scripts/workflows.
    bad_reg="doc""ker.io/library/alpine:3.20"
    printf 'IMG=%s\n' "$bad_reg" > "$sc"
    if "$check_container" --script "$sc" >/dev/null 2>&1; then
        fail "script referencing forbidden registry must be refused"
    fi
    bad_act="doc""ker/build-push-action"
    printf '      - uses: %s@%s # v6.0.0\n' "$bad_act" "$(printf 'a%.0s' $(seq 40))" > "$wf"
    if "$check_container" --workflow "$wf" >/dev/null 2>&1; then
        fail "workflow using forbidden action must be refused"
    fi
)
pass "bin/check-container-pins enforces Podman supply-chain rules"

# A newer base image digest fails the check (spec/containerization-with-podman rule 8).
(
    mkdir -p "$TMP_BASE/pins/bin"
    cp "$REPO_ROOT/bin/update-container-pins" "$TMP_BASE/pins/bin/"
    cat > "$TMP_BASE/pins/bin/curl" <<'EOF'
#!/bin/sh
case "$1" in
    -fsSI) echo "docker-content-digest: sha256:newer" ;;
    *) echo '{"token":"t"}' ;;
esac
EOF
    chmod +x "$TMP_BASE/pins/bin/curl"
    if PATH="$TMP_BASE/pins/bin:$PATH" "$TMP_BASE/pins/bin/update-container-pins" --check >"$TMP_BASE/pins/log" 2>&1; then
        fail "a stale digest pin passed the check"
    fi
    assert_contains "$(cat "$TMP_BASE/pins/log")" "5 digest update(s) available" "stale pins"
)
pass "bin/update-container-pins fails on a stale pin"

# Container vulnerability scan coverage and exception gates (spec/containerization-with-podman rule 6)
(
    mkdir -p "$TMP_BASE/policy/bin" "$TMP_BASE/policy/target/container"
    cd "$TMP_BASE/policy"
    cp "$REPO_ROOT"/bin/scan-container "$REPO_ROOT"/bin/container-sbom bin/
    cp "$REPO_ROOT/Cargo.lock" "$REPO_ROOT/Cargo.toml" .
    echo '{"count":1,"vulnerabilities":[{"cveID":"CVE-2099-0003"}]}' > target/container/kev.json
    mock_bin="$TMP_BASE/mock-trivy"
    mkdir -p "$mock_bin"
    cat > "$mock_bin/trivy" <<'EOF'
#!/bin/sh
cat "$MOCK_TRIVY_JSON"
EOF
    printf '#!/bin/sh\necho "$*" >> "$MOCK_AUDIT_CALLS"\nexit "${MOCK_AUDIT_STATUS:-0}"\n' > "$mock_bin/cargo-audit"
    chmod +x "$mock_bin/trivy" "$mock_bin/cargo-audit"
    export MOCK_AUDIT_CALLS="$TMP_BASE/audit-calls"
    # A CARGO_HOME with an advisory database, so an offline audit runs.
    export CARGO_HOME="$TMP_BASE/cargo-home"
    mkdir -p "$CARGO_HOME/advisory-db"
    report="$TMP_BASE/trivy.json"
    exc="$TMP_BASE/exceptions.json"
    printf '{"exceptions":[]}\n' > "$exc"

    # Zero-package report must be rejected (coverage check).
    printf '{"Results":[{"Type":"cargo","Packages":[]}]}\n' > "$report"
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "zero-package scanner report must fail coverage check"
    fi

    pkgs=$(bin/container-sbom | jq -c '[.components[]|{Name:.name,Version:.version}]')
    for change in 'map(.Name="other")' '.[0]=.[1]' '.[0].Version="0.0.0"'; do
        bad=$(echo "$pkgs" | jq -c "$change")
        printf '{"Results":[{"Type":"cargo","Packages":%s}]}\n' "$bad" > "$report"
        if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >log 2>&1; then
            fail "accepted incomplete lock coverage"
        fi
        assert_contains "$(cat log)" "missing locked packages: anstyle@" "identify missing package"
    done

    # Complete lockfile report passes.
    printf '{"Results":[{"Type":"cargo","Packages":%s,"Vulnerabilities":[]}]}\n' "$pkgs" > "$report"
    PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null || fail "clean 8-package report should pass"

    # cargo-audit's verdict counts, and it can be required.
    grep -q '^audit ' "$MOCK_AUDIT_CALLS" || fail "cargo-audit was not run"
    if PATH="$mock_bin:$PATH" MOCK_AUDIT_STATUS=1 MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "a cargo-audit failure was ignored"
    fi
    mkdir "$TMP_BASE/mock-no-audit"
    cp "$mock_bin/trivy" "$TMP_BASE/mock-no-audit/"
    no_audit=$TMP_BASE/mock-no-audit:$(printf '%s' "$PATH" | tr ':' '\n' | while read -r d; do
        [ -x "$d/cargo-audit" ] || printf '%s:' "$d"
    done)
    PATH="$no_audit" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >log 2>&1 || fail "cargo-audit is optional by default"
    assert_contains "$(cat log)" "cargo-audit not installed" "say what was skipped"
    if PATH="$no_audit" REQUIRE_CARGO_AUDIT=1 MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >log 2>&1; then
        fail "a required cargo-audit was missing"
    fi
    assert_contains "$(cat log)" "cargo-audit is required" "missing required audit"

    # Fixable HIGH must be blocked even when listed in exceptions.
    printf '{"exceptions":[{"id":"CVE-2099-0001","reason":"test","owner":"sec","mitigation":"none","expires":"2099-12-31"}]}\n' > "$exc"
    printf '{"Results":[{"Type":"cargo","Packages":%s,"Vulnerabilities":[{"VulnerabilityID":"CVE-2099-0001","Severity":"HIGH","FixedVersion":"1.2.3","PkgName":"clap","InstalledVersion":"1.2.2"}]}]}\n' "$pkgs" > "$report"
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "fixable HIGH must be blocked even with exception"
    fi

    # Join a CVE and a RustSec vendor alias to the CISA fixture.
    printf '{"Results":[{"Type":"cargo","Packages":%s,"Vulnerabilities":[{"VulnerabilityID":"CVE-2099-0003","Severity":"MEDIUM","PkgName":"clap","InstalledVersion":"1.2.2"}]}]}\n' "$pkgs" > "$report"
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "KEV must be blocked even with exception"
    fi

    sed 's/"VulnerabilityID":"CVE-2099-0003"/"VulnerabilityID":"RUSTSEC-2099-0001","VendorIDs":["CVE-2099-0003"]/' "$report" > aliases
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$PWD/aliases" bin/scan-container --offline --exceptions "$exc" >log 2>&1; then
        fail "known exploited vendor alias was accepted"
    fi
    assert_contains "$(cat log)" "KEV: RUSTSEC" "alias came from catalog"
    # Unfixable HIGH without exception must be blocked.
    printf '{"exceptions":[]}\n' > "$exc"
    printf '{"Results":[{"Type":"cargo","Packages":%s,"Vulnerabilities":[{"VulnerabilityID":"CVE-2099-0002","Severity":"HIGH","PkgName":"clap","InstalledVersion":"1.2.2"}]}]}\n' "$pkgs" > "$report"
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "unfixable HIGH without exception must be blocked"
    fi

    # Expired exception must be rejected.
    printf '{"exceptions":[{"id":"CVE-2099-0002","reason":"test","owner":"sec","mitigation":"none","expires":"2020-01-01"}]}\n' > "$exc"
    if PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null 2>&1; then
        fail "expired exception must be rejected"
    fi

    # Valid unexpired exception accepts unfixable HIGH.
    printf '{"exceptions":[{"id":"CVE-2099-0002","reason":"upstream pending","owner":"sec","mitigation":"isolated","expires":"2099-12-31"}]}\n' > "$exc"
    PATH="$mock_bin:$PATH" MOCK_TRIVY_JSON="$report" bin/scan-container --offline --exceptions "$exc" >/dev/null || fail "valid unexpired exception should accept unfixable HIGH"
)
pass "bin/scan-container enforces coverage and exception gates"

# Container scan and publication (spec/containerization-with-podman rules 6 and 7)
(
    vdir="$TMP_BASE/oci-verify"
    bundle="$vdir/bundle"
    arc_root="$vdir/arc"
    mkdir -p "$bundle" "$arc_root/blobs/sha256" "$vdir/keys" "$vdir/wrong-keys"

    openssl genpkey -algorithm ED25519 -out "$vdir/keys/rel.key.pem" >/dev/null 2>&1
    openssl pkey -in "$vdir/keys/rel.key.pem" -pubout -out "$vdir/keys/rel.pub.pem" >/dev/null 2>&1
    openssl genpkey -algorithm ED25519 -out "$vdir/wrong-keys/other.key.pem" >/dev/null 2>&1
    openssl pkey -in "$vdir/wrong-keys/other.key.pem" -pubout -out "$vdir/wrong-keys/other.pub.pem" >/dev/null 2>&1
    cp "$vdir/keys/rel.pub.pem" "$bundle/signer.pub.pem"

    # Run the real Make target, verifier and scan policy with no network or engine.
    cd "$vdir"
    mkdir -p bin spec/containerization-with-podman target/container/old
    cp "$REPO_ROOT/Makefile" "$REPO_ROOT/Cargo.lock" .
    cp "$REPO_ROOT/Containerfile" "$REPO_ROOT/rust-toolchain.toml" .
    for script in scan-container verify-container make-container publish-container container-sbom container-image.sh rescan-container test-container-runtime; do
        cp "$REPO_ROOT/bin/$script" bin/
    done
    mkdir inputs
    cat >bin/curl <<'EOF'
#!/bin/sh
while [ "$1" != -o ]; do shift; done
echo '{"count":1,"vulnerabilities":[{"cveID":"CVE-2099-0003"}]}' > "$2"
EOF
    chmod +x bin/curl
    printf '[workspace.package]\nversion = "9.9.9"\n' > Cargo.toml
    printf '{"exceptions":[]}\n' > spec/containerization-with-podman/exceptions.json
    touch target/container/old/stale.oci.tar
    export PATH="$vdir/bin:$PATH" CONTAINER_ENGINE="$vdir/bin/podman"
    export calls="$vdir/calls" clean="$vdir/clean.json"
    # The build inputs are a Git checkout of their own (rule 5). Hooks export
    # variables that would point Git at the real repository instead.
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_PREFIX
    export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
    printf '*\n!loinc-core/**\n**/*.pem\n' > .containerignore
    mkdir -p loinc-core/src
    echo '// committed' > loinc-core/src/lib.rs
    git init -q
    git add -f Cargo.toml Cargo.lock Containerfile .containerignore rust-toolchain.toml loinc-core
    git -c user.name=test -c user.email=test@example.invalid commit -qm inputs
    commit=$(git rev-parse HEAD)
    awk -F '"' '/^name = / { name=$2 } /^version = "/ { print name, $2 }' Cargo.lock |
        jq -Rn '[inputs | split(" ") | {Name:.[0],Version:.[1]}] | {Results:[{Type:"cargo",Packages:.}]}' > "$clean"
    cat > bin/trivy <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    fs) target=$2 ;;
    image)
        [ "$2" = --input ]
        manifest=$(jq -r '.manifests[0].digest' "$3/index.json")
        config=$(jq -r '.config.digest' "$3/blobs/sha256/${manifest#sha256:}")
        target=$(jq -r '.architecture' "$3/blobs/sha256/${config#sha256:}")
        ;;
    *) exit 2 ;;
esac
echo "$target" >> "$calls"
case "$target-${failure:-}" in
    Cargo.lock-policy-lock|arm64-policy) jq '.Results[0].Vulnerabilities=[{VulnerabilityID:"CVE-2099-0001",Severity:"HIGH",FixedVersion:"1.0"}]' "$clean" ;;
    arm64-duplicate) jq '.Results[0].Packages[0]=.Results[0].Packages[1]' "$clean" ;;
    arm64-error) echo "scanner unavailable" >&2; exit 1 ;;
    arm64-empty) exit 0 ;;
    arm64-rebuild) printf 'replaced' > "$source_archive"; cat "$clean" ;;
    *) cat "$clean" ;;
esac
EOF
    cat > bin/podman <<'EOF'
#!/bin/sh
case "$1" in
    info) echo "${ROOTLESS:-true}" ;;
    image)
        case "$5" in
            localhost/*) printf '%064d\n' 2 ;; # substituted build cache
            *)
                [ "$5" = "$(cat loaded-id)" ] || exit 1
                if [ "${wrong_id:-0}" = 1 ]; then printf '%064d\n' 0; else echo "sha256:$5"; fi
                ;;
        esac
        ;;
    build) exit 0 ;;
    save) cp "${SAVE_ARCHIVE:-inputs/${5##*/}}" "$5" ;;
    load)
        echo "load ${3##*/}" >> "$calls"
        cmp "$3" "target/container/9.9.9/${3##*/}" || exit 1
        cp "inputs/${3##*/}.id" loaded-id || exit 1
        # Podman output varies by client. A tag here must never select the image.
        echo "Loaded image: localhost/stale:latest"
        ;;
    manifest)
        echo "manifest $2" >> "$calls"
        case "$2" in
            create)
                case "$3" in localhost/loinc-rust/publish:loinc-publish.*) ;; *) exit 1 ;; esac
                [ "${create_error:-0}" = 0 ] || exit 1
                echo "$3" > local-list ;;
            add) [ "$3" = "$(cat local-list)" ] && [ "$4" = "$(cat loaded-id)" ] ;;
            inspect)
                [ "$3" = "$(cat local-list)" ] || exit 1
                jq -s --arg change "${list_error:-}" '
                    reverse |
                    if $change == "digest" then .[0].digest = .[1].digest
                    elif $change == "platform" then .[0].platform.architecture = "amd64"
                    else . end | {manifests: .}
                ' inputs/*.descriptor ;;
            push) [ "$5" = "$(cat local-list)" ] && [ "$6" = "docker://example.invalid/loinc:9.9.9" ] ;;
            rm) [ "$3" = "$(cat local-list)" ] && rm local-list ;;
            *) exit 1 ;;
        esac
        ;;
    *) exit 2 ;;
esac
EOF
    cat >bin/skopeo <<'EOF'
#!/bin/sh
set -eu
case "$1" in
    --version) exit "${skopeo_status:-0}" ;;
    list-tags) echo '{"Tags":["latest","9.9.9"]}' ;;
    inspect)
        [ "$2" = --raw ]
        if [ "$#" = 4 ]; then
            [ "$3" = "--tls-verify=${expected_tls:-true}" ]
            echo "registry inspect" >> "$calls"
            shift
        fi
        [ "$3" = "docker://example.invalid/loinc:9.9.9" ]
        [ "${remote_error:-}" != unreadable ] || exit 1
        jq -s --arg change "${remote_error:-}" '
            if $change == "swapped" then [.[0].digest, .[1].digest] as $d |
                .[0].digest = $d[1] | .[1].digest = $d[0]
            elif $change == "one" then .[0:1]
            elif $change == "extra" then . + [.[0]]
            elif $change == "platform" then .[0].platform = .[1].platform
            elif $change == "os" then .[0].platform.os = "windows"
            elif $change == "digest" then .[0].digest = .[1].digest
            elif $change == "malformed" then .[0].digest = "sha256:bad"
            else reverse end | {manifests: .}
        ' inputs/*.descriptor
        if [ "${remote_error:-}" = multiple ]; then echo '{}'; fi ;;
    copy)
        if [ -n "${remote_error:-}" ]; then echo "unexpected download" >> "$calls"; fi
        [ "$2" = --preserve-digests ]
        for descriptor in inputs/*.descriptor; do
            digest=$(jq -r .digest "$descriptor")
            if [ "$3" = "docker://example.invalid/loinc@$digest" ]; then
                cp "${descriptor%.descriptor}" "${4#oci-archive:}"
                exit 0
            fi
        done
        exit 1 ;;
    *) exit 1 ;;
esac
EOF
    printf '#!/bin/sh\nexit 0\n' > bin/cargo-audit
    chmod +x bin/trivy bin/podman bin/cargo-audit bin/skopeo

    # Sign two distinct archives so that rejection of the last image exercises
    # the whole bundle before the publisher touches the manifest.
    printf 'layer-bytes' > "$vdir/layer.tar"
    layer_sha=$(sha256sum "$vdir/layer.tar" | awk '{ print $1 }')
    cp "$vdir/layer.tar" "$arc_root/blobs/sha256/$layer_sha"
    printf '{"imageLayoutVersion":"1.0.0"}' > "$arc_root/oci-layout"
    for arch in amd64 arm64; do
        name="loinc-9.9.9-linux-$arch.oci.tar"
        printf '{"os":"linux","architecture":"%s"}' "$arch" > "$vdir/cfg.json"
        cfg_sha=$(sha256sum "$vdir/cfg.json" | awk '{ print $1 }')
        echo "$cfg_sha" > "inputs/$name.id"
        cp "$vdir/cfg.json" "$arc_root/blobs/sha256/$cfg_sha"
        printf '{"schemaVersion":2,"config":{"digest":"sha256:%s"},"layers":[{"digest":"sha256:%s"}]}' "$cfg_sha" "$layer_sha" > "$vdir/manifest.json"
        man_sha=$(sha256sum "$vdir/manifest.json" | awk '{ print $1 }')
        printf '{"digest":"sha256:%s","platform":{"os":"linux","architecture":"%s"}}\n' "$man_sha" "$arch" > "inputs/$name.descriptor"
        cp "$vdir/manifest.json" "$arc_root/blobs/sha256/$man_sha"
        printf '{"schemaVersion":2,"manifests":[{"digest":"sha256:%s"}]}' "$man_sha" > "$arc_root/index.json"
        tar -cf "inputs/$name" -C "$arc_root" oci-layout index.json blobs
    done
    export CONTAINER_SIGNING_KEY="$vdir/keys/rel.key.pem"
    channel_name=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
    bin/make-container --arch all --output "$bundle" >/dev/null
    assert_eq "$commit" "$(jq -r '.predicate.buildDefinition.externalParameters.commit' "$bundle/loinc-9.9.9.provenance.intoto.json")" "signed commit"
    if bin/make-container --arch amd64 --output "$bundle" >output 2>&1; then
        fail "accepted stale arm64 artifact"
    fi
    assert_contains "$(cat output)" "unrelated artifact" "stale archive diagnostic"

    # rule 5. A signed build refuses inputs that are not in the commit.
    refuse_dirty() {
        if bin/make-container --arch amd64 --output dirty > output 2>&1; then
            fail "signed a build with $1"
        fi
        assert_contains "$(cat output)" "build inputs differ from HEAD" "$1"
        [ ! -e dirty ] || fail "began a build with $1"
    }
    echo '// edited' >> loinc-core/src/lib.rs
    refuse_dirty "an edited source file"
    git checkout -q loinc-core/src/lib.rs
    echo '// new' > loinc-core/src/new.rs
    refuse_dirty "an untracked source file"
    rm loinc-core/src/new.rs
    echo 'loinc-core/src/table.csv' > .git/info/exclude
    echo 'rows' > loinc-core/src/table.csv
    refuse_dirty "an ignored file in the build context"
    rm loinc-core/src/table.csv
    # An unsigned build may proceed, but says so.
    echo '// edited' >> loinc-core/src/lib.rs
    env -u CONTAINER_SIGNING_KEY bin/make-container --arch amd64 --output unsigned > /dev/null 2>&1
    assert_eq "$commit-dirty" "$(jq -r '.predicate.buildDefinition.externalParameters.commit' unsigned/*.provenance.intoto.json)" "unsigned dirty commit"
    git checkout -q loinc-core/src/lib.rs
    # The builder is recorded as observed, and a rootful one does not verify.
    (export ROOTLESS=false CONTAINER_ALLOW_ROOTFUL=1
        bin/make-container --arch amd64 --output rootful > /dev/null)
    assert_eq "podman/rootful/$channel_name" "$(jq -r '.predicate.runDetails.builder.id' rootful/*.provenance.intoto.json)" "rootful builder"
    if bin/verify-container --public-key keys/rel.pub.pem rootful > output 2>&1; then
        fail "verified a rootful build"
    fi
    assert_contains "$(cat output)" "signed build inputs" "rootful provenance"

    # rule 5. A substituted cache tag must not reach the build.
    channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
    printf '%064d\n' 1 > "target/container/cache-$channel.id"
    if bin/make-container --offline --arch amd64 --output offline > output 2>&1; then
        fail "offline cache substitution accepted"
    fi
    assert_contains "$(cat output)" "offline cache identity changed" "substituted cache"

    # Sign deliberately invalid metadata to isolate each inner check.
    resign() (
        cd "$bundle"
        sha256sum ./*.oci.tar ./*.sbom.cdx.json ./*.provenance.intoto.json > SHA256SUMS
        for file in SHA256SUMS *.provenance.intoto.json; do
            openssl pkeyutl -sign -inkey "$CONTAINER_SIGNING_KEY" -rawin -in "$file" -out "$file.sig"
        done
    )
    reject_metadata() {
        cp "$1" original
        jq "$2" original > "$1"
        resign
        if bin/verify-container --public-key keys/rel.pub.pem bundle >output 2>&1; then
            fail "accepted invalid $1"
        fi
        assert_contains "$(cat output)" "$3" "wrong verification failure"
        mv original "$1"
        resign
    }
    prov="$bundle/loinc-9.9.9.provenance.intoto.json"
    reject_metadata "$bundle/loinc-9.9.9.sbom.cdx.json" '.components |= map({})' "SBOM components"
    reject_metadata "$bundle/loinc-9.9.9.sbom.cdx.json" '.metadata.component.version="9.9.8"' "SBOM components"
    reject_metadata "$prov" '.predicate.runDetails.builder.id="podman/rootless/old"' "signed build inputs"
    reject_metadata "$prov" '.subject += [.subject[0] | .name="old.oci.tar"]' "signed subjects"
    reject_metadata "$prov" '.predicate.buildDefinition.resolvedDependencies |= map({})' "signed build inputs"
    reject_metadata "$prov" '.predicate.buildDefinition.resolvedDependencies[0].digest.sha256=("a"*64)' "signed build inputs"
    reject_metadata "$prov" '.subject[0].annotations.architecture="arm64"' "platform differs"
    reject_metadata "$prov" '.predicate.buildDefinition.externalParameters.commit=("a"*40)' "source commit"
    reject_metadata "$prov" 'del(.predicate.buildDefinition.externalParameters.commit)' "source commit"

    # Rule 7 allows a single platform for transfer tests, but never for publication.
    bin/make-container --arch amd64 --output single >/dev/null
    bin/verify-container --public-key keys/rel.pub.pem single >/dev/null
    : > "$calls"
    if bin/publish-container --public-key keys/rel.pub.pem --registry example.invalid/loinc single >output 2>&1; then
        fail "publisher accepted a single platform"
    fi
    assert_contains "$(cat output)" "requires both linux/amd64 and linux/arm64" "incomplete platform set"
    assert_eq "" "$(cat "$calls")" "incomplete bundle reached the scanner or engine"

    # The build requested arm64 but the engine returned another amd64 image.
    SAVE_ARCHIVE=inputs/loinc-9.9.9-linux-amd64.oci.tar bin/make-container --arch arm64 --output wrong-platform >/dev/null
    if bin/verify-container --public-key keys/rel.pub.pem wrong-platform >output 2>&1; then
        fail "accepted a signed arm64 archive containing an amd64 image"
    fi
    assert_contains "$(cat output)" "platform differs" "wrong image architecture"

    # One archive represents one image, even when every listed digest is valid.
    (
        cp -R "$arc_root" multiple
        jq '.manifests += .manifests' "$arc_root/index.json" > multiple/index.json
        tar -cf multiple.tar -C multiple oci-layout index.json blobs
        SAVE_ARCHIVE=multiple.tar bin/make-container --arch arm64 --output multiple-images >/dev/null
        if bin/verify-container --public-key keys/rel.pub.pem multiple-images >output 2>&1; then
            fail "accepted multiple manifests in one archive"
        fi
        assert_contains "$(cat output)" "exactly one image manifest" "ambiguous manifest"
    )

    # Valid bundle passes with separate key.
    bin/verify-container --public-key "$vdir/keys/rel.pub.pem" "$bundle" >/dev/null || fail "valid signed OCI bundle failed verification"

    # Key inside bundle must be rejected.
    if bin/verify-container --public-key "$bundle/signer.pub.pem" "$bundle" >/dev/null 2>&1; then
        fail "public key inside bundle must be rejected"
    fi

    # Wrong key must be rejected.
    if bin/verify-container --public-key "$vdir/wrong-keys/other.pub.pem" "$bundle" >/dev/null 2>&1; then
        fail "wrong public key must be rejected"
    fi

    make_cmd=$(command -v gmake || command -v make)
    scans=$(printf '%s\n' Cargo.lock amd64 arm64)
    : > "$calls"
    if "$make_cmd" scan-container >output 2>&1; then
        fail "make scan-container accepted a missing archive set"
    fi
    assert_contains "$(cat output)" "no OCI archives" "missing archive diagnostic"
    mkdir target/container/9.9.9
    cp "$bundle"/*.oci.tar target/container/9.9.9/
    "$make_cmd" scan-container >/dev/null || fail "scan of current version failed"
    assert_eq "$scans" "$(cat "$calls")" "make must scan both current archives only"
    if failure=policy "$make_cmd" scan-container >output 2>&1; then
        fail "make scan-container ignored an image policy failure"
    fi
    assert_contains "$(cat output)" "FIXABLE_HIGH" "make must propagate scan failures"

    export TMPDIR="$vdir/temp with spaces"
    mkdir "$TMPDIR"
    publish_fixture() {
        bin/publish-container --public-key keys/rel.pub.pem --registry example.invalid/loinc "$@" bundle
    }
    : > "$calls"
    # POSIX sh (macOS bash and Linux dash) differs on exporting prefix
    # assignments to shell functions. Export inside a subshell for each case.
    if (export skopeo_status=1; publish_fixture) >output 2>&1; then fail "publisher needs working Skopeo"; fi
    assert_contains "$(cat output)" "skopeo is required" "missing registry reader"
    assert_eq "" "$(cat "$calls")" "stop before pushing without a registry reader"
    if (export failure=policy-lock; publish_fixture) >output 2>&1; then
        fail "publisher ignored a lockfile policy failure"
    fi
    assert_contains "$(cat output)" "FIXABLE_HIGH" "lockfile policy rejection"
    assert_eq Cargo.lock "$(cat "$calls")" "stop on lockfile failure"
    for failure in policy error empty duplicate; do
        export failure
        : > "$calls"
        if publish_fixture >output 2>&1; then
            fail "publisher accepted arm64 scan failure ($failure)"
        fi
        assert_eq "$scans" "$(cat "$calls")" "no engine operations on $failure"
        case "$failure" in
            policy) assert_contains "$(cat output)" "FIXABLE_HIGH" "policy rejection" ;;
            error) assert_contains "$(cat output)" "scanner unavailable" "scanner failure" ;;
            duplicate) assert_contains "$(cat output)" "missing locked packages: anstyle@" "duplicate image coverage" ;;
            empty) assert_contains "$(cat output)" "invalid scanner report" "empty report" ;;
        esac
    done
    # Replace an input after scanning it. The engine must load the scanned bytes.
    export source_archive="$bundle/loinc-9.9.9-linux-arm64.oci.tar"
    : > "$calls"
    (export failure=rebuild; publish_fixture) >/dev/null || fail "clean signed bundle should publish"
    assert_eq replaced "$(cat "$source_archive")" "fixture must replace the source archive"
    cp target/container/9.9.9/*arm64.oci.tar "$source_archive"
    unset failure
    assert_eq "$scans
manifest create
load loinc-9.9.9-linux-amd64.oci.tar
manifest add
load loinc-9.9.9-linux-arm64.oci.tar
manifest add
manifest inspect
manifest push
registry inspect
manifest rm" "$(cat "$calls")" "all scans must precede publication"
    [ ! -e local-list ] || fail "temporary manifest left after publication"
    : > "$calls"
    if (export wrong_id=1; publish_fixture) >output 2>&1; then fail "publisher accepted a different image ID"; fi
    assert_contains "$(cat output)" "loaded image ID differs" "image ID mismatch"
    assert_eq "$scans
manifest create
load loinc-9.9.9-linux-amd64.oci.tar
manifest rm" "$(cat "$calls")" "reject mismatched image before manifest add"
    [ ! -e local-list ] || fail "temporary manifest left after failed publication"
    : > "$calls"
    if (export create_error=1; publish_fixture) >output 2>&1; then fail "publisher ignored manifest error"; fi
    assert_eq "$scans
manifest create" "$(cat "$calls")" "must not remove someone else's manifest"
    : > "$calls"
    if (export ROOTLESS=false; publish_fixture) >output 2>&1; then fail "rootful publication"; fi
    assert_contains "$(cat output)" "rootless Podman" "rootless check"
    assert_eq "$scans" "$(cat "$calls")" "no manifest changes in rootful store"
    for list_error in digest platform; do
        export list_error
        : > "$calls"
        if publish_fixture >output 2>&1; then fail "publisher accepted wrong manifest $list_error"; fi
        assert_contains "$(cat output)" "assembled manifest differs" "manifest $list_error mismatch"
        assert_not_contains "$(cat "$calls")" "manifest push" "push after $list_error mismatch"
        [ ! -e local-list ] || fail "temporary manifest left after $list_error mismatch"
    done
    unset list_error
    # Rule 7. A successful push alone cannot confirm what the tag serves.
    for remote_error in swapped unreadable; do
        export remote_error
        : > "$calls"
        if (export expected_tls=false; publish_fixture --tls-verify=false) >output 2>&1; then
            fail "publisher accepted $remote_error registry response"
        fi
        assert_contains "$(cat output)" "pushed example.invalid/loinc:9.9.9 but" "post-push failure"
        assert_not_contains "$(cat output)" "PASS: published" "unverified publication"
        assert_contains "$(cat "$calls")" "manifest push
registry inspect
manifest rm" "cleanup after registry error"
        [ ! -e local-list ] || fail "temporary manifest left after registry error"
    done
    unset remote_error

    : > "$calls"
    # Rule 8. The transfer runner must reject an existing image and a
    # failed store inspection before trying to load any archive.
    (
        mkdir engine
        cat >engine/podman <<'EOF'
#!/bin/sh
case "$1" in
    info) echo true ;;
    volume)
        echo "volume $2" >> "$calls"
        case "$2" in
            create) echo test-volume; exit "${VOLUME_STATUS:-0}" ;;
            rm) [ "$3" = test-volume ] ;;
        esac ;;
    image) exit "$STORE_STATUS" ;;
    *) echo unexpected >> "$calls"; exit 1 ;;
esac
EOF
        chmod +x engine/podman
        export CONTAINER_ENGINE="$vdir/engine/podman" REQUIRE_FRESH_STORE=1
        if VOLUME_STATUS=1 bin/test-container-runtime keys/rel.pub.pem bundle >output 2>&1; then fail "volume creation error ignored"; fi
        assert_eq "volume create" "$(cat "$calls")" "do not remove a volume after creation failed"
        for STORE_STATUS in 0 125; do
            : > "$calls"
            export STORE_STATUS
            if bin/test-container-runtime keys/rel.pub.pem bundle >output 2>&1; then fail "store accepted"; fi
            case "$STORE_STATUS" in
                0) assert_contains "$(cat output)" "already present" "fresh image store" ;;
                125) assert_contains "$(cat output)" "cannot inspect" "failed store inspection" ;;
            esac
            assert_eq "volume create
volume rm" "$(cat "$calls")" "only clean up the volume after a failed store check"
        done
    )
    : > "$calls"

    # Rule 8. Scan the released digest and tagged lockfile, independently
    # of the current branch or any rebuild.
    (
        git -c tag.gpgsign=false tag v9.9.9
        printf 'unreleased\n' > Cargo.lock
        for remote_error in one extra platform os digest malformed multiple; do
            if remote_error=$remote_error bin/rescan-container example.invalid/loinc >output 2>&1; then
                fail "rescan accepted $remote_error index"
            fi
            assert_contains "$(cat output)" "requires distinct linux/amd64 and linux/arm64" "invalid registry index"
        done
        unset remote_error
        assert_eq "" "$(cat "$calls")" "invalid indexes must fail before any download"
        bin/rescan-container example.invalid/loinc >output
        for descriptor in inputs/*.descriptor; do
            assert_contains "$(cat output)" "$(jq -r .digest "$descriptor")" "named released digest"
        done
        assert_eq "$(printf 'Cargo.lock\namd64\narm64')" "$(LC_ALL=C sort "$calls")" "released image scan"
        git show v9.9.9:Cargo.lock > Cargo.lock
    )
    : > "$calls"
    # Apply the same repository rules to publication and scheduled checks.
    . ./bin/container-image.sh
    for good_reg in localhost:5000/loinc 127.0.0.1:8080/team/loinc '[::1]:8080/loinc' example.org/team/loinc-cli; do
        check_container_repository "$good_reg" || fail "rejected $good_reg"
    done
    for bad_reg in "doc""ker.io/org/loinc" "g""cr.io/proj/loinc" "us-docker.p""kg.dev/proj/repo/loinc" \
        "Registry.Doc""ker.io:443/org/loinc" "G""CR.io:5000/project/loinc"; do
        if bin/publish-container --public-key "$vdir/keys/rel.pub.pem" --registry "$bad_reg" "$bundle" >output 2>&1; then
            fail "publish-container must refuse $bad_reg"
        fi
        assert_contains "$(cat output)" "refusing forbidden" "specific registry refusal"
        if bin/rescan-container "$bad_reg" >output 2>&1; then fail "rescan accepted $bad_reg"; fi
        assert_contains "$(cat output)" "refusing forbidden" "rescan registry refusal"
    done
    for bad_reg in loinc org/loinc example.org/ example.org/loinc:1.0 example.org/loinc@sha256:123 https://example.org/loinc; do
        if check_container_repository "$bad_reg" >output 2>&1; then fail "accepted $bad_reg"; fi
        assert_contains "$(cat output)" "fully qualified" "invalid repository"
    done
    assert_eq "" "$(cat "$calls")" "registry refused before engine access"

    printf 'tampered!' >> "$arc_root/blobs/sha256/$layer_sha"
    tar -cf "$source_archive" -C "$arc_root" oci-layout index.json blobs
    if bin/verify-container --public-key "$vdir/keys/rel.pub.pem" "$bundle" >/dev/null 2>&1; then
        fail "tampered OCI archive must be rejected"
    fi
    : > "$calls"
    if publish_fixture >output 2>&1; then
        fail "publisher accepted a tampered archive"
    fi
    assert_contains "$(cat output)" "checksum verification failed" "verify before scan"
    assert_eq "" "$(cat "$calls")" "unverified archives must never reach scanner or engine"

    # Update both signed outer digests, leaving the layer digest invalid.
    arc_sha=$(sha256sum "$source_archive" | awk '{print $1}')
    jq --arg sha "$arc_sha" '(.subject[]|select(.annotations.architecture=="arm64").digest.sha256)=$sha' "$prov" > updated
    mv updated "$prov"
    resign
    if bin/verify-container --public-key keys/rel.pub.pem bundle >output 2>&1; then
        fail "accepted a corrupt layer"
    fi
    assert_contains "$(cat output)" "corrupted blob for loinc-9.9.9-linux-arm64.oci.tar layer" "inner layer diagnostic"
)
pass "bin/verify-container and bin/publish-container guardrails"
