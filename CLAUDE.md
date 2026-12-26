# CLAUDE.md

Rust workspace for LOINC® tooling, plus the project website.

## Commands

- Test: `cargo test`
- Lint (must stay clean): `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Hooks: `make install-hooks` (installs `.githooks/`)
- Local CI: `make smoke` (`bin/ci-local --smoke`), `make test-changed` (`bin/ci-local --changed`), `make ci-fast` (`bin/ci-local --fast`), `bin/ci-local --full`
- Container (rootless Podman): `make container` (`bin/make-container --arch all`), `make scan-container` (`bin/scan-container`), `make test-container` (`bin/test-container`); see `spec/containerization-with-podman/`
- Example: `cargo run --example lookup -- path/to/Loinc.csv 8480-6`
- Release audit: `cargo run --release --example check_release -- VERSION path/to/Loinc.csv [path/to/AccessoryFiles]`
- MSRV (N-2, N-1): `make ci-minimum-supported-rust-version`
- Coverage: `make test-coverage` (cargo-llvm-cov). Benchmarks: `make test-benchmarks` (std-only `examples/search_bench`; record in `BENCHMARKS.md`)
- Mutants: `cargo mutants --profile mutants`
- CLI: `cargo run -p loinc-cli -- <SUBCOMMAND>` (the `loinc` binary; `fake release ./fake` makes fictional test data)
- Publish the crates, in order: `cargo publish -p loinc-core`, `-p loinc-fake`, `-p loinc-cli`, `-p loinc-rust` (`make publish-crate`)
- Website: `cd loinc-rust.github.io && pnpm install && pnpm run dev`. Publish with `make publish` (or `make github-pages`); see `spec/monorepo-github-pages/`. The sibling `~/git/loinc-rust/loinc-rust.github.io` is a read-only export: never edit it, only `git pull --ff-only`.

## Layout

- `loinc-rust/`: the `loinc-rust` wrapper crate: re-exports the others behind features (`spec/12`).
- `loinc-core/`: the `loinc-core` crate (`use loinc_core::...`) (codes, parts, terms, CSV/table reader, store).
- `loinc-core/tests/main.rs`: the one integration-test binary; other test files are its modules (`autotests = false`).
- `loinc-fake/`: the `loinc-fake` crate: seeded, fictional LOINC-shaped codes, tables, and release directories (`spec/10`).
- `loinc-cli/`: the `loinc-cli` crate: the `loinc` binary, a thin clap layer over the two libraries (`spec/11`).
- `spec/`: the rules the code implements. Cite them as `spec/NN rule M`. Open tasks: `spec/lessons/ferrohealth/tasks.md`.
- `skills/`: agent skills for crate users and for maintainers.
- `loinc-rust.github.io/`: the SvelteKit 3 + Lily Design System site, a git subtree published to the `loinc-rust/loinc-rust.github.io` repo.

## Rules

1. Spec-driven: behavior changes start in `spec/`, and every new spec rule gets a test.
2. Zero external dependencies, dev-dependencies included. The one exception is `loinc-cli` → `clap` (builder API, default features off; `spec/11` rule 1). Adding any other dependency, or a clap feature, changes that spec first; both crates' `tests/main.rs` check their dependency lists.
3. No `unsafe`: `#![forbid(unsafe_code)]` at every crate root.
4. Strict clippy lints (workspace `Cargo.toml`): checked arithmetic, no `as`, no panics or unwraps outside tests.
5. Never commit LOINC release files (`Loinc.csv` and the rest). Tests use a few hand-typed rows carrying the LOINC copyright notice.
6. Public error enums and `Scale` are `#[non_exhaustive]`. Public APIs never panic.
7. MSRV is the current stable release minus two (`rust-version` in `Cargo.toml`).
