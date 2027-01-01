# Tasks

## Release 0.7.2 (2027-01-01)

Published `0.7.2` from signed tag `v0.7.2` at `24a0b7d` ([PR #38](https://github.com/loinc-rust/loinc-rust/pull/38)): the December 31 audit fixes (PR #37) and help with exit 0 for bare `loinc fake`.
All 22 release assets passed `bin/check-release-assets 0.7.2`, the six archives and both installers passed `gh attestation verify`, and the four crates are on crates.io.
Published the website, apt packages, Homebrew bottles and formula, Scoop manifest and Chocolatey package; the `dist.yml`, `apt.yml`, `homebrew.yml`, `scoop.yml`, `winget.yml` and `chocolatey.yml` runs passed.
No signed OCI image was published: there is no production signing key or registry yet.

- [ ] Chocolatey approval of 0.7.2.
- [ ] Microsoft acceptance of [winget-pkgs#524941](https://github.com/microsoft/winget-pkgs/pull/524941) (0.7.2).

## Release 0.7.1 (2026-12-29)

Published `0.7.1` from signed tag `v0.7.1` at `52f9e21` ([PR #30](https://github.com/loinc-rust/loinc-rust/pull/30)).
GitHub, GitLab, and Codefloe received `main` and `v0.7.1`. All 22 release
assets and six executable pairs passed `bin/check-release-assets 0.7.1`, and
all six archives plus both `cargo-dist` installers passed `gh attestation verify`.
All four crates (`loinc-core`, `loinc-fake`, `loinc-cli`, `loinc-rust`) are
published at `0.7.1` on crates.io. The website subtree (`a837a7f`) is deployed
to `loinc-rust/loinc-rust.github.io`, `loinc` `0.7.1-1` (`amd64`, `arm64`) is
published to `loinc-rust/apt` (`62c36b8`), and the four Homebrew bottles are
published to `loinc-rust/homebrew-tap` (`loinc-0.7.1`).
[Tasks T49–T68](spec/lessons/ferrohealth/tasks.md#post-release-review-2026-12-28)
record the implementation and verification details.

### Remaining backlog

- [x] Microsoft accepted [submission #515331](https://github.com/microsoft/winget-pkgs/pull/515331) (`0.7.1`) on 2027-01-01, and the winget availability notices are removed.
- [x] Publish `loinc` 0.7.1 to the Chocolatey Community Repository (`spec/chocolatey/index.md`). Chocolatey approved it on 2026-12-30, and the availability notices are removed.
- [ ] The [remaining backlog](spec/lessons/ferrohealth/tasks.md#pending) needs a production OCI signing key (`CONTAINER_SIGNING_KEY`) and primary registry (`LOINC_OCI_REPOSITORY`), plus first-language review of website translations.

### Audit archive assessment (2026-12-30)

Reviewed and archived the three historical audit reports previously in `docs/audits/` (`2026-12-22`, `2026-12-25`, and `2026-12-26`):

- **2026-12-22 (F1–F26)**: All 26 findings (CSV recovery, invalid UTF-8 row errors, duplicate header rejection, crate license texts, `--force` overwrite guard, pre-push hook integrity, 99% coverage floor, CI gaps, tag/version checks, CLI/error fixes, golden fake-data tests, `Scale` `#[non_exhaustive]`, streaming CLI queries, and GitHub repo protections) were resolved and verified in `0.5.0`–`0.6.0` (T9–T24).
- **2026-12-25 (F27–F36)**: All 10 findings (concurrent fake-data writes, atomic release rollback, changed-scope base validation, shell/site error propagation, changed-mode pre-push cache key, `last_line` after EOF, CLI kind/quoting/control-char handling, bounded `retry-lost-jobs` errors, and bounded-memory limited queries) were resolved and verified in `0.6.1`.
- **2026-12-26 (F01–F17)**: All 17 findings (OCI scan-before-publish gate, lockfile identity coverage, SBOM/provenance input verification, negative test isolation, independent transfer/runtime verification, stage-aware container pin checks, no-cache for skipped checks, workspace input errors, non-empty benchmark validation, README example tests, streamed JSON output, 1 MiB CSV record limit, Windows path escaping, separate bundle staging, docs alignment, installer pin checks, and build-only manual release default) were resolved and verified in `0.6.2`–`0.7.1` (T25–T41).
- **Advice**: Keep the remaining backlog focused on the three open external/owner items above (monitoring WinGet PR `#515331`, provisioning `CONTAINER_SIGNING_KEY` and `LOINC_OCI_REPOSITORY`, and first-language translation review).

### Completed and verified

- [x] Merged [PR #30](https://github.com/loinc-rust/loinc-rust/pull/30) with all 11 hosted CI checks passing, tagged `v0.7.1` (`52f9e21`), and synced GitHub, GitLab, and Codefloe.
- [x] Verified all 22 `v0.7.1` release assets (`bin/check-release-assets 0.7.1`) and SLSA v1 build provenance attestations (`release.yml` run `52604195355`).
- [x] Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` `0.7.1` to crates.io in dependency order.
- [x] Deployed the website (`a837a7f`) and refreshed `../loinc-rust.github.io`, published `loinc 0.7.1-1` (`amd64`, `arm64`) to `loinc-rust/apt` (`62c36b8`), published four Homebrew bottles (`loinc-0.7.1`) and updated `homebrew-tap/Formula/loinc.rb`, generated `target/winget/manifests/l/loinc-rust/loinc/0.7.1`, and verified all four installer workflows (`dist.yml` `52630809025`, `apt.yml` `52630827519`, `homebrew.yml` `52636839728`, `winget.yml` `52646678562`).
- [x] Updated [microsoft/winget-pkgs#515331](https://github.com/microsoft/winget-pkgs/pull/515331) to `0.7.1`, applied the Fedora 45 container digest update (`sha256:6c31b01881a9df4df772618565cce0d229b7093a120b4d16d6ad809d29a13553`), and updated website devDependencies (`@lilydesignsystem/svelte-headless` `0.26.0`, `playwright-core` `1.66.1`).
- [x] Added checks for archive contents, installer downloads, installed Windows architecture, hidden files, embedded installer checksums/versions and all six repackaged executables before attestation.
- [x] Fixed `dash`-incompatible function-prefix variable exports in `bin/test-ci-local` and `bin/test-ci-container.sh`, added `bin/check-action-pins` to `bin/ci-local --changed`, included `loinc-rust.github.io/.github/` in `bin/ci-changes` and `bin/check-container-pins`, added `has_no_dependencies` to `loinc-core/tests/main.rs` and dev/build-dependency checks across all four crates, and hardened `catalogue.ts` and `schema.ts`.
- [x] Verified Rust MSRV stays at N-2 (`1.99`) against current stable Rust `1.101.0` (`1.102.0` is beta).

## Handoff from Claude (2026-12-28)

- [x] Prepare 0.7.1 for the release-profile fix (`6842495`). An offline `cargo install --locked` from a temporary registry containing the candidate crates compiled `loinc` and its dependencies with `overflow-checks=on`. The installed binary reported `loinc 0.7.1` and returned `8480-6` for `check-digit 8480`. All four unpacked crates passed their tests with all features.
- [x] Add [archive tests](bin/test-packages) to CI. A test introduced in a disposable checkout passed in the workspace and failed when run from the packaged crate, as expected.
- [x] Rehearse Homebrew packaging with local 0.7.1 builds for both macOS and Linux architectures. Each bottle contained its original binary byte for byte. Both macOS binaries passed the check-digit example. Both Linux binaries generated and read back 100 fictional terms offline.
- [x] Build Debian packages for amd64 and arm64. Both binaries passed the version and check-digit tests. On arm64, signed apt installation, use and removal passed on Debian 13 and Ubuntu 24.04 with disposable keys.
- [x] Check the release scripts against the six published 0.7.0 archives. All six cargo-dist checksums matched the new manifest and the winget manifests were unchanged. Added tests for malformed or duplicate digests and failed bottle hashing.
- [x] Inspect the format, CPU and runtime dependencies before packaging each release binary. A local rehearsal with the six 0.7.0 binaries rejected swapped architectures, preserved every binary and verified all 22 asset checksums. The four local 0.7.1 macOS and Linux builds passed inspection. Both Windows MSVC targets passed release-mode `cargo check`. The Windows CI job now links and inspects both executables before tagging.
- [x] Investigate [cargo-dist run 52332291082](https://github.com/loinc-rust/loinc-rust/actions/runs/52332291082). Five jobs passed. GitHub could not assign an Apple silicon runner on either attempt. The published installer passed locally on Apple silicon. Future runs use the lost-job retry workflow. See the [post-release review](spec/lessons/ferrohealth/tasks.md#post-release-review-2026-12-28).

The handoff records a direct push of `6842495` to `main` that bypassed the pull-request rule. The follow-up changes were merged in [PR #30](https://github.com/loinc-rust/loinc-rust/pull/30) for `0.7.1`.
