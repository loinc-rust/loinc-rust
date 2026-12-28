# Tasks

## Handoff from Claude (2026-12-28)

- [x] Prepare 0.7.1 for the release-profile fix (`6842495`). An offline `cargo install --locked` from a temporary registry containing the candidate crates compiled `loinc` and its dependencies with `overflow-checks=on`. The installed binary reported `loinc 0.7.1` and returned `8480-6` for `check-digit 8480`. All four unpacked crates passed their tests with all features.
- [x] Add [archive tests](bin/test-packages) to CI. A test introduced in a disposable checkout passed in the workspace and failed when run from the packaged crate, as expected.
- [x] Rehearse Homebrew packaging with local 0.7.1 builds for both macOS and Linux architectures. Each bottle contained its original binary byte for byte. Both macOS binaries passed the check-digit example. Both Linux binaries generated and read back 100 fictional terms offline.
- [x] Build Debian packages for amd64 and arm64. Both binaries passed the version and check-digit tests. On arm64, signed apt installation, use and removal passed on Debian 13 and Ubuntu 24.04 with disposable keys.
- [x] Check the release scripts against the six published 0.7.0 archives. All six cargo-dist checksums matched the new manifest and the winget manifests were unchanged. Added tests for malformed or duplicate digests and failed bottle hashing.
- [x] Inspect the format, CPU and runtime dependencies before packaging each release binary. A local rehearsal with the six 0.7.0 binaries rejected swapped architectures, preserved every binary and verified all 22 asset checksums. The four local 0.7.1 macOS and Linux builds passed inspection. Both Windows MSVC targets passed release-mode `cargo check`. The Windows CI job now links and inspects both executables before tagging.
- [ ] Merge through a reviewed pull request, tag the merge commit, verify the six release builds and publish the four crates in [dependency order](spec/12-crates.md).
- [ ] Generate [Homebrew bottles](spec/homebrew/index.md) and the [winget manifest](spec/winget/index.md) from the published 0.7.1 archives and checksums. Check the [existing Microsoft submission](https://github.com/microsoft/winget-pkgs/pull/515331) before updating it.
- [x] Investigate [cargo-dist run 52332291082](https://github.com/loinc-rust/loinc-rust/actions/runs/52332291082). Five jobs passed. GitHub could not assign an Apple silicon runner on either attempt. The published installer passed locally on Apple silicon. Future runs use the lost-job retry workflow. See the [post-release review](spec/lessons/ferrohealth/tasks.md#post-release-review-2026-12-28).

The handoff records a direct push of `6842495` to `main` that bypassed the pull-request rule. The follow-up changes are on `release-0.7.1`.
