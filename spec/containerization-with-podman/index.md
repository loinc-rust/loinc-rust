# Containerization with Podman

Use rootless Podman, a `Containerfile`, and Open Container Initiative (OCI)
images. Keep the project buildable, runnable, and verifiable without Docker
or Google accounts, software, registries, or hosted services.

Apply these rules to projects that use containers. Keep the same checks
available locally and in continuous integration (CI).

## Keep the supply chain independent

- Use Podman for builds and execution. Use Buildah when a scripted build
  needs finer control over the image filesystem.
- Use fully qualified image references. Pin external images by SHA-256 digest
  and record the human-readable version alongside each digest.
- Check every build stage, test service, CI helper, and deployment image.
  Include tool downloads, package mirrors, vulnerability databases, signing
  services, and identity providers in the dependency inventory.
- Keep build and release commands in the repository so another CI provider
  can run them. Document how to replace each external service.
- For public projects, let contributors build and test without registry
  credentials. Restrict publishing to authorized maintainers or release jobs.
- If an upstream dependency requires Docker or Google, flag it and document
  a workable alternative. A mirror alone cannot establish independence if
  rebuilding the mirror still requires the original service.

## Choose the smallest practical runtime

- For a fully static executable, start with `FROM scratch`. Check the binary's
  actual linkage. Include any required CA certificates, time zone data,
  user records, and application resources.
- For a dynamically linked executable, include its loader, shared libraries,
  and required data. For interpreted applications, also include the runtime
  and locked production dependencies.
- When a shared base is useful, build a minimal filesystem from a supported
  distribution's signed packages. One option is Debian's `mmdebstrap` with
  an explicit package list and a verified Debian mirror.
- Keep shared base recipes, package versions, tests, and rebuild instructions
  under version control. Assign responsibility for security updates.
- Use separate build and runtime stages. Leave compilers, package managers,
  shells, and debugging tools out of the runtime unless the application
  requires them. Use an executable-form entrypoint that works without a shell.

## Limit privileges

- Run the application as a non-root user with an explicit UID and GID.
  Rootless Podman and the user inside the container are separate controls.
- Start with a read-only root filesystem, drop all Linux capabilities, and
  enable `no-new-privileges`. Provide only the writable paths the application
  needs. Use temporary storage for scratch files and volumes for durable data.
- Limit network access, exposed ports, CPU, memory, and process counts.
  Bind local development ports to loopback by default.
- Keep secrets out of the build context, image layers, build arguments, and
  logs. Use secret mounts. Avoid privileged mode and host engine sockets.
- Document and test any permissions the workload needs beyond these defaults.

## Verify and publish

- Test the final image on each supported architecture with the intended
  runtime restrictions. Check startup, readiness, normal operation, and
  graceful shutdown. Exercise DNS, TLS, and persistent storage where used.
- Scan operating-system packages and application dependencies, including
  libraries compiled into static binaries. Check scanner coverage before
  interpreting a report with zero findings.
- Block releases with fixable high or critical findings or known exploited
  vulnerabilities. Review remaining high and critical findings. Record the
  reason, owner, mitigation, and expiry for any exception.
- Generate a software bill of materials (SBOM) and build provenance for
  each release. Sign the image digest with independently controlled keys.
  Verify the digest, signer, and provenance before deployment.
- Publish to a replaceable OCI registry. A self-hosted registry such as zot
  can serve as the primary source. Keep portable OCI archives and the
  verification material needed to restore or migrate a release.
- Automate digest update proposals, rebuilds, and tests. Rescan released
  images regularly, even when application code has not changed.

## Test independence

1. On a clean runner, block access to Docker and Google services. Build and
   test with Podman using only the documented sources and credentials.
2. Cache the pinned inputs, including build tools and package dependencies.
   Repeat the build with external network access disabled.
3. Transfer the OCI archive and verification material to another host.
   Verify the release against a separately trusted public key, load the
   image, and run the smoke tests without pulling from a registry.
4. Record which checks passed, which were skipped, and any remaining
   provider dependencies.

## This project

