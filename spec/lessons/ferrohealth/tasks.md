# Proposed tasks

The priorities follow the [assessment](index.md). Each checkbox describes a separately verifiable outcome.

## First priority — identifiers and import fidelity

- [x] **T1. Specify published term identifiers.** Amend spec/01 rules 4–6 and the table/store specs to distinguish strict checksum validation from accepting a documented release identifier. Limit exceptions to exact spellings in Appendix C.1. Document the invariant of `LoincCode`, what `from_item` computes, and how a caller checks the digit on a value returned by the table. Two spellings sharing an item number must remain distinct keys with deterministic ordering. [Term code rules](../../01-loinc-code.md) · [Appendix C.1](https://loinc.org/kb/users-guide/calculating-mod-10-check-digits/terms-with-invalid-check-digits)
- [x] **T2. Carry an exception through the public API.** Cover the table reader, store, string lookup, formatting and lookup example. A hand-written `11491-6` row must load and be retrievable by that exact string. Searching or looking up the computed spelling must never alias the published row. Keep strict parsing of `8480-5` a typed mismatch, unknown mismatches during import a line-and-column error, and duplicate published codes an error at the second row. Exercise the documented exception set and include a normal code with the same item number in a synthetic identity test. [Table reader](../../../loinc-core/src/table.rs) · [Lookup example](../../../loinc-core/examples/lookup.rs) · [Existing integration tests](../../../loinc-core/tests/main.rs)
- [x] **T3. Correct the prefix documentation and add opt-in verification.** Update spec/02 rule 3 and the matching API docs. Specify a verifier that includes the prefix in the calculation, with a known published identifier and an altered check digit for each of `LP`, `LA`, `LL` and `LG`. Verify the expected digits from independently sourced examples. Keep the shape parser's current round trip for a syntactically valid mismatch. [Prefix implementation](../../../loinc-core/src/prefixed.rs) · [Appendix C.2](https://loinc.org/kb/users-guide/calculating-mod-10-check-digits/calculating-the-check-digit-for-loinc-parts-answers-and-other-identifiers-with-characters)
- [x] **T4. Check a caller-supplied release.** Run the streaming reader to exhaustion on an explicitly identified version and report row, success and error counts by cause. Then load the same file through the store and check distinct-code counts and exact lookup of any documented exceptions present. Record the version, counts and first actionable diagnostic. Keep release rows outside the repository. This distinguishes other field or enum problems from the checksum failure. [Reader rules](../../05-loinc-table.md) · [Store rules](../../06-store.md)

## Next feature — coded Parts

- [x] **T5. Read Part records and primary links.** Draft the accessory-file spec from the publisher's field definitions. Start with separate `BufRead` inputs and reuse the local CSV decoder. Require an `LP` in the Part column, preserve Part type and property, and distinguish the term and Part ends of a link. Test reordered headers, double-quoted fields, a wrong prefix and a bad row followed by a good row. Errors should identify the input, starting line and column where applicable. [LOINC Part File](https://loinc.org/kb/accessory-files/part-file) · [CSV decoder](../../../loinc-core/src/csv.rs)
- [x] **T6. Query terms by Part ID.** Build an optional collection from one release's terms, Parts and links. Specify handling for repeated edges and missing endpoints. Verify two terms linked to the same Part, two different Parts with identical text, and a term with multiple primary links. Return unique terms in numeric code order. Loading a lone term table and filtering by axis text should still pass their existing tests. [Store rules](../../06-store.md)

## Conditional work

- [x] **T7. Measure search when a workload warrants it.** Compare load time, peak resident memory and repeated query latency for code lookup, substring search and exact Part or class filters. Record release, row count, machine, build profile, query mix and result counts. Compare any candidate optimization to the current scan on mid-word matches, mixed case, synonyms, multiword queries, empty input and replacement via `insert`. Ship an index only if it meets the consumer's stated budget and returns identical ordered results. [Store implementation](../../../loinc-core/src/store.rs)
- [x] **T8. Add answer lists when a caller needs questionnaire bindings.** Specify and test ordered enumerated answers, an externally defined list, and one term with a panel-specific binding. Preserve list ID, answer ID, sequence, link type and context. Test the distinction between a missing input, a valid external list and a dangling link. Reuse T5's reader conventions. [LOINC Answer File](https://loinc.org/kb/accessory-files/answer-file)

## Audit work (2026-12-22)

From the [2026-12-22 audit](../../../docs/audits/2026-12-22.md); F numbers are its findings. The [plan](plan.md#audit-work-2026-12-22) gives the order. A linked "Planned" section holds each rule until its task ships: then move the rule into the numbered list, with a test.

### Before the next release

- [x] **T9. Recover from a CSV syntax error at the end of the record (F1).** Done when a row with a syntax error followed by a multi-line quoted field gives exactly one error, the next real row is read, and text inside the quoted field never comes back as a row. Cover a stray quote, text after a closing quote, and a quote that never closes, through the table reader and one accessory reader. [Spec/05](../../05-loinc-table.md)
- [x] **T10. Make invalid UTF-8 a row error (F6).** Done when a row with a Latin-1 byte gives an error naming its line and the rows after it are read. Compare load time with [BENCHMARKS.md](../../../BENCHMARKS.md) before and after. [Spec/05](../../05-loinc-table.md)
- [x] **T11. Reject a repeated header column (F7).** Done when a repeat of any column a reader uses is a header error naming the column, in all five readers, and a repeated unused column is still accepted. Consider moving `table.rs` onto the shared `rows.rs` first, so T10 and T11 are written once. [Spec/05](../../05-loinc-table.md)
- [x] **T12. Ship the license texts in every crate (F4).** Done when `cargo package --list` shows `LICENSE-MIT` and `LICENSE-APACHE` for all four crates, a test checks it, and a release carries them. [Spec/12](../../12-crates.md)
- [x] **T13. Do not overwrite a file with `fake table --output` (F5).** Done when an existing file is refused with exit status 1 and left unchanged, and `--force` replaces it. [Spec/11](../../11-cli.md)

### Tooling

- [x] **T14. Make the pre-push hook check what is pushed (F2, F3).** Done when `bin/test-ci-local` shows that a second edit to an already modified file runs the checks again, that pushing a commit other than `HEAD` does not pass unchecked, and that four mirrors still run the checks once. [Local CI rules](../../tests/optimizations/index.md)
- [x] **T15. Reach 99% line coverage (F8, F10).** Add `--all-features` to `bin/test-coverage` and make it use the pinned rustup toolchain, or say why it cannot. Test the CLI's error display, error sources, and failed writes, the two uncovered `main.rs` paths, and the three `vocabulary.rs` helpers. Done when `make test-coverage` reports at least 99% of lines; the audit measured 97.78%. Do not contrive tests for defensive branches. [Local CI rules](../../tests/optimizations/index.md)
- [x] **T16. Close the CI gaps (F9).** Run `bin/test-ci-local` and the shell and Markdown checks in CI, test on macOS (nightly and on demand), and, after T15, fail below 99% line coverage.
- [x] **T17. Check the release tag against the crate version (F11).** Done when `release.yml` stops before building if the tag is not `v` plus the workspace version. Decide on build provenance attestations and pinning third-party actions by commit. [Spec/homebrew](../../homebrew/index.md)

### Smaller fixes

- [x] **T18. Tidy the CLI's messages (F12-F15).** Escape control characters that `code` echoes, report kind `-` when none can be read, say why `lookup` rejects a malformed code, and quote the path in the commands `fake release` suggests. [Spec/11](../../11-cli.md)
- [x] **T19. Trim fully specified names and expose error sources (F16, F17).** Done when a part made only of spaces is an `EmptyPart` error, surrounding spaces are trimmed, and `PartsError` and `TableError::Field` return their inner error from `source()`. [Spec/03](../../03-parts.md)
- [x] **T20. Correct documentation and the publish target (F18, F20-F22).** State the Greek final sigma limit and the fake-code seed limit, or remove them. Fix the crate names and test count in `spec/README.md` and `spec/tests/optimizations/index.md`. Make `make publish-crate` match the maintainer skill. Check the version in `llms.json`. [Spec/06](../../06-store.md) [Spec/10](../../10-fake.md)

- [x] **T24. Second-pass findings (F23-F26).** Every reader has `last_line`, which shows how far a bad row ran; `lookup` order is specified; checksums pin the generated data; and header errors no longer blame the LOINC table. [Spec/05 rule 9](../../05-loinc-table.md) · [Spec/11 rule 6](../../11-cli.md)

### Decisions and measurements

- [x] **T21. Decide whether `Scale` becomes `#[non_exhaustive]` (F19).** It is a breaking change, so decide before the next breaking release, and consider `Status` and `ClassType` at the same time. Decided on 2026-12-23: `Scale` is, from 0.5.0, and `Scale::ALL` is a slice. `Status` and `ClassType` are unchanged. [Spec/03 rule 3](../../03-parts.md)
- [x] **T22. Measure a streaming path for one-off CLI queries.** `lookup`, `filter`, and `stats` build search text they never use. Record time and peak memory before and after in [BENCHMARKS.md](../../../BENCHMARKS.md). Keep code order and the duplicate-code error (spec/06 rules 1-2). Ship only if the gain is clear.
- [x] **T23. GitHub settings (owner).** Turn on Dependabot alerts and protect `main`. Done 2026-12-24, with two rulesets: nobody can force-push or delete `main`, and changes need a pull request with the six `ci.yml` jobs passing, which a repository admin can bypass. The second names the jobs, so renaming one in `ci.yml` means updating it.

## Status (2026-12-08)

Released as loinc-rust 0.2.0 on crates.io (tag `v0.2.0`).

- Done: T1 and T2 (spec/01 rule 7, all 14 Appendix C.1 codes), T5 (spec/07), T6 (spec/08), T7 (`examples/search_bench`, opt-in `SearchIndex`, results in [BENCHMARKS.md](../../../BENCHMARKS.md)), T8 (spec/09).
- T7 caveat: `search` stays a scan until a caller states a latency and memory budget; the index is opt-in.

## Status (2026-12-10)

Released as loinc-rust 0.2.1 on crates.io (tag `v0.2.1`), a maintenance release with no API change. Integration tests run as one
binary (`tests/main.rs`); new `make ci-minimum-supported-rust-version`,
`make test-coverage` (95.6% lines) and `make test-benchmarks`; agent skills
in `skills/`; CONTRIBUTING.md and SECURITY.md; GitHub private vulnerability
reporting on. Benchmarks stay a std-only example, not criterion, because of
the zero-dependency rule.

- [x] **Confirm pushes reach the GitLab, Codeberg and Codefloe mirrors.** Done 2026-12-10: `main` and tag `v0.2.1` reached all four push URLs.

## Status (2026-12-15)

Published [loinc-rust 0.2.2](https://crates.io/crates/loinc-rust/0.2.2) from commit `787b305`. GitHub, GitLab and Codefloe accepted tag `v0.2.2`.

- Completed T3. [Spec/02 rule 4](../../02-prefixed-code.md) links the algorithm and published examples for all four prefixes. `PrefixedCode::has_valid_check_digit()` verifies the prefix and item together. Parsing still preserves mismatches.
- Fixed blank lines before CSV headers and detection of quoted empty records in the table and accessory readers (spec/05 rule 3).
- Added the [release audit example](../../../loinc-core/examples/check_release.rs) for T4 and the accessory headers. Hand-written fixtures passed. No full release was available.
- Verified the website build, language tags, text direction and sitemaps for all 52 locales.

## Status (2026-12-15, 0.3.0)

Published [loinc-rust 0.3.0](https://crates.io/crates/loinc-rust/0.3.0) from commit `c56e9b9`. GitHub, GitLab and Codefloe accepted tag `v0.3.0`.

- Ran T4 and the accessory audit on LOINC 2.83 (`Loinc_2.83/LoincTable/Loinc.csv`, `LoincTableCore/LoincTableCore.csv`, and `AccessoryFiles/`).
  - Initial LOINC 2.83 audit diagnostics before fixes: `Loinc.csv` streamed `112,405` rows with `108,127` successes and `4,278` `SCALE_TYP unknown value` errors (first error: `line 145: SCALE_TYP: unknown scale "SemiQn"`, covering `4,277` `SemiQn` terms and `1` `*` term); `AnswerIndex` failed on `AnswerList.csv` line `27268` (`LL6607-7`, where `ExtDefinedYN` is `Y` with an illustrative `LA` placeholder row; `3` such lists in 2.83).
  - Updated [spec/03 rule 3](../../03-parts.md) and `Scale` to include `SemiQn` (`Scale::SemiQuantitative`) and `*` (`Scale::Variable`), and updated [spec/09 rules 6–7](../../09-answer-file.md) and `AnswerIndex` to accept illustrative `LA` placeholders on `Y` lists while keeping `is_external() == true` and `answers()` empty.
  - Post-fix LOINC 2.83 totals: `LoincTable/Loinc.csv` and `LoincTableCore/LoincTableCore.csv` both loaded `112,405 / 112,405` distinct terms with `0` errors and all `14` Appendix C.1 exceptions verified; `PartFile/Part.csv` (`74,937` Parts) + `PartFile/LoincPartLink_Primary.csv` (`685,901` links) built `PartIndex` (`74,937` Parts) with `missing required=[]`, `missing optional=[]`, `extra=[]`; `AnswerFile/AnswerList.csv` (`34,249` rows) + `AnswerFile/LoincAnswerListLink.csv` (`30,063` links) built `AnswerIndex` (`5,009` lists) with `missing required=[]`, `missing optional=[]` (and `8` extra `AnswerList.csv` columns ignored per spec/07 rule 2); all `74,937` `LP`, `34,249` `AnswerList` rows (`LL`/`LA`), and `8,466` `LG` (`Group.csv`) identifiers passed `PrefixedCode::has_valid_check_digit()`.
- Recorded the LOINC 2.83 `search_bench` results (112,405 terms) in [BENCHMARKS.md](../../../BENCHMARKS.md).
- Added [spec/02 rule 5](../../02-prefixed-code.md) (`PrefixedCode` ordering), `CodePrefix::from_str`, `PrefixedCode::try_from`, `AnswerIndex::list_str` and `AnswerIndex::lists` ([spec/09 rule 6](../../09-answer-file.md)), incremental multi-line `CsvReader` parsing, and expanded `loinc_rust::prelude`.
- Fixed `<LocalePicker>` BCP 47 `<html lang>` preservation, `<SharePicker>` status overlay layout, `<ThemePicker>` system option divider, static `<Alert>` live-region attributes, and added a CI rustdoc warning check.

## Status (2026-12-20, 0.3.1)

Published [loinc-rust 0.3.1](https://crates.io/crates/loinc-rust/0.3.1) from commit `a1ab460`. GitHub, GitLab and Codefloe accepted `main` and tag `v0.3.1` (Codeberg still returns “Cannot find repository”). Published the website subtree to `loinc-rust/loinc-rust.github.io` (`375ae05`) via `make publish` and refreshed the sibling read-only export.

- Updated trigram extraction in [`loinc-rust/src/store.rs`](../../../loinc-core/src/store.rs) to use `slice::array_windows` (valid on MSRV `1.98`) and verified `cargo check --all-targets` across Rust `1.98`, `1.99`, and `1.100.1`.
- Upgraded website dependencies (`pnpm@12.30.1`, `@lilydesignsystem/svelte-headless` `0.23.0`, pickers, `@sveltejs/kit` `3.5.3`, `svelte` `5.61.1`, `svelte-check` `4.8.1`, `vite` `8.4.4`; TypeScript kept on `6.0.3` pending non-experimental TypeScript 7 support without `@sveltejs/ts-content-mapper`).
- Added localized Schema.org JSON-LD entity and FAQ markup in [`loinc-rust.github.io/src/lib/schema.ts`](../../../loinc-rust.github.io/src/lib/schema.ts), enabled GitHub private vulnerability reporting on `loinc-rust/loinc-rust.github.io`, installed repository git hooks (`make install-hooks`), and harmonized `CLAUDE.md`, `README.md`, `CONTRIBUTING.md`, `skills/*/SKILL.md`, `llms.json`, and `llms.txt`.
- Verified `bin/ci-local --full`, `make test-coverage` (`99.36%` lines, `97.40%` regions, `99.62%` functions), `make test-benchmarks` (synthetic 110,000 terms, all queries matching), and the LOINC 2.83 release audit (`112,405` terms, `14` Appendix C.1 exceptions, `74,937` Parts, `5,009` answer lists, `0` errors).

## Status (2026-12-21, 0.3.2)

Published [loinc-rust 0.3.2](https://crates.io/crates/loinc-rust/0.3.2) (adds `PrefixedCode::from_item`, spec/02 rule 6) and two new crates from commit `722b38c`: [loinc-random 0.3.2](https://crates.io/crates/loinc-random/0.3.2) (fictional LOINC-shaped data, spec/10) and [loinc-cli 0.3.2](https://crates.io/crates/loinc-cli/0.3.2) (the `loinc` binary, spec/11; clap is the one external dependency). GitHub, GitLab and Codefloe accepted `main` and tag `v0.3.2` (Codeberg still returns “Cannot find repository”). Published the website subtree (`522d224`) via `make publish`, with the new crates and a translated "Command line" section.

- The maintainer's `registry.global-min-publish-age` (two calendar days) blocks packaging a crate that depends on a workspace crate published minutes earlier. `loinc-random` and `loinc-cli` were published with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo publish --locked`: `--locked` keeps every third-party dependency (clap `4.6.10`) at the version already resolved under the policy.
- Verified `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -D warnings`, `cargo test --workspace`, `cargo doc -D warnings`, `make ci-minimum-supported-rust-version` (1.98, 1.99), and the site's `check:locales`, `check`, and `build`.

## Status (2026-12-22, 0.4.0)

- Renamed the `loinc-random` crate to `loinc-fake`, its `Random*` types to `Fake*` (`Rng` keeps its name), and the `loinc random` subcommand to `loinc fake`, with no alias (spec/10, spec/11 rule 2). Generated data is unchanged except the crate and command named in `README.txt`.
- Fixed: `loinc` exited 0 when writing its output failed (spec/11 rule 4); `README.txt` could name a percentage the command rejects (spec/10 rule 2); generating many answer lists took quadratic time.
- Split (spec/12): the logic moved from `loinc-rust` to `loinc-core`; `loinc-rust` is now a wrapper that re-exports it, with `fake`, `cli`, and `full` features. The name `loinc` on crates.io belongs to another project.
- Added a Homebrew formula (spec/homebrew) and Debian packaging (spec/apt).
- Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` 0.4.0 from tag `v0.4.0` (commit `348ff1f`). GitHub, GitLab and Codefloe accepted `main` and the tag. Published the website (`c107188`) and the new Homebrew tap `loinc-rust/homebrew-tap`.
- `brew install loinc-rust/tap/loinc` has not been run: Homebrew on the release Mac belongs to another account. The formula now installs prebuilt binaries from the `v0.4.0` GitHub release (`release.yml`, spec/homebrew); all four ran or were checked by checksum and file type. `Cargo.lock` is now committed: it had been ignored.
- `loinc-random` 0.3.2 stays on crates.io.

## Status (0.5.0)

Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` 0.5.0 on 2026-12-23 from the signed tag `v0.5.0` (commit `fd05a75`). GitHub, GitLab and Codefloe accepted `main` and the tag; Codeberg still returns “Cannot find repository”. The GitHub release has archives for macOS, Linux, and, for the first time, Windows. The Homebrew formula and the website are at 0.5.0.

Did T9 to T22, and T24. T23 (GitHub settings) is open, and so are two choices from T17: build provenance attestations, and pinning third-party actions by commit.

For the release notes, what callers and users may notice:

- Breaking: `Scale` is `#[non_exhaustive]`, so a `match` on it needs a wildcard arm. `Scale::ALL` is a slice, not an array, so `for v in Scale::ALL` gives `&Scale`.
- Readers: a bad record is skipped to its end, not to the end of its line. Bytes that are not UTF-8 are a row error (`CsvError::InvalidUtf8`), not the end of reading. A header that repeats a column the reader uses is an error (`TableError::DuplicateColumn`). Header errors say "the header has no X column", without naming the LOINC table.
- `Parts::parse_fully_specified_name` trims each part.
- Search matches every form of the Greek sigma.
- `source()` now returns the inner error for `TableError::Field`, `FieldError`, and `PartsError`.
- New: `LoincStore::from_reader_filtered` loads only the terms a condition accepts, still checking every row. `loinc lookup`, `filter`, and `stats` use it: `stats` on LOINC 2.83 needs 7 MB, not 328 MB.
- `loinc fake table --output` needs `--force` to replace a file. `loinc code` reports kind `-` where it used to guess `term`, and escapes control characters. `loinc lookup` says why a code is not valid.
- `loinc-fake` and `loinc-cli` contain their license texts. Generated data is unchanged.
- Releases include Windows binaries for x64 and arm64. On Windows, `loinc fake release` quotes the commands it suggests for `cmd` and PowerShell.

## Status (0.5.1)

Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` 0.5.1 on 2026-12-24 from the signed tag `v0.5.1` (commit `040861a`). GitHub, GitLab and Codefloe have `main` and the tag. The Homebrew formula and the website are at 0.5.1.

- `loinc` with no arguments prints its help and exits 0 (spec/11 rule 3). It exited 2, and Microsoft's winget check labelled 0.5.0 `Validation-Executable-Error`. Of four related packages, the two that exit 0 passed that check and the two that exit 2 got the label.
- The release's macOS builds waited an hour for a `macos-latest` runner and never got one. `release.yml` and `macos.yml` use `macos-15` now; it also makes jobs wait at times. `gh workflow run release.yml -f tag=vX.Y.Z` builds an existing tag again.
- Updated the website dependencies; TypeScript stays at 6. In Chromium the header menus and seven screenshots matched the site as it was.

## Status (0.6.0)

Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` 0.6.0 on 2026-12-24 from the signed tag `v0.6.0` (commit `ccf1fa6`). GitHub, GitLab and Codefloe have `main` and the tag. The Homebrew formula and the website are at 0.6.0. The winget submission stays at 0.5.1, so that its review does not start again; submit 0.6.0 as an update when it is accepted.

For the release notes, what callers and users may notice:

- `loinc fake` picks a random seed for each run and says which; `--seed` with the same options repeats a run exactly (spec/11 rule 10). It used seed 1 by default, so a script that needs the same data each time must now say `--seed 1`.
- New: `loinc_cli::run_with_notes` also returns that seed note, which `loinc` prints on stderr.
- `loinc-core`, `loinc-fake`, and `loinc-rust` are unchanged. `FakeOptions` in the library still defaults to seed 1.

Since 0.5.1:

- Finished T17. Every workflow names its actions by full commit, and `bin/check-action-pins` keeps it so (spec/tests/optimizations rule 7). `release.yml` attests the archives' build provenance (spec/homebrew rule 5). It first ran for 0.6.0: `gh attestation verify` accepts all six archives, names the tag's commit, and rejects a changed file.
- The macOS tests ran for the first time and passed (2026-12-24), after 10 minutes waiting for a `macos-15` runner.
- An [axe](https://github.com/dequelabs/axe-core) scan of the website in 8 languages, light and dark, at desktop and phone width, found code blocks a keyboard could not scroll and two blocks with one name. Both are fixed, and the scan is clean.
- Mutation testing: 484 viable mutants, 481 caught. The other three were in the quoting of suggested commands and in how JSON writes a space; tests now catch them.
- The CSV reader and Python's `csv` module gave the same records for 410,000 random inputs that this reader accepts.

## Status (after 0.6.0)

- The Homebrew formula has bottles (spec/homebrew rule 6). Without them `brew install` stopped on a Mac whose Command Line Tools are out of date. The 0.6.0 bottles hold the release's own binaries; the version is unchanged.
- Mac jobs that never got a runner run again by themselves (`retry.yml`). Its first use got the macOS tests of 2026-12-24 to pass on their third attempt.
- `release.yml` builds both Mac targets on one runner.

## Status (0.6.1)

Published `loinc-core`, `loinc-fake`, `loinc-cli` and `loinc-rust` 0.6.1 on 2026-12-25 from the [signed tag `v0.6.1`](https://github.com/loinc-rust/loinc-rust/releases/tag/v0.6.1) at `e1069a1`. All three mirrors received the tag. All six binary archives passed checksum and build provenance verification. The four crates.io checksums match the uploads. [GitHub Pages](https://github.com/loinc-rust/loinc-rust.github.io/actions/runs/51800433758) deployed the website from `4b08a3a`.

- Fixed [F27–F36](../../../docs/audits/2026-12-25.md), including the concurrent write and rollback cases, CSV row boundaries, CLI diagnostics and CI checks. All 185 tests and 26 doctests passed with 99.10% line coverage. The LOINC 2.83 release check loaded 112,405 terms without errors.
- Limited queries keep the lowest matching codes while checking the whole table. [Peak memory](../../../BENCHMARKS.md) for the one-result queries fell below 7 MiB.
- Published [four Homebrew bottles](https://github.com/loinc-rust/homebrew-tap/releases/tag/loinc-0.6.1) and updated the formula. The [winget manifest tests](https://github.com/loinc-rust/loinc-rust/actions/runs/51800343768) passed on x64 and arm64. Keep the initial 0.5.1 submission under review and submit the latest version once it is accepted.
- Built Debian packages for amd64 and arm64. Installation and removal passed in arm64 Debian stable and Ubuntu 24.04 containers with a disposable signing key. The public apt repository still needs its own signing key.

## Status (0.6.2)

Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` 0.6.2 on 2026-12-26 from the [signed tag `v0.6.2`](https://github.com/loinc-rust/loinc-rust/releases/tag/v0.6.2) at `34f7dd3` ([PR #24](https://github.com/loinc-rust/loinc-rust/pull/24)). GitHub, GitLab, and Codefloe received `main` and `v0.6.2`. All six release archives passed `SHA256SUMS` and SLSA v1 build provenance attestation verification (`release.yml` run `51991040638`). All four crates show `0.6.2` in the crates.io index. [GitHub Pages](https://github.com/loinc-rust/loinc-rust.github.io/actions/runs/51992561063) deployed the website from `6d8b655`, and `llms.json` serves `0.6.2`.

- Added rootless Podman containerization (`spec/containerization-with-podman/`): multi-stage `Containerfile` producing static musl `loinc` binaries on `FROM scratch` (`600K` `amd64`, `561K` `arm64`), verified with `llvm-readobj`, running as `USER 65532:65532` with JSON-array `ENTRYPOINT ["/usr/bin/loinc"]`, embedded `LICENSE-MIT`, `LICENSE-APACHE`, `Cargo.lock`, and CycloneDX 1.5 SBOM.
- Added deny-by-default `.containerignore`, `spec/containerization-with-podman/exceptions.json`, and `bin/check-container-pins`, `bin/make-container`, `bin/scan-container`, `bin/verify-container`, `bin/publish-container`, `bin/update-container-pins`, and `bin/test-container`, wired into `Makefile`, `bin/ci-changes`, `bin/ci-local`, `bin/test-ci-local` (14 test groups), `loinc-cli/tests/main.rs`, and `.github/workflows/container.yml` (`ubuntu-latest` and `ubuntu-24.04-arm` matrix plus weekly rescans and digest checks).
- Removed `docker` CLI fallback and `docker.io` references from `bin/make-deb`, `bin/make-apt-repo`, and `bin/test-deb`, pinning Fedora 45, Debian 13-slim, and Ubuntu 24.04 by multi-arch OCI index SHA-256 digest and updating Fedora 45 via `bin/update-container-pins --apply`.
- Updated website dev dependencies (`@lilydesignsystem/svelte-headless` `0.24.0`, `vite` `8.4.6`, `pnpm@12.31.0`; TypeScript stays on `6.x` per `.github/dependabot.yml`). Zero Cargo updates and zero open Dependabot alerts, PRs, or issues.
- Published [four Homebrew bottles](https://github.com/loinc-rust/homebrew-tap/releases/tag/loinc-0.6.2) and updated `homebrew-tap/Formula/loinc.rb`. The [winget manifest tests](https://github.com/loinc-rust/loinc-rust/actions/runs/51992561253) passed on x64 and arm64 (rerun of transient `windows-latest` winget install step); generated `target/winget/manifests/l/loinc-rust/loinc/0.6.2`. Kept initial `0.5.1` submission `#515331` untouched while under Microsoft review.
- Cleaned up merged local branches (`audit-2026-12-25`, `homebrew-0.6.1`). No unused worktrees, fuzz targets, or mutant output directories were present.

## Audit work (2026-12-26)

The [audit report](../../../docs/audits/2026-12-26.md) gives evidence and regression tests for F01–F17.

### P0

- [x] **T25 (F01). Require an image scan before publication.** `make scan-container` scans every current-version archive and rejects an empty set. The publisher verifies and scans a private copy before loading images, changing manifests or pushing. The publication fixture in `bin/test-ci-container.sh` covers a signed two-image bundle, policy and scanner failures, and source replacement during scanning.

### P1

- [x] **T26 (F02). Check scanner coverage by identity.** Compare distinct package names and versions with `Cargo.lock` for both scans. Test known exploited vulnerabilities against real Trivy output.
- [x] **T27 (F03). Verify build inputs and SBOM contents.** Match pinned inputs and the offline cache to trusted digests. Reject empty dependency and component records.
- [x] **T28 (F04). Test the intended rejection.** Refresh signed outer metadata after corrupting a layer. Test blocked registries with a valid bundle and assert each diagnostic.
- [x] **T29 (F05). Add independent transfer and release checks.** A second hosted runner verifies and runs the signed bundle with pulls disabled. Scheduled rescans fetch published digests and compare them with the tagged lockfile. See the [hosted transfer checks](https://github.com/loinc-rust/loinc-rust/actions/runs/52037160301).
- [x] **T30 (F06). Check runtime failures.** Assert exact valid and invalid output, Debian stats and producer exit status. Test early pipe closure and timed shutdown of a live process.
- [x] **T31 (F07). Enforce container pins consistently.** Reset checks at each build stage and cover workflow services and script image references.
- [x] **T32 (F08). Prevent false CI cache hits.** Exercise dirty checkouts and missing site or MSRV tools. Never cache a skipped required check as successful.
- [x] **T33 (F09). Fail on missing workspace inputs.** Report unreadable Homebrew, install, winget and container files by path. Keep standalone crate tests working.
- [x] **T34 (F10). Reject empty benchmarks.** Fail on a header-only table and calculate timing from completed lookups.
- [x] **T35 (F11). Test the README examples.** Use `9000000-1` for the CLI seed 42 lookup and verify the seed 7 examples start with `9008383-3` and `LP9008383-0`.

### P2

- [x] **T36 (F12). Bound memory use.** Document the 256 MiB profile, stream large JSON results, and define a size limit for individual CSV records.
- [x] **T37 (F13). Preserve literal Windows paths.** Give shell-specific suggestions and test variable markers in PowerShell and cmd.exe.
- [x] **T38 (F14). Keep builds separate.** Stage fresh bundles or reject stale archives when switching from all architectures to one.
- [x] **T39 (F15). Correct workspace documentation.** Include the wrapper last in publish order, distinguish external and workspace dependencies, and date historical test counts.
- [x] **T40 (F16). Make installer tests reproducible.** Pin or record Homebrew and winget installer versions and verify downloads.
- [x] **T41 (F17). Default manual releases to build-only.** Require matching workflow and build commits before publication.

## Review of Claude-coauthored changes (2026-12-13 to 2026-12-27)

Claude-coauthored changes introduced a 1,108-line CLI module (`7a22d85`), moved macOS coverage off pull requests after runner failures (`bd31179`), and made fake data random by default while the convenience API discarded the seed note (`4ea68f7`). Those decisions made maintenance, pre-merge checks and reproduction harder. The review also found that skipped checks could be cached as successful and examples could drift from actual output. T32, T33, T35 and T37 above cover related findings. The commit history supports these observations about behavior and does not establish intent.

- [x] **T42. Simplify local CI.** Keep the rules for selecting checks and recording successful runs in one place and test them through the pre-push hook.
- [x] **T43. Split the CLI implementation.** Separate argument parsing, dispatch, rendering and file writes while preserving the public API and diagnostics.
- [x] **T44. Make generated data reproducible for library callers.** Document and test how callers of `loinc_cli::run` can reproduce a run when the default seed is random. `run_with_notes` and `run_to` preserve the seed note. An explicit `--seed` makes `run` reproducible (`4ea68f7`).
- [x] **T45. Reassess macOS coverage before merge.** Measure runner availability and restore a reliable pull request check where feasible. Restored the pull request trigger alongside scheduled and manual runs after [December 25](https://github.com/loinc-rust/loinc-rust/actions/runs/51816104272) and [December 26](https://github.com/loinc-rust/loinc-rust/actions/runs/51970249997) each completed in 29 seconds.
- [x] **T46. Protect concurrent fake-data writes and roll back partial releases.** Fixed in `5d143ed`.
- [x] **T47. Bound retries after repeated API failures.** `bin/retry-lost-jobs` stops after three consecutive failures (`3288ea3`).
- [x] **T48. Include the comparison base in changed-mode cache checks.** Fixed in `3288ea3`.

## Verification of the December 26 audit fixes

- The signed two-architecture fixture checks rejection of invalid build inputs, stale archives, incomplete scans, a damaged layer and forbidden registries. Both Debian and Ubuntu installed and removed the ARM64 package and checked the exact term count. The local ARM64 Podman test passed the online build and scan, offline rebuild and scan, and runtime tests. A running process stopped on SIGTERM in four seconds.
- Full-table JSON output for the 112,405 terms in LOINC 2.83 peaked at 328,040,448 bytes on macOS, down from 714,309,632. A large sorted result can still exceed 256 MiB. Use `--limit` or allocate more memory.
- Windows tests and the macOS pull request job passed on [PR #26](https://github.com/loinc-rust/loinc-rust/pull/26). Both hosted architectures passed the signed transfer and runtime checks on the pull request and again on [main](https://github.com/loinc-rust/loinc-rust/actions/runs/52037437765). The four pull request runtimes recorded 68–80 ms from start to SIGTERM exit. The registry rescan needs `LOINC_OCI_REPOSITORY` and the first published image. The [container spec](../../containerization-with-podman/index.md) describes setup.

## Release 0.7.0 (2026-12-27)

- [x] Published [six CLI archives](https://github.com/loinc-rust/loinc-rust/releases/tag/v0.7.0) from signed tag `v0.7.0`. Verified every checksum and build attestation against `b31b928`. This release sets a 1 MiB CSV record limit and requires Rust 1.99.
- [x] Published `loinc-core`, `loinc-fake`, `loinc-cli` and `loinc-rust` and matched their checksums to the crates.io index. Verified the [deployed site](https://loinc-rust.github.io/llms.json) against the release metadata.
- [x] Published [four Homebrew bottles](https://github.com/loinc-rust/homebrew-tap/releases/tag/loinc-0.7.0) and verified their hashes.
- [x] Published `loinc` `0.7.0-1` `amd64` and `arm64` Debian packages to [`loinc-rust/apt`](https://github.com/loinc-rust/apt) (`https://loinc-rust.github.io/apt/`), signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`.
- [x] Added `cargo-dist` (`0.33.1`) configuration (`dist-workspace.toml`, `[profile.dist]`, `bin/make-dist`, `spec/cargo-dist`, `.github/workflows/dist.yml`, and `release.yml` integration), and published non-colliding `loinc-cli-*` shell and PowerShell installers and `dist-manifest.json` to `v0.7.0`.

## Post-release review (2026-12-28)

- [x] **T49. Verify the standalone CLI package.** Check release overflow checks in both manifests and exercise the missing-workspace-input test in a packaged crate. All 21 integration tests passed after unpacking a fresh local package. The published 0.7.0 crate predates this change.
- [x] **T50. Match cargo-dist metadata to the release.** Require checksums for input archives, isolate generation, drop the two unshipped source entries, and include all six checksum files in the next release's attestation. Repackaging 0.7.0 preserved all six binaries byte for byte. On Apple silicon, the rebuilt shell installer accepted the local archive and refused a changed copy with a checksum mismatch. Published assets remain unchanged. See [cargo-dist](../../cargo-dist/index.md).
- [x] **T51. Retry missed installer jobs.** The [apt checks](https://github.com/loinc-rust/loinc-rust/actions/runs/52332269340) passed on both architectures. Five [installer jobs](https://github.com/loinc-rust/loinc-rust/actions/runs/52332291082) passed on the first attempt. The Apple silicon job received no runner on either attempt. The published installer passed locally on Apple silicon using the checksum-verified release archive. Future cargo-dist checks use the existing retry workflow under [rule 8](../../tests/optimizations/index.md).
- [x] **T52. Check translation catalogues before writing pages.** Test missing catalogues, blank translations, placeholders, inline code and link destinations. Checked 82 source strings across 52 locales, plus the rendered language, direction, headline, installer links and sitemaps. Editorial review remains open.
- [x] **T53. Check OCI release platforms.** Match each Linux image configuration to its filename and signed architecture. Keep single-image transfers available and require both architectures for publication. See [rule 7](../../containerization-with-podman/index.md#platform-checks-for-rule-7).

Local verification passed with 17 script test groups, 197 Rust tests, 26 doctests, the website build and checks on Rust 1.99 and 1.100. The 21 standalone CLI tests also passed outside the workspace. The OCI checks used disposable keys and a simulated engine.

## Local OCI rehearsal for 0.7.1 (2026-12-28)

- [x] **T54. Verify both platforms with rootless Podman.** Built and signed amd64 and arm64 images with a disposable key, then rebuilt them offline without the layer cache. The binaries matched byte for byte on each platform. The embedded lockfiles and component inventories matched the build inputs. All four fresh loads passed the restricted runtime checks on the same host, including SIGTERM shutdown within five seconds.
- [x] **T55. Assemble a local multi-platform manifest.** Both platform digests matched signed provenance. Publication now uses verified image IDs and checks the assembled list before pushing. Tests cover mismatched IDs, digests, platforms, registry names and cleanup on failure. Registry writes were simulated. See [rule 7](../../containerization-with-podman/index.md#platform-checks-for-rule-7).

## Website review (2026-12-29)

- [x] **T56. Keep the translated site usable on narrow screens.** Fixed clipped menus in both reading directions, overflowing cards and page jumps when the language menu opens. The [browser test](../../../loinc-rust.github.io/scripts/pickers.test.ts) checks 52 locales at four text sizes and exercises all four menus in English, Arabic, French and Traditional Chinese.
- [x] **T57. Match localized search metadata to the page.** All 49 non-English pages used the English crate description in JSON-LD. Use the translated table entry and [check the metadata](../../../loinc-rust.github.io/scripts/schema.test.ts) on the root page and all 52 locale routes.

## Container registry rehearsal (2026-12-29)

- [x] **T58. Verify the registry round trip.** Published the two 0.7.1 rehearsal images to a temporary rootless zot 2.1.24 registry on loopback. Skopeo 1.24.1 read back the signed platform digests. Both downloaded manifests, configurations and compressed layers matched the originals byte for byte. The scheduled check passed against a tagged lockfile in a disposable Git repository with a different working copy. Removed the temporary registry after verification. See [rules 7 and 8](../../containerization-with-podman/index.md#platform-checks-for-rule-7).

## Installer review (2026-12-29)

- [x] **T59. Verify archives before extraction.** Regenerated cargo-dist installers locally from the six 0.7.0 archives. All six shell target selections preserved the executables byte for byte and rejected modified downloads. Both Windows ZIPs passed the same tests with PowerShell 7.7.1 on macOS using simulated Windows architectures and adapted paths. The macOS executable also passed the check-digit example with each hash tool. Published installers remain unchanged. See [cargo-dist rule 3](../../cargo-dist/index.md#archive-verification-for-rule-3).
- [x] **T60. Verify installer files and installed versions.** Checked both published 0.7.0 installer scripts against exact entries in `sha256.sum`. Added fixtures for duplicate, misleading, malformed and mismatched entries. The winget job now compares the complete version string. Native Windows installation of 0.7.1 still awaits release builds.

## Debian repository review (2026-12-29)

- [x] **T61. Preserve published packages on failed updates.** Reproduced a failed index build that replaced both packages and emptied an index in a copy of the 0.7.0 repository. Added tests for conflicting bytes, failed or incomplete indexes, duplicate entries, incorrect control fields, signing errors, concurrent updates and failure on the final rename. Each case preserves the previous files. Confirmed that the real indexer put a renamed arm64 package in the amd64 index and that the update now stops before signing it. See [apt rule 4](../../apt/index.md).
- [x] **T62. Check Debian packages and upgrades.** Inspected the staged amd64 and arm64 binaries for CPU and static linkage. Signed upgrades from 0.7.0 to 0.7.1 and removal passed on Debian 13 and Ubuntu 24.04 on native arm64 and emulated amd64. Repeated updates retained both versions in each architecture's index. Fresh arm64 installs and amd64 reinstalls read back 50 fictional terms. The test leaves existing local packages intact.

## Homebrew packaging review (2026-12-29)

- [x] **T63. Preserve the formula and bottles on failed updates.** A failed file listing produced four bottles without executables. A separate formula write failure left the bottles in place and blocked a retry. Stage both outputs, package only the verified input copies, check each packed executable and withdraw the new bottles if the formula rename fails. Two simultaneous builds in one checkout produced only the first build's files. See [Homebrew rules 3 and 6](../../homebrew/index.md).
- [x] **T64. Verify the Homebrew download and local archive paths.** Rebuilding from the 0.7.0 GitHub release on macOS reproduced the formula and all four published bottles byte for byte. The four local 0.7.1 bottles matched the previous rehearsal. Their extracted arm64 and x86_64 executables passed the version check and both formula examples on macOS and in offline Linux containers, using emulation for x86_64.

## Windows installer review (2026-12-29)

- [x] **T65. Keep winget submissions to one complete version.** A simulated write failure truncated the previous installer YAML. Stage all three files and restore the previous directory on a failed rename. With four versions present, the workflow selected only the three 0.7.0 files. All three matched the Git blobs in [winget-pkgs#515331](https://github.com/microsoft/winget-pkgs/pull/515331). See [winget rules 3 and 4](../../winget/index.md).
- [x] **T66. Check the installed Windows architecture.** Both winget and cargo-dist check the executable's PE header before running it. The Windows CI test accepted the two published 0.7.0 executables and rejected both swaps when replayed using PowerShell 7.7.1 on macOS. Native installation of 0.7.1 still requires the Windows jobs.

## Release asset review (2026-12-29)

- [x] **T67. Check the complete release before attestation.** The previous checksum check passed with a mismatched Windows ZIP and an extra archive selected for upload. Added `bin/check-release-assets` to compare the file list, checksums, cargo-dist manifest and six executable pairs. An offline replay with cargo-dist 0.33.1 and the six published 0.7.0 archives passed the new check. Tests cover swapped binaries even after recomputing the outer checksums. See [cargo-dist rule 4](../../cargo-dist/index.md#release-verification-for-rule-4).
- [x] **T68. Fix Linux shell portability, installer verification, changed-mode action pins and core dependency checks.** Exported function-scoped test variables inside subshells in `bin/test-ci-local` and `bin/test-ci-container.sh` so `ubuntu-latest` (`dash`) does not drop them; added `# shellcheck shell=sh` to sourced test helpers; switched `bin/check-release-binary` to `rustup which rustc`; changed `bin/make-apt-repo` cleanup to leave the staging directory before removing it; extended `bin/check-release-assets` to reject hidden files and verify both installers' target versions, verification guards and embedded archive SHA-256 digests; ran `bin/check-action-pins` in `bin/ci-local --changed` and included `loinc-rust.github.io/.github/` in `bin/ci-changes` and `bin/check-container-pins`; added `has_no_dependencies` to `loinc-core/tests/main.rs` and checked `[dev-dependencies]`/`[build-dependencies]` across all four crates; hardened `catalogue.ts` against unbalanced backticks/braces and `schema.ts` to look up the matching crate row with `plain()`. Verified MSRV remains N-2 (`1.99`) against current stable Rust `1.101.0`.

## Release 0.7.1 (2026-12-29)

- [x] Published [23 release assets](https://github.com/loinc-rust/loinc-rust/releases/tag/v0.7.1) from signed tag `v0.7.1` at `52f9e21` ([PR #30](https://github.com/loinc-rust/loinc-rust/pull/30); `release.yml` run `52604195355`). Verified all 22 assets, six executable pairs (`bin/check-release-assets 0.7.1`), and SLSA v1 build provenance attestations.
- [x] Published `loinc-core`, `loinc-fake`, `loinc-cli`, and `loinc-rust` `0.7.1` to crates.io in dependency order and deployed the website subtree (`a837a7f`) to `loinc-rust/loinc-rust.github.io`.
- [x] Published [four Homebrew bottles](https://github.com/loinc-rust/homebrew-tap/releases/tag/loinc-0.7.1) and updated `homebrew-tap/Formula/loinc.rb`, published `loinc` `0.7.1-1` (`amd64`, `arm64`) to [`loinc-rust/apt`](https://github.com/loinc-rust/apt) (`62c36b8`), and generated `target/winget/manifests/l/loinc-rust/loinc/0.7.1`. All four installer workflows passed (`dist.yml` `52630809025`, `apt.yml` `52630827519`, `homebrew.yml` `52636839728`, `winget.yml` `52646678562`).
- [x] Updated Fedora 45 container pin (`sha256:6c31b01881a9df4df772618565cce0d229b7093a120b4d16d6ad809d29a13553`) via `bin/update-container-pins --apply` and updated website devDependencies (`@lilydesignsystem/svelte-headless` `0.26.0`, `playwright-core` `1.66.1`).

## Pending

- [ ] **Container signing key and primary OCI registry.** Provision an independently controlled Ed25519 signing key (`CONTAINER_SIGNING_KEY`, stored outside the repository) and a replaceable non-Docker, non-Google OCI registry (such as self-hosted `zot`) to publish signed multi-arch `loinc` OCI images via `bin/publish-container`. Set `LOINC_OCI_REPOSITORY` after the first upload to enable scheduled rescans.
- [ ] **winget.** Microsoft review of [winget-pkgs#515331](https://github.com/microsoft/winget-pkgs/pull/515331) remains pending. Updated the submission to `0.7.1` after [x64 and ARM64 installer tests](https://github.com/loinc-rust/loinc-rust/actions/runs/52646678562) passed. Once the package is live, update the install instructions, metadata and locales per [spec/winget](../../winget/index.md).
- [x] **apt repository.** Signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`, created `loinc-rust/apt` with GitHub Pages (`https://loinc-rust.github.io/apt/`), and published `0.7.0-1` (`spec/apt`).
- [x] **Run `brew install loinc-rust/tap/loinc` on macOS** from the account that owns Homebrew. Done 2026-12-24 on Apple silicon: it installed 0.5.1 and then upgraded to 0.6.0, each the release's own binary, and `loinc` runs. On Linux arm64 (Homebrew 7.0.22 in a container), install, `loinc`, `brew test`, and uninstall worked on 2026-12-23.
- [x] **Codeberg mirror.** Dropped on 2026-12-23 in favor of Codefloe: the Codeberg repository had returned “Cannot find repository” since 2026-12-15. The mirrors are GitHub, GitLab, and Codefloe.
- [x] **T4.** Run the [release audit](plan.md#verification-for-each-implementation-change) with the caller's release version and `Loinc.csv` outside the repository. Record aggregate results and the first actionable diagnostic.
- [x] **Verify accessory-file column names** against the same release. Pass its `AccessoryFiles` directory to the audit. Compare both required and optional columns with spec/07 and spec/09 before changing readers.
- [x] **Re-run the search benchmark on a real release.** Run `cargo run --release --example search_bench -- path/to/Loinc.csv` and record results in [BENCHMARKS.md](../../../BENCHMARKS.md).
- [ ] **Website translations** await review by first-language speakers. See the [drafts by locale](../../../loinc-rust.github.io/locales/README.md).
