# Rootless Podman multi-stage build for a static musl `loinc` binary on `FROM scratch`.
# Build with: bin/make-container (or podman build --arch amd64|arm64 -t localhost/loinc-rust/loinc:dev .)

ARG BASE_IMAGE=registry.fedoraproject.org/fedora@sha256:e8f557c53f9cf21c1d1ee7a48630a1ab719ce43e3d3685b3c09ece33954eae8e # Fedora 45

FROM --platform=$BUILDPLATFORM ${BASE_IMAGE} AS toolchain
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/usr/local/bin:/usr/bin
ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256_X86_64=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG RUSTUP_SHA256_AARCH64=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125

COPY rust-toolchain.toml /tmp/rust-toolchain.toml
RUN set -eu; \
    if ! command -v cargo >/dev/null 2>&1; then \
        case "$(uname -m)" in \
            x86_64) host_triple=x86_64-unknown-linux-gnu; sha=$RUSTUP_SHA256_X86_64 ;; \
            aarch64) host_triple=aarch64-unknown-linux-gnu; sha=$RUSTUP_SHA256_AARCH64 ;; \
            *) echo "error: unsupported build arch: $(uname -m)" >&2; exit 1 ;; \
        esac; \
        channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' /tmp/rust-toolchain.toml); \
        [ -n "$channel" ] || { echo "error: no channel in rust-toolchain.toml" >&2; exit 1; }; \
        curl -fsSL "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${host_triple}/rustup-init" -o /tmp/rustup-init; \
        echo "${sha}  /tmp/rustup-init" | sha256sum -c -; \
        chmod +x /tmp/rustup-init; \
        /tmp/rustup-init -y --no-modify-path --profile minimal \
            --default-toolchain "$channel" \
            -c llvm-tools \
            -t x86_64-unknown-linux-musl \
            -t aarch64-unknown-linux-musl; \
        rm -f /tmp/rustup-init; \
    fi; \
    rm -f /tmp/rust-toolchain.toml

FROM --platform=$BUILDPLATFORM toolchain AS deps
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY loinc-core/Cargo.toml loinc-core/Cargo.toml
COPY loinc-fake/Cargo.toml loinc-fake/Cargo.toml
COPY loinc-cli/Cargo.toml loinc-cli/Cargo.toml
COPY loinc-rust/Cargo.toml loinc-rust/Cargo.toml
RUN set -eu; \
    mkdir -p loinc-core/src loinc-core/tests loinc-core/examples \
             loinc-fake/src \
             loinc-cli/src \
             loinc-rust/src loinc-rust/examples; \
    : > loinc-core/src/lib.rs; \
    printf 'fn main() {}\n' > loinc-core/tests/main.rs; \
    printf 'fn main() {}\n' > loinc-core/examples/check_release.rs; \
    : > loinc-fake/src/lib.rs; \
    : > loinc-cli/src/lib.rs; \
    printf 'fn main() {}\n' > loinc-cli/src/main.rs; \
    : > loinc-rust/src/lib.rs; \
    printf 'fn main() {}\n' > loinc-rust/examples/fake_store.rs; \
    if [ -d "${CARGO_HOME}/registry/cache" ] && [ -n "$(ls -A "${CARGO_HOME}/registry/cache" 2>/dev/null || true)" ]; then \
        cargo fetch --locked --offline; \
    else \
        cargo fetch --locked; \
    fi; \
    rm -rf loinc-core loinc-fake loinc-cli loinc-rust