1. Rootless Podman (`Containerfile` and deny-by-default `.containerignore` at the workspace root) builds `loinc` for `linux/amd64` (`x86_64-unknown-linux-musl`) and `linux/arm64` (`aarch64-unknown-linux-musl`) from `registry.fedoraproject.org/fedora@sha256:057c0e26676a9ce3e3ecea57357758139647878d2b4f76152988bd4d06362feb` (Fedora 45) and SHA-256-pinned `rustup-init` `1.29.4` with the toolchain channel from `rust-toolchain.toml` (`1.101.0`), with zero Docker or Google accounts, software, registries, actions, or hosted services.
2. The build stage verifies static ELF linkage with `llvm-readobj` (expected ELF `Machine`, no `PT_INTERP`, and no `NEEDED` shared libraries). The final runtime stage uses `FROM scratch` and contains only `/usr/bin/loinc`, `/etc/passwd` and `/etc/group` (`root` `0:0`, `loinc` `65532:65532`), `/usr/share/licenses/loinc/LICENSE-MIT` and `LICENSE-APACHE`, `/usr/share/doc/loinc/Cargo.lock` and `sbom.cdx.json`, and empty mountpoints `/tmp` (`1777`), `/work` (`0755`, owned `65532:65532`), and `/data` (`0555`) — no shell, compiler, package manager, CA bundle, tzdata, or LOINC content.
3. The image runs as explicit numeric `USER 65532:65532` with `WORKDIR /work` and JSON-array `ENTRYPOINT ["/usr/bin/loinc"]`. The runtime profile enforces rootless Podman with `--init --user 65532:65532 --read-only --cap-drop=ALL --security-opt=no-new-privileges --network=none --cpus=1 --memory=256m --memory-swap=256m --pids-limit=32` and `--tmpfs /tmp:rw,noexec,nosuid,nodev,size=64m,mode=1777`, mounting input tables `:ro` at `/data` and durable outputs at `/work`. Local development services (such as a local `zot` registry) bind strictly to `127.0.0.1`. The 256 MiB profile targets bounded queries. A full sorted result still holds the selected terms, so use `--limit` or increase memory for large tables.
4. `bin/check-container-pins` checks `Containerfile`, `.containerignore`, `bin/*`, `Makefile`, and `.github/workflows/*.yml`: every external image reference is fully qualified, pinned by `@sha256:<64-hex>`, and paired with a human-readable version comment; `docker` CLI usage, `docker.io`, `gcr.io`, `pkg.dev`, `googleapis.com`, `fulcio.sigstore.dev`, `rekor.sigstore.dev`, `docker/*`, and `google-github-actions/*` are forbidden; `.containerignore` starts with `*`; `Containerfile` ends in `FROM scratch` with non-root numeric `USER` and JSON-array `ENTRYPOINT` and no secret `ARG`/`ENV`. It runs in `bin/ci-local --scripts`. Validate each final stage independently, workflow container and service images, and literal script references.
5. `bin/make-container` builds portable OCI archives (`loinc-VERSION-linux-ARCH.oci.tar`) with Docker and Google domains sinkholed to `127.0.0.1`, supports `--cache-inputs` and `--offline --no-cache` (`--network=none`), emits a CycloneDX 1.5 SBOM (`loinc-VERSION.sbom.cdx.json`), SLSA v1 in-toto provenance (`loinc-VERSION.provenance.intoto.json`), and `SHA256SUMS`, and signs provenance and checksums with an independently controlled OpenSSL Ed25519 key (`CONTAINER_SIGNING_KEY`, never committed or logged). Reject unrelated archives before building. Pin offline builds to the cached image ID recorded when preparing the cache. Provenance records the source commit and the rootless state Podman reported: the builder ID is `podman/rootless/CHANNEL`, `podman/rootful/CHANNEL` or `podman/unverified/CHANNEL`, whatever `CONTAINER_ALLOW_ROOTFUL` says. The commit is `HEAD` only when every build input matches it; otherwise it is `HEAD-dirty`, or `unknown` outside a Git checkout of this workspace. A signed build requires every build input to match `HEAD`: the files `.containerignore` admits, `Containerfile` and `.containerignore`, including untracked and ignored files among them.
6. `bin/scan-container` scans the OCI archives and `Cargo.lock` using `trivy` (`--db-repository ghcr.io/aquasecurity/trivy-db:2` or `--offline-scan`, falling back to rootless Podman `ghcr.io/aquasecurity/trivy@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36`, `v0.77.0`) and `cargo-audit` (when installed; with `REQUIRE_CARGO_AUDIT=1` a missing tool or advisory database fails the check, and the Container workflow sets it after `bin/install-cargo-audit` installs a SHA-256-pinned release), asserts scanner coverage of at least all 8 crates in `Cargo.lock`, unconditionally blocks fixable `HIGH`/`CRITICAL` or known exploited vulnerabilities, and validates any unfixable exception in `spec/containerization-with-podman/exceptions.json` (`id`, `reason`, `owner`, `mitigation`, and unexpired `expires` date). `make scan-container` scans every `*.oci.tar` in `target/container/<workspace version>/` and fails if none exist. Calling `bin/scan-container` directly without archives checks only the lockfile. Scanner errors and empty reports fail the check. Require each distinct locked name and version in every report. Compare Trivy vulnerability IDs and vendor aliases with the [CISA catalog](https://github.com/cisagov/kev-data). Refresh it online and require a validated cached copy offline.
7. `bin/verify-container` requires a separately trusted Ed25519 `--public-key` outside the bundle directory, verifies Ed25519 signatures on `SHA256SUMS` and provenance, checks provenance subjects, pinned inputs and a rootless builder, requires the signed commit to be the `HEAD` of the trusted checkout, and verifies the internal OCI archive Merkle tree (`index.json` -> manifest blob -> config and layer blobs) before `podman load` or `bin/publish-container`. `bin/publish-container` verifies the bundle, then requires a passing rule 6 scan of the lockfile and every verified archive before any image load, manifest operation or push. It uses those same archives when pushing multi-arch OCI manifests to a replaceable non-Docker, non-Google OCI registry (such as `zot`, `ghcr.io/project-zot/zot-minimal@sha256:a28ce4b659c680e367de58595122805028b6d73b5487fb48c7219b46f6a82430`, `v2.1.24`). Compare base, Containerfile, lockfile and SBOM digests against the trusted checkout and bundle. Require all locked components and the independently recorded image ID for offline builds.
8. `bin/test-container` (`make test-container`) runs the build and local runtime checks. Local results go to `target/container/independence-report.txt`. The separate-host check runs in `.github/workflows/container.yml` on `amd64` and `arm64`. Weekly runs also check pins with `bin/update-container-pins --check`, in a job of their own that fails when a newer digest exists. Hosted tests transfer signed archives to a separate runner, pass the verification key separately, disable pulls and assert the loaded image ID. After the first registry publication, set the repository variable `LOINC_OCI_REPOSITORY` to the same `REGISTRY/REPO` used for publishing. The scheduled job runs `bin/rescan-container` with Skopeo to scan each versioned manifest by digest against its tagged lockfile and current policy. An unconfigured repository reports a skip. Local smoke tests check exact output, early pipe closure and a live process stopping on SIGTERM within five seconds. Measure the full process lifetime from Podman’s start and finish timestamps, excluding client and cleanup delays.

### Platform checks for rule 7

Each archive contains one Linux image. Its configuration, signed architecture
and versioned filename must agree. A single architecture is sufficient for
local verification and transfer tests. Before scanning or changing the
registry, publication requires both `linux/amd64` and `linux/arm64` so a
single-platform build cannot replace the multi-platform release.

Match the signed subjects one for one with the supplied archives. Check
the application name and version in the SBOM and the pinned Rust channel
in the builder identity. After loading an archive, look up its immutable
image ID from the verified configuration digest. Use that ID for runtime
checks and manifest assembly. Podman's progress messages and mutable tags
are not identifiers for this purpose.

Before pushing, inspect the assembled local list. Require exactly the
signed pairs of Linux platform and manifest digest, in either order.
Check for Skopeo before writing to the registry. After pushing, use
`skopeo inspect --raw` on the version tag with the same TLS setting and
compare the registry's pairs against the signed subjects again. A failed
read or mismatch must fail publication and explain that the tag was
already pushed. Leave the remote tag in place for investigation.

### Registry checks for rule 8

Before downloading a release, require a single index with exactly one
`linux/amd64` and one `linux/arm64` descriptor and two distinct SHA-256
manifest digests. A missing, extra or duplicate platform makes the check
fail. Download both images by digest with Skopeo's `--preserve-digests`.
Use a separate directory for each version and check both archives
against that release's lockfile.

### Local state and repository names for rules 7 and 8

Use a temporary local manifest list for each publication. Only remove
lists and runtime test volumes created by the current invocation, including
on failure. Preserve other builds' lists and volumes in a shared store.

Publication and scheduled checks take a fully qualified `REGISTRY/REPO`
without a scheme, tag or digest. Require a domain, an IP address,
`localhost` or a host with an explicit port. Apply the registry exclusions
to the hostname independently of case and port before any registry access.

### Dependency inventory and replacement

| Component | Current pinned source | Version | Replacement / offline strategy |
| --- | --- | --- | --- |
| Build base image | `registry.fedoraproject.org/fedora@sha256:057c0e26676a9ce3e3ecea57357758139647878d2b4f76152988bd4d06362feb` | Fedora 45 | Override via `--build-arg BASE_IMAGE=...` with any OCI Linux base or local `localhost/loinc-rust/build-cache:1.101.0` |
| Rust installer | `https://static.rust-lang.org/rustup/archive/1.29.4/<triple>/rustup-init` | `1.29.4` (SHA-256 pinned) | Pre-cache inside build-cache image; override toolchain via `rust-toolchain.toml` |
| Rust crates | `https://crates.io` via locked `Cargo.lock` | 4 external crates (`clap`, `clap_builder`, `clap_lex`, `anstyle`) | Cached in `$CARGO_HOME/registry/cache`; replaceable via Cargo `[source]` mirror or vendoring |
| Runtime base | `FROM scratch` | none | Zero OS packages; fully static musl binary |
| Vulnerability scanner | `trivy` or `ghcr.io/aquasecurity/trivy@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36` | `v0.77.0` | Install locally from upstream GitHub release; mirror DB from `ghcr.io/aquasecurity/trivy-db:2` or run `--offline-scan` |
| Optional Rust audit | `cargo-audit` + RustSec advisory DB | host-installed; CI installs `v0.23.0`, SHA-256 pinned (`bin/install-cargo-audit`) | Pre-fetch advisory DB for offline `--no-fetch` mode |
| Signing | Local OpenSSL Ed25519 key (`CONTAINER_SIGNING_KEY`) | host OpenSSL | Any Ed25519 key managed outside the repository; no Sigstore/Fulcio/Rekor dependency |
| Registry readback and downloads | Skopeo | host installation | Install alongside Podman for publication and scheduled checks. Local archive verification works offline without Skopeo. |
| Primary/replaceable OCI registry | Self-hosted `zot` (`ghcr.io/project-zot/zot-minimal@sha256:a28ce4b659c680e367de58595122805028b6d73b5487fb48c7219b46f6a82430`) | `v2.1.24` | Any OCI Distribution v1.1 registry (Harbor, Quay, GitLab, Codefloe, self-hosted `zot`), or offline `.oci.tar` archives |
| Apt helper images (`spec/apt`) | `public.ecr.aws/debian/debian@sha256:3910dcf0fed8eee3ac04696372a367e9ec6c8e4195e4bb6311fd7e85a6811496` and `public.ecr.aws/ubuntu/ubuntu@sha256:86e3eba23a12ea0a8ca5bb5bd5031eee819f29989902554c324cfc57bf2b3f5c` | Debian `13-slim`, Ubuntu `24.04` | Flagged: `public.ecr.aws/debian/debian` mirrors upstream Debian container artifacts; rebuild directly from Debian's signed packages with `mmdebstrap --variant=minbase trixie - https://deb.debian.org/debian \| podman import - localhost/debian:trixie-slim` |
| CI runners | GitHub Actions (`ubuntu-latest`, `ubuntu-24.04-arm`) | pinned actions | All build, scan, verify, and test logic lives in `bin/*` and `Makefile`, runnable on any Linux CI runner with rootless Podman |
