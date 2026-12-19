# AGENTS.md

See [CLAUDE.md](CLAUDE.md). The `spec/` directory is the source of truth.
Agent skills are in [`skills/`](skills).

## Local CI and hooks

- Install git hooks once per clone: `make install-hooks` (runs `bin/install-hooks`, setting `core.hooksPath` to `.githooks`).
- Default smoke gate: `make smoke` (or `bin/ci-local --smoke` — fast shell/markdown checks, `bin/test-ci-local`, `cargo fmt`, `cargo clippy`, `cargo nextest run --profile smoke --lib`).
- Changed-scope gate: `make test-changed` (`bin/ci-local --changed [BASE]`, classified by `bin/ci-changes`; docs/site-only changes skip Cargo).
- Deeper local gates: `make ci-fast` (`--fast`: full nextest suite, doctests, `cargo doc`, site checks) and `bin/ci-local --full` (adds `--all-features` clippy, site build, and MSRV).
- Self-tests: `make test-ci-local` (`bin/test-ci-local`).
- Hook env overrides: `CI_PRE_PUSH_MODE=smoke|changed|fast|full|off`, `CI_PRE_PUSH_NO_CACHE=1`, `CI_PRE_PUSH_DRY_RUN=1`; runner overrides: `CARGO_NEXTEST=0`, `CI_KEEP_CACHE=1`.
- See [`spec/tests/optimizations/index.md`](spec/tests/optimizations/index.md) for measured timings and what stays deferred to `--fast`, `--full`, and hosted CI.
