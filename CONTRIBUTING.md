# Contributing

Thank you for helping. Issues and pull requests are welcome on
<https://github.com/loinc-rust/loinc-rust>.

1. Behavior changes start in [`spec/`](spec); every new spec rule gets a test.
2. Keep the crates free of dependencies (dev-dependencies included) and of
   `unsafe`. The one exception is `loinc-cli`, which uses `clap`
   ([spec/11](spec/11-cli.md) rule 1). Public APIs never panic; public error enums are
   `#[non_exhaustive]`.
3. Install git hooks once per clone with `make install-hooks`. Before a pull
   request, run:

   ```sh
   make ci-fast
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   bin/test-packages
   make ci-minimum-supported-rust-version
   ```

   `bin/test-packages` runs the tests from all four crate archives in a temporary
   directory. Run `cargo test` first to cache the dependencies it needs offline.

4. Never commit LOINC release files (`Loinc.csv` and the rest). Tests use a
   few hand-typed rows carrying the LOINC copyright notice.

See [CLAUDE.md](CLAUDE.md) for the full rule list and
[the maintainer skill](skills/loinc-rust-maintainer-skill/SKILL.md) for the
release workflow. Report security issues privately: see [SECURITY.md](SECURITY.md).

By contributing you agree your work is licensed as MIT OR Apache-2.0.
