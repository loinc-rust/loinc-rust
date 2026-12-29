# shellcheck shell=sh
# Sourced by bin/test-ci-local after generating the cargo-dist fixture.
# spec/cargo-dist rule 4. Exercise the final release as assembled by CI.
(
    set -eu
    : "${dist_dir:?}" "${rel_dir:?}" "${out_dir:?}"
    check="$REPO_ROOT/bin/check-release-assets"
    mkdir "$dist_dir/complete"
    cd "$dist_dir/complete"
    cp "$rel_dir"/* "$out_dir"/* .
    outer_sums() {
        shasum -a 256 loinc-9.8.7-* loinc-cli-* dist-manifest.json sha256.sum > SHA256SUMS
    }
    reject_assets() {
        if "$check" 9.8.7 . > ../diagnostic 2>&1; then fail "accepted $1"; fi
        assert_contains "$(cat ../diagnostic)" "$2" "$1 diagnostic"
    }
    outer_sums
    "$check" 9.8.7 . >/dev/null
    touch stale.tar.xz
    reject_assets "unexpected upload" "unexpected files"
    rm stale.tar.xz
    touch .hidden
    reject_assets "hidden file" "unexpected files"
    rm .hidden
    cat "$rel_dir/SHA256SUMS" >> SHA256SUMS
    reject_assets "duplicate checksum" "SHA256SUMS does not match"
    # Recompute the outer checksums to isolate the inner consistency checks.
    echo stale > sha256.sum
    outer_sums
    reject_assets "stale installer checksums" "sha256.sum does not match"
    cp "$out_dir/sha256.sum" .
    digest=loinc-cli-aarch64-pc-windows-msvc.zip.sha256
    cp loinc-cli-x86_64-pc-windows-msvc.zip.sha256 "$digest"
    outer_sums
    reject_assets "swapped archive digest" "incorrect checksum in $digest"
    cp "$out_dir/$digest" .

    for change in '.announcement_tag = "v9.8.6"' '.releases[0].artifacts += ["source.tar.gz"]' \
        '.artifacts["loinc-cli-x86_64-apple-darwin.tar.xz"].target_triples = ["aarch64-apple-darwin"]' \
        '.artifacts["loinc-cli-aarch64-pc-windows-msvc.zip"].checksums.sha256 = "stale"'; do
        jq "$change" "$out_dir/dist-manifest.json" > dist-manifest.json
        shasum -a 256 -- *.tar.xz loinc-cli-*.zip loinc-cli-installer.* dist-manifest.json > sha256.sum
        outer_sums
        reject_assets "$change" "dist-manifest.json does not match"
    done
    cp "$out_dir/dist-manifest.json" "$out_dir/sha256.sum" .
    # Recompute checksums after tampering with either installer.
    rehash_installers() {
        shasum -a 256 -- *.tar.xz loinc-cli-*.zip loinc-cli-installer.* dist-manifest.json > sha256.sum
        outer_sums
    }
    sed 's/v9\.8\.7/v9.8.6/' "$out_dir/loinc-cli-installer.sh" > loinc-cli-installer.sh
    rehash_installers
    reject_assets "wrong shell installer version" "loinc-cli-installer.sh does not match"
    sed 's/_checksum_value="[0-9a-f]\{64\}"/_checksum_value="0000000000000000000000000000000000000000000000000000000000000000"/' \
        "$out_dir/loinc-cli-installer.sh" > loinc-cli-installer.sh
    rehash_installers
    reject_assets "wrong shell installer digest" "loinc-cli-installer.sh does not match"
    cp "$out_dir/loinc-cli-installer.sh" .
    sed 's/v9\.8\.7/v9.8.6/' "$out_dir/loinc-cli-installer.ps1" > loinc-cli-installer.ps1
    rehash_installers
    reject_assets "wrong PowerShell installer version" "loinc-cli-installer.ps1 does not match"
    sed 's/= "[0-9a-f]\{64\}"/= "0000000000000000000000000000000000000000000000000000000000000000"/' \
        "$out_dir/loinc-cli-installer.ps1" > loinc-cli-installer.ps1
    rehash_installers
    reject_assets "wrong PowerShell installer digest" "loinc-cli-installer.ps1 does not match"
    cp "$out_dir/loinc-cli-installer.ps1" "$out_dir/sha256.sum" .
    for platform in apple-darwin.tar.gz pc-windows-msvc.zip; do
        original=loinc-9.8.7-aarch64-$platform
        cp "loinc-9.8.7-x86_64-$platform" "$original"
        outer_sums
        reject_assets "swapped $platform binary" "executable mismatch for aarch64-"
        cp "$rel_dir/$original" .
    done
)