FROM --platform=$BUILDPLATFORM deps AS build
ARG TARGETARCH
COPY . /src
RUN set -eu; \
    arch="${TARGETARCH:-$(uname -m)}"; \
    case "$arch" in \
        amd64|x86_64) target=x86_64-unknown-linux-musl; machine='EM_X86_64' ;; \
        arm64|aarch64) target=aarch64-unknown-linux-musl; machine='EM_AARCH64' ;; \
        *) echo "error: unsupported target arch: $arch" >&2; exit 1 ;; \
    esac; \
    CARGO_TARGET_DIR=/tmp/target \
    RUSTFLAGS='-C linker=rust-lld -C strip=symbols' \
    cargo build --release --locked --offline -p loinc-cli --target "$target"; \
    bin=/tmp/target/${target}/release/loinc; \
    readobj=$(find "$RUSTUP_HOME" -type f -name llvm-readobj | head -n 1); \
    [ -n "$readobj" ] || { echo "error: llvm-readobj not found under $RUSTUP_HOME" >&2; exit 1; }; \
    "$readobj" --file-header "$bin" | grep -qF "Machine: $machine" || { \
        echo "error: unexpected ELF machine for $target" >&2; \
        "$readobj" --file-header "$bin" >&2; \
        exit 1; \
    }; \
    if "$readobj" --program-headers "$bin" | grep -q 'PT_INTERP'; then \
        echo "error: $bin has PT_INTERP (not statically linked)" >&2; \
        exit 1; \
    fi; \
    if "$readobj" --needed-libs "$bin" | grep -q '\.so'; then \
        echo "error: $bin depends on shared libraries" >&2; \
        "$readobj" --needed-libs "$bin" >&2; \
        exit 1; \
    fi; \
    mkdir -p /stage/rootfs/usr/bin \
             /stage/rootfs/etc \
             /stage/rootfs/usr/share/licenses/loinc \
             /stage/rootfs/usr/share/doc/loinc \
             /stage/rootfs/tmp \
             /stage/rootfs/data \
             /stage/work; \
    install -m 0755 "$bin" /stage/rootfs/usr/bin/loinc; \
    chmod 1777 /stage/rootfs/tmp; \
    chmod 0555 /stage/rootfs/data; \
    chmod 0755 /stage/work; \
    printf 'root:x:0:0:root:/nonexistent:/sbin/nologin\nloinc:x:65532:65532:loinc:/work:/sbin/nologin\n' > /stage/rootfs/etc/passwd; \
    printf 'root:x:0:\nloinc:x:65532:\n' > /stage/rootfs/etc/group; \
    chmod 0644 /stage/rootfs/etc/passwd /stage/rootfs/etc/group; \
    install -m 0644 /src/LICENSE-MIT /stage/rootfs/usr/share/licenses/loinc/LICENSE-MIT; \
    install -m 0644 /src/LICENSE-APACHE /stage/rootfs/usr/share/licenses/loinc/LICENSE-APACHE; \
    install -m 0644 /src/Cargo.lock /stage/rootfs/usr/share/doc/loinc/Cargo.lock; \
    awk -v arch="$arch" ' \
        function flush() { \
            if (name != "" && version != "") { \
                if (count > 0) printf ",\n"; \
                count++; \
                printf "    {\n"; \
                printf "      \"type\": \"library\",\n"; \
                printf "      \"bom-ref\": \"pkg:cargo/%s@%s\",\n", name, version; \
                printf "      \"name\": \"%s\",\n", name; \
                printf "      \"version\": \"%s\",\n", version; \
                printf "      \"purl\": \"pkg:cargo/%s@%s\"", name, version; \
                if (checksum != "") { \
                    printf ",\n      \"hashes\": [{\"alg\": \"SHA-256\", \"content\": \"%s\"}]", checksum; \
                } \
                printf "\n    }"; \
            } \
            name = ""; version = ""; checksum = ""; \
        } \
        BEGIN { \
            printf "{\n"; \
            printf "  \"bomFormat\": \"CycloneDX\",\n"; \
            printf "  \"specVersion\": \"1.5\",\n"; \
            printf "  \"version\": 1,\n"; \
            printf "  \"metadata\": {\n"; \
            printf "    \"component\": {\n"; \
            printf "      \"type\": \"application\",\n"; \
            printf "      \"name\": \"loinc\",\n"; \
            printf "      \"properties\": [{\"name\": \"oci:architecture\", \"value\": \"%s\"}]\n", arch; \
            printf "    }\n"; \
            printf "  },\n"; \
            printf "  \"components\": [\n"; \
        } \
        /^\[\[package\]\]$/ { flush(); next } \
        /^name = "/ { s = $0; sub(/^name = "/, "", s); sub(/"$/, "", s); name = s; next } \
        /^version = "/ { s = $0; sub(/^version = "/, "", s); sub(/"$/, "", s); version = s; next } \
        /^checksum = "/ { s = $0; sub(/^checksum = "/, "", s); sub(/"$/, "", s); checksum = s; next } \
        END { flush(); printf "\n  ]\n}\n"; } \
    ' /src/Cargo.lock > /stage/rootfs/usr/share/doc/loinc/sbom.cdx.json; \
    chmod 0644 /stage/rootfs/usr/share/doc/loinc/sbom.cdx.json

FROM scratch
LABEL org.opencontainers.image.title="loinc" \
      org.opencontainers.image.description="LOINC command line: validate codes, compute check digits, search and filter Loinc.csv, and generate fictional releases. Ships no LOINC content." \
      org.opencontainers.image.url="https://loinc-rust.github.io" \
      org.opencontainers.image.source="https://github.com/loinc-rust/loinc-rust" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0" \
      org.opencontainers.image.vendor="loinc-rust"
COPY --from=build /stage/rootfs /
COPY --from=build --chown=65532:65532 /stage/work /work
USER 65532:65532
WORKDIR /work
ENTRYPOINT ["/usr/bin/loinc"]
