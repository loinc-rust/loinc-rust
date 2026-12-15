# Proposed tasks

The priorities follow the [assessment](index.md). Each checkbox describes a separately verifiable outcome.

## First priority — identifiers and import fidelity

- [x] **T1. Specify published term identifiers.** Amend spec/01 rules 4–6 and the table/store specs to distinguish strict checksum validation from accepting a documented release identifier. Limit exceptions to exact spellings in Appendix C.1. Document the invariant of `LoincCode`, what `from_item` computes, and how a caller checks the digit on a value returned by the table. Two spellings sharing an item number must remain distinct keys with deterministic ordering. [Term code rules](../../01-loinc-code.md) · [Appendix C.1](https://loinc.org/kb/users-guide/calculating-mod-10-check-digits/terms-with-invalid-check-digits)
- [x] **T2. Carry an exception through the public API.** Cover the table reader, store, string lookup, formatting and lookup example. A hand-written `11491-6` row must load and be retrievable by that exact string. Searching or looking up the computed spelling must never alias the published row. Keep strict parsing of `8480-5` a typed mismatch, unknown mismatches during import a line-and-column error, and duplicate published codes an error at the second row. Exercise the documented exception set and include a normal code with the same item number in a synthetic identity test. [Table reader](../../../loinc-rust/src/table.rs) · [Lookup example](../../../loinc-rust/examples/lookup.rs) · [Existing integration tests](../../../loinc-rust/tests/main.rs)
- [x] **T3. Correct the prefix documentation and add opt-in verification.** Update spec/02 rule 3 and the matching API docs. Specify a verifier that includes the prefix in the calculation, with a known published identifier and an altered check digit for each of `LP`, `LA`, `LL` and `LG`. Verify the expected digits from independently sourced examples. Keep the shape parser's current round trip for a syntactically valid mismatch. [Prefix implementation](../../../loinc-rust/src/prefixed.rs) · [Appendix C.2](https://loinc.org/kb/users-guide/calculating-mod-10-check-digits/calculating-the-check-digit-for-loinc-parts-answers-and-other-identifiers-with-characters)
- [ ] **T4. Check a caller-supplied release.** Run the streaming reader to exhaustion on an explicitly identified version and report row, success and error counts by cause. Then load the same file through the store and check distinct-code counts and exact lookup of any documented exceptions present. Record the version, counts and first actionable diagnostic. Keep release rows outside the repository. This distinguishes other field or enum problems from the checksum failure. [Reader rules](../../05-loinc-table.md) · [Store rules](../../06-store.md)

## Next feature — coded Parts

- [x] **T5. Read Part records and primary links.** Draft the accessory-file spec from the publisher's field definitions. Start with separate `BufRead` inputs and reuse the local CSV decoder. Require an `LP` in the Part column, preserve Part type and property, and distinguish the term and Part ends of a link. Test reordered headers, double-quoted fields, a wrong prefix and a bad row followed by a good row. Errors should identify the input, starting line and column where applicable. [LOINC Part File](https://loinc.org/kb/accessory-files/part-file) · [CSV decoder](../../../loinc-rust/src/csv.rs)
- [x] **T6. Query terms by Part ID.** Build an optional collection from one release's terms, Parts and links. Specify handling for repeated edges and missing endpoints. Verify two terms linked to the same Part, two different Parts with identical text, and a term with multiple primary links. Return unique terms in numeric code order. Loading a lone term table and filtering by axis text should still pass their existing tests. [Store rules](../../06-store.md)

## Conditional work

- [x] **T7. Measure search when a workload warrants it.** Compare load time, peak resident memory and repeated query latency for code lookup, substring search and exact Part or class filters. Record release, row count, machine, build profile, query mix and result counts. Compare any candidate optimization to the current scan on mid-word matches, mixed case, synonyms, multiword queries, empty input and replacement via `insert`. Ship an index only if it meets the consumer's stated budget and returns identical ordered results. [Store implementation](../../../loinc-rust/src/store.rs)
- [x] **T8. Add answer lists when a caller needs questionnaire bindings.** Specify and test ordered enumerated answers, an externally defined list, and one term with a panel-specific binding. Preserve list ID, answer ID, sequence, link type and context. Test the distinction between a missing input, a valid external list and a dangling link. Reuse T5's reader conventions. [LOINC Answer File](https://loinc.org/kb/accessory-files/answer-file)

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
- Added the [release audit example](../../../loinc-rust/examples/check_release.rs) for T4 and the accessory headers. Hand-written fixtures passed. No full release was available.
- Verified the website build, language tags, text direction and sitemaps for all 52 locales.

## Pending

- [ ] **Codeberg mirror.** The configured repository returned “Cannot find repository” on 2026-12-15. Confirm the repository path and access, then sync `main` and `v0.2.2`.
- [ ] **T4.** Run the [release audit](plan.md#verification-for-each-implementation-change) with the caller's release version and `Loinc.csv` outside the repository. Record aggregate results and the first actionable diagnostic.
- [ ] **Verify accessory-file column names** against the same release. Pass its `AccessoryFiles` directory to the audit. Compare both required and optional columns with spec/07 and spec/09 before changing readers.
- [ ] **Re-run the search benchmark on a real release.** Run `cargo run --release --example search_bench -- path/to/Loinc.csv` and record results in [BENCHMARKS.md](../../../BENCHMARKS.md).
- [ ] **Website translations** await review by first-language speakers. See the [drafts by locale](../../../loinc-rust.github.io/locales/README.md).
