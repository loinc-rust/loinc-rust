# Testing and local CI optimizations

Local developer feedback and pre-push verification for `loinc-rust` without weakening compiler lints, `overflow-checks = true`, `retries = 0`, or hosted CI coverage.

## Overview

The repository hosts a four-crate Rust workspace and a SvelteKit static website (`loinc-rust.github.io/`). The only direct external Rust dependency is clap in `loinc-cli`. The unit, integration, and example tests use small hand-typed in-memory fixtures (the `Loinc_2.83/` directory is gitignored and used only for manual release audits and benchmarks). Even on a fast codebase, running every check unconditionally (integration tests, doctests, `rustdoc`, `--all-features` clippy, SvelteKit checks, and MSRV checks across multiple toolchains) adds multi-second overhead on every pre-push hook—especially across the three `origin` push mirrors, where an uncached `pre-push` hook would otherwise repeat the suite three times.

The local CI layer separates cheap fail-fast smoke checks from deeper local suites and hosted CI:

1. **Change classification (`bin/ci-changes`)**: classifies working-tree, staged, untracked, `--base REF`, or `--stdin` paths into `rust`, `crates` (the workspace crates), `docs`, `site`, `scripts`, and `ci`. Docs-only and site-only changes set `rust=false`; website workflow files (`loinc-rust.github.io/.github/*`) set both `site=true` and `ci=true`. An invalid base or failed Git command fails classification.
2. **Tiered runner (`bin/ci-local`)**: provides `--smoke` (default), `--scripts` (shell, Markdown, and self-test checks with no Cargo), `--changed [BASE]`, `--fast`, and `--full`, plus `--list` and `--keep-going`. Every shell syntax and website command must pass, including intermediate commands. `--changed` runs both action-pin and container-pin checks whenever `scripts=true` or `ci=true`. `--keep-going` still reports failure. Missing required website or MSRV prerequisites fail the selected mode and prevent a success stamp. Repository tests require every input in a workspace and skip only standalone packaged crates.
3. **Nextest profiles (`.config/nextest.toml`)**:
   - `[profile.default]`: `fail-fast = false`, `retries = 0`, `slow-timeout = { period = "60s" }`.
   - `[profile.ci]`: `retries = 0`, `fail-fast = false`, `slow-timeout = { period = "60s" }`.
   - `[profile.smoke]`: `fail-fast = true`, `retries = 0`, `status-level = "fail"`, `final-status-level = "slow"`.
   - Fallback to `cargo test` when `cargo-nextest` is absent or `CARGO_NEXTEST=0` is set.
4. **Clean-room environment sanitization**: unless `CI_KEEP_CACHE=1` is set, `bin/ci-local` clears `kache`/`sccache` compiler wrappers, `rustdoc` shims, `HOST_CC`/`HOST_CXX` wrappers, and `CARGO_TARGET_*_RUNNER` variables so local runs match a clean environment and avoid wrapper/shim overhead.
5. **Pre-push deduplication (`.githooks/pre-push`, `bin/install-hooks`)**: checks each distinct commit being pushed. A commit that is `HEAD` of a clean working tree is checked in place; any other is checked in a temporary worktree, so uncommitted edits and the branch checked out never stand in for what is pushed. A commit without `bin/ci-local`, such as a subtree export of the website or tap, has nothing to check. The stamp at `$(git rev-parse --git-dir)/ci-local-pre-push.stamp` holds the last 20 successful checks, each with its `CI_PRE_PUSH_MODE` (`smoke|changed|fast|full|off`). The first mirror runs the check and writes the stamp. Other mirrors reuse matching stamps unless `CI_PRE_PUSH_NO_CACHE=1` is set. Supports `CI_PRE_PUSH_DRY_RUN=1`. In changed mode, each pushed tip is paired with its own resolved comparison commit. Only identical pairs share a stamp. Use smoke checks when no reliable comparison is available.
6. **Self-tests (`bin/test-ci-local`)**: verifies `bin/ci-changes`, `bin/ci-local --list` and `CARGO_NEXTEST=0`, docs-only zero-Cargo skip via an isolated temp repo with a failing `cargo` trap, 4-mirror `.githooks/pre-push` stamp deduplication, and that the hook checks the commits pushed.
7. **Action pins (`bin/check-action-pins`)**: every workflow, the website's included, names each action by full commit with its version in a comment (`owner/name@COMMIT # vX.Y.Z`), because a tag can be moved to other code. Dependabot updates both. Rust comes from the runner's own `rustup`, not an action.
8. **Lost jobs (`bin/retry-lost-jobs`, `retry.yml`)**: GitHub cancels a job that waits 15 minutes for a runner, which happens often on macOS and marks the run as failed though nothing ran. When that happens to `macos.yml`, `homebrew.yml`, `dist.yml` or `release.yml`, `retry.yml` runs those jobs again, up to 6 times. It never retries a job that started and failed, or a run that somebody cancelled. Status polling stops after three consecutive API failures. A successful poll resets this count independently of the rerun budget. Run macOS tests on pull requests, nightly and on demand. Superseded pull request runs may be cancelled.
9. **rustdoc**: every rustdoc check, local and hosted, uses `--all-features` and `-D warnings`.
10. **Workflow tests**: a repository test that requires a workflow to run a command finds it in a `run:` step, ignoring comments. A mention elsewhere does not count.
11. **Downloads in workflows**: a workflow runs a third-party script or program that it downloads only after checking a pinned SHA-256, and installs a Cargo tool only at a named version.
12. **Required checks**: the `main` ruleset requires these checks, so each workflow runs on every pull request: `fmt + clippy + test`, `Test on Windows`, `Scripts, git hook, and Markdown`, `Line coverage of at least 99%`, `MSRV (current stable minus 2)`, `Website (check + build)`, `Test on macOS`, `Podman independence (ubuntu-latest)`, `Podman independence (ubuntu-24.04-arm)`, `Verify transferred bundle (amd64)` and `Verify transferred bundle (arm64)`. A test keeps the names matching the jobs. Renaming a job also means changing the ruleset. Administrators can bypass it.

