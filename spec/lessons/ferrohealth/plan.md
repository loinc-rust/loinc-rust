# Delivery plan

Prioritize an importer that can round-trip published identifiers. Coded Parts are the first proposed expansion once the main table works on a named release. Task IDs refer to the [backlog](tasks.md), with supporting evidence in the [assessment](index.md).

| Order | Work | Decision or exit condition |
| --- | --- | --- |
| 1 | Use T1 to settle the identifier contract. Walk `11491-6` through input validation, table ingestion, map key, display and string lookup. Review the current public type's promise that every value passes the checksum. | The written rule identifies strict and release-aware entry points. A caller can distinguish an algorithmically valid spelling, a listed exception and membership in a particular release. |
| 2 | Implement T2 from that spec. Route exact lookup in the example through the release-aware path. Keep `from_item` computing a digit and ensure exact string lookup uses the supplied digit. | The published spelling survives load, lookup, formatting and reinsertion. The malformed-input and duplicate-row tests pass. Ship this as a focused compatibility change. |
| 3 | Run T4 on a locally supplied release. T3 can ship independently as a small spec, documentation and API change ahead of accessory readers. | Record the tested release and import totals. If further rows fail, categorize the first failing rule and derive a minimal fixture before claiming support for that release. |
| 4 | Deliver T5 followed by T6. Put a small hand-written Part table and link table beside the existing test setup. Exercise the public join before considering a directory loader. | A code-based Part query succeeds when display text alone is ambiguous. A consumer with only `Loinc.csv` can continue using the existing store. |
| 5 | Pick T7 when a caller has a measurable search constraint, or T8 when a caller needs answer bindings. Either can proceed on its own after its prerequisites. | For search, agree the latency and memory budget before choosing an index. For answers, demonstrate a caller retrieving a context-specific list and telling an external list from an enumerated one. |

## Verification for each implementation change

For T4, run `cargo run --release --example check_release -- VERSION /path/to/LoincTable/Loinc.csv` with the version printed on the supplied release. The example counts every streamed row, groups errors by cause, and reports the first diagnostic. It then loads the same file into a store, compares the distinct code count, and checks exact lookup of each published exception found. A failed import or a disagreement fails the check. With an optional third argument `/path/to/AccessoryFiles`, also compare the four accessory headers with spec/07 and spec/09 (reporting missing required, missing optional, and extra columns) and build `PartIndex` and `AnswerIndex`. Only hand-written fixtures run in CI.

Write the numbered spec rule before the implementation and give each new rule a test. Use small hand-written fixtures with the project's LOINC notice. Keep the release run opt-in and record aggregate results separately from CI. FerroTERM's multi-file tests demonstrate how to exercise joins in a tiny fixture. This project can do the same with in-memory readers and the standard library. [Project instructions](../../../CLAUDE.md) · [Existing fixture and notice](../../../loinc-rust/tests/main.rs) · [Upstream release tests](https://github.com/FerroHEALTH/FerroTERM/blob/396eb77ca3317917210a8b916db68ffb1565c765/crates/loinc/tests/it/release.rs)

Run the repository's existing Rust checks for each implementation change and retain its MSRV check in CI. [CI workflow](../../../.github/workflows/ci.yml)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```
