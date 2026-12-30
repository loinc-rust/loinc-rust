---
name: loinc-rust-maintainer-skill
description: Maintain the loinc-rust workspace - spec-first changes, strict lints, zero dependencies, MSRV checks, coverage, benchmarks, crate release, and website publishing. Use when changing, reviewing, releasing or triaging the loinc-rust repository.
---

# Maintaining loinc-rust

Read `CLAUDE.md` first; it is the short list of rules. This skill adds the
workflow.

## Change workflow

1. Behavior changes start in `spec/NN-*.md`. Every new rule gets a test that
   cites it (`spec/NN rule M`).
2. Implement in the crate that owns the behavior: `loinc-core/src/` (codes,
   terms, readers, store), `loinc-fake/src/` (fictional data, spec/10), or
   `loinc-cli/src/` (the `loinc` binary, spec/11; presentation only). No
   dependencies (dev-dependencies too) except `loinc-cli` → `clap`, no
   `unsafe`, no panics, checked arithmetic, no `as`, no saturating or
   wrapping shortcuts (workspace lints and `clippy.toml`).
3. Integration tests live in `loinc-core/tests/` as modules of
   `tests/main.rs` (one test binary). Add `mod new_file;` there.
   Hand-typed LOINC rows carry the LOINC copyright notice.
4. Check: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, `make ci-minimum-supported-rust-version`.

## Tools

| Command | What |
|---|---|
| `make install-hooks` | install `.githooks/` (`core.hooksPath`) once per clone |
| `make smoke` | fast local CI smoke gate (`bin/ci-local --smoke`) |
| `make test-changed` | changed-scope local CI (`bin/ci-local --changed`) |
| `bin/ci-local --scripts` | shell, Markdown, and git hook checks, no Cargo |
| `make ci-fast` | full tests, doctests, rustdoc, and site checks (`bin/ci-local --fast`) |
| `bin/ci-local --full` | adds `--all-features` clippy, site build, and MSRV |
| `bin/test-packages` | after `cargo test`, run all targets and doctests from the four crate archives offline |
| `make ci-minimum-supported-rust-version` | `cargo check` on Rust N-2 (MSRV) and N-1 |
| `make test-coverage` | cargo-llvm-cov summary (`bin/test-coverage --html`); CI fails below 99% of lines |
| `make container` | build multi-arch static `FROM scratch` OCI archives with rootless Podman (`bin/make-container --arch all`) |
| `make scan-container` | scan `Cargo.lock` and OCI archives with coverage and exception gates (`bin/scan-container`) |
| `make test-container` | run all four Podman independence checks (`bin/test-container`, `spec/containerization-with-podman/`) |
| `make test-benchmarks` | release search benchmark; record in `BENCHMARKS.md` |
| `cargo mutants --profile mutants` | mutation testing |
| `cargo run -p loinc-cli -- fake release ./fake` | fictional test release (spec/10) to exercise the readers and CLI |

## Toolchain

`rust-toolchain.toml` pins the current stable (N). `rust-version` in
`Cargo.toml` is N-2; when N moves, bump both, and the CI `msrv` job,
together.

## Release

1. Bump the workspace version and internal dependency versions in `Cargo.toml`
   and refresh `Cargo.lock`. Before 1.0, additions are minor only when they
   break callers. Run `cargo test`, `bin/test-packages` and
   `cargo publish --workspace --locked --dry-run` before merging.
2. Merge through a reviewed pull request. Tag the reviewed commit on `main`
   as `vX.Y.Z` and push the tag to `origin`. Keep the GitLab and Codefloe
   mirrors in sync with the merged branch.
   Download the release assets to a fresh directory and run
   `bin/check-release-assets X.Y.Z DIR` before publishing the crates.
   Mac builds that never got a runner run again by themselves (`retry.yml`).
3. Publish in dependency order, dry run first: `loinc-core`, then
   `loinc-fake`, then `loinc-cli`, then `loinc-rust` (`make publish-crate` does all four). A crate's dry
   run cannot resolve a workspace dependency whose new version is not on
   crates.io yet, so dry-run each one just before publishing it. Under a
   `registry.global-min-publish-age` policy, publish the dependent crates
   with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo publish --locked`,
   as `make publish-crate` does, so only the workspace crate bypasses the age gate.
4. Website: `make publish` (subtree split of `loinc-rust.github.io/` to the
   `pages` remote), then `git -C ~/git/loinc-rust/loinc-rust.github.io pull --ff-only`.
   See `spec/monorepo-github-pages/`.
5. Homebrew: `bin/update-formula X.Y.Z`, attach its bottles to a release of
   the tap, commit, `make publish-tap`, `gh workflow run homebrew.yml -f
   version=X.Y.Z` (`spec/homebrew`, Publishing).
6. apt: `bin/make-deb target/debian/X.Y.Z`, `bin/make-apt-repo target/debian/X.Y.Z ../apt`, push `loinc-rust/apt`, `gh workflow run apt.yml -f version=X.Y.Z` (`spec/apt`).
   `cargo-dist` installers are built and attached automatically by
   `release.yml` via `bin/make-dist`; verify with
   `gh workflow run dist.yml -f version=X.Y.Z` (`spec/cargo-dist`).
7. winget: `gh workflow run winget.yml -f version=X.Y.Z`. When it passes,
   `bin/make-winget-manifest X.Y.Z` and open the pull request to
   `microsoft/winget-pkgs` (`spec/winget`).
8. Chocolatey: `gh workflow run chocolatey.yml -f version=X.Y.Z`. When both
   x64 and arm64 jobs pass and `CHOCOLATEY_API_KEY` is configured, run
   `gh workflow run chocolatey.yml -f version=X.Y.Z -f publish=true`
   (`spec/chocolatey`).
9. Scoop: `bin/make-scoop-manifest X.Y.Z`, commit `scoop-bucket/bucket/loinc.json`,
   `make publish-scoop`, `gh workflow run scoop.yml -f version=X.Y.Z`
   (`spec/scoop`).
10. Container (OCI, rootless Podman): `CONTAINER_SIGNING_KEY=/path/to/ed25519.key.pem make container`,
   `bin/scan-container target/container/X.Y.Z/*.oci.tar`,
   `bin/verify-container --public-key /path/to/ed25519.pub.pem target/container/X.Y.Z`,
   and optionally `bin/publish-container --public-key /path/to/ed25519.pub.pem --registry REGISTRY/REPO target/container/X.Y.Z`
   (`spec/containerization-with-podman/`). Publication also requires Skopeo
   with read access to the destination. It checks both platform digests
   against the signed bundle after the push.

If a publish login is missing or fails, stop and report; do not work around it.

## Open work

`tasks.md` records the current release handoff. See
`spec/lessons/ferrohealth/tasks.md` for the backlog and remaining blockers.
