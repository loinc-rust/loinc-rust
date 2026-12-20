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
2. Implement in `loinc-rust/src/`. No dependencies (dev-dependencies too),
   no `unsafe`, no panics, checked arithmetic, no `as` (workspace lints and
   `clippy.toml`).
3. Integration tests live in `loinc-rust/tests/` as modules of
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
| `make ci-fast` | full tests, doctests, rustdoc, and site checks (`bin/ci-local --fast`) |
| `bin/ci-local --full` | adds `--all-features` clippy, site build, and MSRV |
| `make ci-minimum-supported-rust-version` | `cargo check` on Rust N-2 (MSRV) and N-1 |
| `make test-coverage` | cargo-llvm-cov summary (`bin/test-coverage --html`) |
| `make test-benchmarks` | release search benchmark; record in `BENCHMARKS.md` |
| `cargo mutants --profile mutants` | mutation testing |

## Toolchain

`rust-toolchain.toml` pins the current stable (N). `rust-version` in
`Cargo.toml` is N-2; when N moves, bump both, the CI `msrv` job and
`dtolnay/rust-toolchain@1.NN` together.

## Release

1. Bump `version` in the workspace `Cargo.toml` (semver; additions are minor
   before 1.0 only when they break callers).
2. `cargo publish -p loinc-rust --dry-run`, then `cargo publish -p loinc-rust`.
3. Tag `vX.Y.Z`, push `main` and the tag to `origin` (GitHub, GitLab,
   Codeberg, Codefloe push URLs).
4. Website: `make publish` (subtree split of `loinc-rust.github.io/` to the
   `pages` remote), then `git -C ~/git/loinc-rust/loinc-rust.github.io pull --ff-only`.
   See `spec/monorepo-github-pages/`.

If a publish login is missing or fails, stop and report; do not work around it.

## Open work

`spec/lessons/ferrohealth/tasks.md` lists tasks and what blocks them.
