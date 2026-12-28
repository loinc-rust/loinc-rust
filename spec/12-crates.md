# 12: Crates

| Crate | Holds |
|---|---|
| `loinc-core` | the logic of specs 01-09 (in `loinc-rust` up to 0.3.2) |
| `loinc-fake` | fictional data (spec/10) |
| `loinc-cli` | the `loinc` command (spec/11) |
| `loinc-rust` | a wrapper that re-exports the others |

1. `loinc-rust` holds no logic and depends only on workspace crates.
2. `loinc-rust` always re-exports all of `loinc-core` at its root, so `loinc_rust::LoincCode` is `loinc_core::LoincCode`, and code written against 0.3.2 keeps compiling.
3. Features, none on by default: `fake` adds `loinc_rust::fake`; `cli` adds `loinc_rust::cli` and turns on `fake`; `full` turns on all. Only `cli` brings in an external dependency (clap, through `loinc-cli`).
4. All four are published, in the order `loinc-core`, `loinc-fake`, `loinc-cli`, `loinc-rust`. The wrapper is not named `loinc` because that name on crates.io belongs to another project.
5. Every published crate contains `LICENSE-MIT` and `LICENSE-APACHE`, copied from the repository root. (`loinc-fake` and `loinc-cli` 0.4.0 did not.)
6. Release builds enable integer overflow checks in both the workspace and the standalone `loinc-cli` package used by `cargo install`. Cargo ignores member profiles in the workspace and omits the workspace manifest when packaging a member. Keep the setting in both manifests.
7. Before merging, run all test targets and doctests of the four packaged crates with every feature enabled. Use the manifests and tests from the archives and resolve workspace dependencies from the same set of archives. This checks standalone behavior before a version is available on crates.io.
