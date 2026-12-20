# CLAUDE.md

Rust workspace for LOINC® tooling, plus the project website.

## Commands

- Test: `cargo test`
- Lint (must stay clean): `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Hooks: `make install-hooks` (installs `.githooks/`)
- Local CI: `make smoke` (`bin/ci-local --smoke`), `make test-changed` (`bin/ci-local --changed`), `make ci-fast` (`bin/ci-local --fast`), `bin/ci-local --full`
- Example: `cargo run --example lookup -- path/to/Loinc.csv 8480-6`
- Release audit: `cargo run --release --example check_release -- VERSION path/to/Loinc.csv [path/to/AccessoryFiles]`
- MSRV (N-2, N-1): `make ci-minimum-supported-rust-version`
- Coverage: `make test-coverage` (cargo-llvm-cov). Benchmarks: `make test-benchmarks` (std-only `examples/search_bench`; record in `BENCHMARKS.md`)
- Mutants: `cargo mutants --profile mutants`
- Publish the crate: `cargo publish -p loinc-rust`
- Website: `cd loinc-rust.github.io && pnpm install && pnpm run dev`. Publish with `make publish` (or `make github-pages`); see `spec/monorepo-github-pages/`. The sibling `~/git/loinc-rust/loinc-rust.github.io` is a read-only export: never edit it, only `git pull --ff-only`.

## Layout

- `loinc-rust/`: the `loinc-rust` crate (`use loinc_rust::...`) (codes, parts, terms, CSV/table reader, store).
- `loinc-rust/tests/main.rs`: the one integration-test binary; other test files are its modules (`autotests = false`).
- `spec/`: the rules the code implements. Cite them as `spec/NN rule M`. Open tasks: `spec/lessons/ferrohealth/tasks.md`.
- `skills/`: agent skills for crate users and for maintainers.
- `loinc-rust.github.io/`: the SvelteKit 3 + Lily Design System site, a git subtree published to the `loinc-rust/loinc-rust.github.io` repo.

## Rules

1. Spec-driven: behavior changes start in `spec/`, and every new spec rule gets a test.
2. Zero external dependencies, dev-dependencies included.
3. No `unsafe`: `#![forbid(unsafe_code)]` at every crate root.
4. Strict clippy lints (workspace `Cargo.toml`): checked arithmetic, no `as`, no panics or unwraps outside tests.
5. Never commit LOINC release files (`Loinc.csv` and the rest). Tests use a few hand-typed rows carrying the LOINC copyright notice.
6. Public error enums are `#[non_exhaustive]`. Public APIs never panic.
7. MSRV is the current stable release minus two (`rust-version` in `Cargo.toml`).
