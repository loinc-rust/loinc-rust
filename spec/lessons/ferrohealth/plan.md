# Delivery plan

Prioritize an importer that can round-trip published identifiers. Coded Parts are the first proposed expansion once the main table works on a named release. Task IDs refer to the [backlog](tasks.md), with supporting evidence in the [assessment](index.md).

| Order | Work | Decision or exit condition |
| --- | --- | --- |
| 1 | Use T1 to settle the identifier contract. Walk `11491-6` through input validation, table ingestion, map key, display and string lookup. Review the current public type's promise that every value passes the checksum. | The written rule identifies strict and release-aware entry points. A caller can distinguish an algorithmically valid spelling, a listed exception and membership in a particular release. |
| 2 | Implement T2 from that spec. Route exact lookup in the example through the release-aware path. Keep `from_item` computing a digit and ensure exact string lookup uses the supplied digit. | The published spelling survives load, lookup, formatting and reinsertion. The malformed-input and duplicate-row tests pass. Ship this as a focused compatibility change. |
| 3 | Run T4 on a locally supplied release. T3 can ship independently as a small spec, documentation and API change ahead of accessory readers. | Record the tested release and import totals. If further rows fail, categorize the first failing rule and derive a minimal fixture before claiming support for that release. |
| 4 | Deliver T5 followed by T6. Put a small hand-written Part table and link table beside the existing test setup. Exercise the public join before considering a directory loader. | A code-based Part query succeeds when display text alone is ambiguous. A consumer with only `Loinc.csv` can continue using the existing store. |
| 5 | Pick T7 when a caller has a measurable search constraint, or T8 when a caller needs answer bindings. Either can proceed on its own after its prerequisites. | For search, agree the latency and memory budget before choosing an index. For answers, demonstrate a caller retrieving a context-specific list and telling an external list from an enumerated one. |

## Audit work, 2026-12-22

The [audit](../../../docs/audits/2026-12-22.md) added tasks T9 to T24. Orders 1 to 5 and T22 were done on 2026-12-23, apart from the release in order 2; see the [status](tasks.md#status-2026-12-23-unreleased).

| Order | Work | Decision or exit condition |
| --- | --- | --- |
| 1 | T9, T10, and T11 together. All three change the CSV and header layer, so settle first whether `table.rs` moves onto `rows.rs`. | One bad row gives one error with a line number, and reading continues at the next real row. Load time on a full-size table is not noticeably worse. |
| 2 | T12 and T13, then a release with orders 1 and 2. | All four published crates contain both license texts. No `loinc` command replaces a user's file unless told to. |
| 3 | T14. It can go first if the hook is in daily use, because it depends on nothing. | The hook's self-tests fail on the old hook and pass on the new one. |
| 4 | T15, then T16, then T17. The coverage floor needs T15, or CI fails at once. | `make test-coverage` reports at least 99% of lines, and CI keeps it there. |
| 5 | T18, T19, and T20, each on its own. | Each planned rule has moved into its numbered list with a test. |
| 6 | T21 before the next breaking release; T22 when someone is free to measure. | T21 is a recorded decision. T22 has figures before and after, or is closed. |

T10 and T11 add variants to `#[non_exhaustive]` errors, so they do not break callers. They do reject or report input that was accepted or ended differently before, as T13 and T19 do, so list all four in the release notes. T23 is for the repository owner and can happen at any time.

## Verification for each implementation change

For T4, run `cargo run --release --example check_release -- VERSION /path/to/LoincTable/Loinc.csv` with the version printed on the supplied release. The example counts every streamed row, groups errors by cause, and reports the first diagnostic. It then loads the same file into a store, compares the distinct code count, and checks exact lookup of each published exception found. A failed import or a disagreement fails the check. With an optional third argument `/path/to/AccessoryFiles`, also compare the four accessory headers with spec/07 and spec/09 (reporting missing required, missing optional, and extra columns) and build `PartIndex` and `AnswerIndex`. Only hand-written fixtures run in CI.

Write the numbered spec rule before the implementation and give each new rule a test. Use small hand-written fixtures with the project's LOINC notice. Keep the release run opt-in and record aggregate results separately from CI. FerroTERM's multi-file tests demonstrate how to exercise joins in a tiny fixture. This project can do the same with in-memory readers and the standard library. [Project instructions](../../../CLAUDE.md) · [Existing fixture and notice](../../../loinc-core/tests/main.rs) · [Upstream release tests](https://github.com/FerroHEALTH/FerroTERM/blob/396eb77ca3317917210a8b916db68ffb1565c765/crates/loinc/tests/it/release.rs)

Run the repository's existing Rust checks for each implementation change and retain its MSRV check in CI. [CI workflow](../../../.github/workflows/ci.yml)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```