## Measured timings

The self-test suite has grown since these measurements: in CI run `52793717385` (2026-12-30, `ubuntu-latest`), `bin/ci-local --scripts` ran 22 self-test groups in about 22 s.

Historical measurements on macOS (`aarch64-apple-darwin`, Rust `1.100.1`, `cargo-nextest 0.9.149`) using `/usr/bin/time -p`:

### Baseline (before)

| Command | Wall (`real`) | User (`user`) | Sys (`sys`) | Notes |
| --- | ---: | ---: | ---: | --- |
| `cargo fmt --all -- --check` | 0.08s | 0.05s | 0.01s | formatting check |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` (cold crate) | 0.91s | 0.30s | 0.14s | 7 targets checked |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` (warm) | 0.25s | 0.08s | 0.03s | with `kache` wrapper |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` (warm, clean-room) | 0.11s | 0.07s | 0.02s | without `kache` wrapper |
| `cargo test --workspace` (compile + run: 36 lib + 44 main + 6 example + 2 doc) | 1.70s | 2.82s | 0.61s | 88 tests total |
| `cargo test --workspace` (warm) | 0.32s | 0.21s | 0.11s | incremental no-op build |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | 0.27s | 0.14s | 0.06s | API doc check |

### After optimization

| Command | Wall (`real`) | User (`user`) | Sys (`sys`) | Notes |
| --- | ---: | ---: | ---: | --- |
| `bin/ci-local --smoke` (with `kache test-runner` before runner unset) | 2.29s | 1.71s | 1.26s | includes lib compile (`0.53s`), nextest (`0.085s`), self-tests |
| `bin/ci-local --smoke` (clean-room, warm) | 1.77s | 0.92s | 0.92s | includes `sh -n`, markdown hygiene, 4 self-test groups, `fmt`, `clippy`, 36 lib tests via nextest (`0.023s`) |
| `CARGO_NEXTEST=0 bin/ci-local --smoke` | 1.68s | 0.72s | 0.85s | `cargo test --lib` fallback (36 lib tests) |
| `bin/ci-local --fast` | 5.56s | 6.14s | 2.80s | adds 86 nextest tests (`0.173s`), 2 doctests, `cargo doc`, `locales` (`52 locales, 76 strings`), `svelte-check` |

## What stays deferred

To keep `--smoke` and default `pre-push` runs fast and fail-fast, the following checks stay deferred:

- **Deferred from `--smoke` to `--fast` (`make ci-fast`)**:
  - Integration tests (`loinc-core/tests/main.rs`) and example tests (`examples/check_release.rs`) via `cargo nextest run --profile ci --workspace --all-targets --all-features`.
  - Doctests (`cargo test --workspace --doc`).
  - Documentation build with `-D warnings` (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --all-features`).
  - Website static checks (`pnpm run check:locales` and `pnpm run check` in `loinc-rust.github.io/`).
- **Deferred from `--fast` to `--full` (`bin/ci-local --full`)**:
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
  - Full website generator and production Vite build (`pnpm run gen:crates ..`, `pnpm run check:locales`, `pnpm run check`, `pnpm run build`).
  - Multi-toolchain MSRV check (`bin/make-ci-minimum-supported-rust-version`, checking Rust `N-2` and `N-1`).
- **Deferred to manual scripts / hosted GitHub Actions CI (`.github/workflows/`)**:
  - After the workspace tests populate Cargo's cache, Linux CI runs `bin/test-packages` offline to test every target and doctest in the four crate archives ([spec/12 rule 7](../../12-crates.md)).
  - Clean Linux (`ubuntu-latest`) hosted CI runs for `fmt + clippy + test + doc`, `bin/ci-local --scripts`, line coverage of at least 99% (`bin/test-coverage --fail-under-lines 99`, every feature, pinned toolchain), `MSRV (1.99)`, and `Website (check + build)` on every push to `main` and pull request (`ci.yml`), and the tests on Windows (`windows-latest`).
  - After the static build, the hosted website job runs `pnpm run test:browser` with Playwright Core and the runner's Chrome. Local gates do not require a browser.
  - The tests on macOS for pull requests, nightly and on demand (`macos.yml`, `gh workflow run macos.yml`). They do not run on every push because GitHub cancels a job that waits 15 minutes for a free macOS runner, which marked `main` as failed with no test run.
  - Release-mode search benchmarks (`make test-benchmarks`).
  - Full LOINC release validation (`cargo run --release --example check_release -- VERSION path/to/Loinc.csv [AccessoryFiles]`).
