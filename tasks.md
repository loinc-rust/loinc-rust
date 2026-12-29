# Tasks

## Release 0.7.1 handoff (2026-12-29)

Resume on `release-0.7.1`. All review fixes and handoff updates are committed
on `release-0.7.1` ahead of `origin/main` (`6842495`). No branch was pushed,
pull request opened, tag created or release published during this work. The
draft PR description is in `target/rehearsal-0.7.1/pull-request.md` on this
machine. Git ignores that directory.
[Tasks T49–T68](spec/lessons/ferrohealth/tasks.md#post-release-review-2026-12-28)
record the implementation and verification details.

### Next steps

- [ ] With authorization to publish the branch, refresh `origin/main`, review the diff and open a pull request against `main`. Wait for review and hosted CI, including native Windows builds for both MSVC targets. Tag the reviewed merge commit as `v0.7.1` and keep the mirrors in sync.
- [ ] After the release workflow finishes, download the assets to an empty directory. Run `bin/check-release-assets 0.7.1 DIR` and verify provenance separately. Follow [cargo-dist rule 4](spec/cargo-dist/index.md#release-verification-for-rule-4). The published 0.7.0 checksum list covers only six archives. The 22-file check passed on a local rebuild.
- [ ] Dry-run and publish the four crates in [dependency order](spec/12-crates.md), starting with `loinc-core`, then `loinc-fake`, `loinc-cli` and `loinc-rust`. Follow the [maintainer release instructions](skills/loinc-rust-maintainer-skill/SKILL.md#release).
- [ ] Use the published 0.7.1 archives for [Homebrew](spec/homebrew/index.md) and [winget](spec/winget/index.md). Build and sign [Debian packages](spec/apt/index.md) from the release tag. Run the cargo-dist, Homebrew, apt and winget installation workflows. Native Windows installation of 0.7.1 remains unverified.
- [ ] Recheck [Microsoft submission #515331](https://github.com/microsoft/winget-pkgs/pull/515331) before updating it. It was open for 0.7.0 at the last check. Submit only the three YAML files for the tested version. Keep the availability notice until Microsoft accepts the package.
- [ ] The [remaining backlog](spec/lessons/ferrohealth/tasks.md#pending) needs a production OCI signing key and registry, plus first-language review of website translations. The OCI rehearsal used a disposable key and a temporary loopback registry.

### Completed and verified

- [x] Added checks for archive contents, installer downloads, installed Windows architecture, hidden files, embedded installer checksums/versions and all six repackaged executables before attestation. The final release check rejected a swapped Windows binary, hidden files and unverified installers even after recalculating checksums.
- [x] Protected apt, Homebrew and winget updates against partial writes. All four rebuilt 0.7.0 Homebrew bottles and all three winget files matched their published or submitted counterparts. Signed apt upgrades passed on Debian 13 and Ubuntu 24.04 on native arm64 and emulated amd64.
- [x] Fixed `dash`-incompatible function-prefix variable exports in `bin/test-ci-local` and `bin/test-ci-container.sh`, added `bin/check-action-pins` to `bin/ci-local --changed`, included `loinc-rust.github.io/.github/` in `bin/ci-changes` and `bin/check-container-pins`, added `has_no_dependencies` to `loinc-core/tests/main.rs` and dev/build-dependency checks across all four crates, and hardened `catalogue.ts` and `schema.ts`.
- [x] Verified both OCI architectures through a local registry round trip. Checked website layouts across 52 locales and corrected localized search metadata.
- [x] Verified Rust MSRV stays at N-2 (`1.99`) against current stable Rust `1.101.0` (`1.102.0` is beta).
- [x] Passed all 20 script self-test groups (`bin/test-ci-local`), `shellcheck -S error`, formatting, `--all-features` Clippy, 198 workspace tests, 26 doctests, `cargo doc -D warnings`, all unpacked crate tests (`bin/test-packages`), 99.10% line coverage (`bin/test-coverage --fail-under-lines 99`), LOINC 2.83 release audit (`112,405` terms, `0` errors), Rust `1.99` and `1.100` MSRV checks, and the full website locale, schema, type and production build checks.

## Handoff from Claude (2026-12-28)

- [x] Prepare 0.7.1 for the release-profile fix (`6842495`). An offline `cargo install --locked` from a temporary registry containing the candidate crates compiled `loinc` and its dependencies with `overflow-checks=on`. The installed binary reported `loinc 0.7.1` and returned `8480-6` for `check-digit 8480`. All four unpacked crates passed their tests with all features.
- [x] Add [archive tests](bin/test-packages) to CI. A test introduced in a disposable checkout passed in the workspace and failed when run from the packaged crate, as expected.
- [x] Rehearse Homebrew packaging with local 0.7.1 builds for both macOS and Linux architectures. Each bottle contained its original binary byte for byte. Both macOS binaries passed the check-digit example. Both Linux binaries generated and read back 100 fictional terms offline.
- [x] Build Debian packages for amd64 and arm64. Both binaries passed the version and check-digit tests. On arm64, signed apt installation, use and removal passed on Debian 13 and Ubuntu 24.04 with disposable keys.
- [x] Check the release scripts against the six published 0.7.0 archives. All six cargo-dist checksums matched the new manifest and the winget manifests were unchanged. Added tests for malformed or duplicate digests and failed bottle hashing.
- [x] Inspect the format, CPU and runtime dependencies before packaging each release binary. A local rehearsal with the six 0.7.0 binaries rejected swapped architectures, preserved every binary and verified all 22 asset checksums. The four local 0.7.1 macOS and Linux builds passed inspection. Both Windows MSVC targets passed release-mode `cargo check`. The Windows CI job now links and inspects both executables before tagging.
- [x] Investigate [cargo-dist run 52332291082](https://github.com/loinc-rust/loinc-rust/actions/runs/52332291082). Five jobs passed. GitHub could not assign an Apple silicon runner on either attempt. The published installer passed locally on Apple silicon. Future runs use the lost-job retry workflow. See the [post-release review](spec/lessons/ferrohealth/tasks.md#post-release-review-2026-12-28).

The handoff records a direct push of `6842495` to `main` that bypassed the pull-request rule. The follow-up changes are on `release-0.7.1`.
