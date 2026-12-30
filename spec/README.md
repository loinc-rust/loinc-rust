# spec

Project-local rules for the `loinc-rust`, `loinc-core`, `loinc-fake`, and `loinc-cli` crates. Code and doc comments cite them as
`spec/NN rule M`. When behavior changes, change the spec first. Numbered rules
describe what the code does now; a "Planned" section holds rules that are not
implemented yet, each with its task.

Sources: the LOINC Users' Guide and the LOINC table file format, both from
<https://loinc.org>.

1. [`01-loinc-code.md`](01-loinc-code.md): term codes and the mod-10 check digit
2. [`02-prefixed-code.md`](02-prefixed-code.md): LP / LA / LL / LG codes
3. [`03-parts.md`](03-parts.md): the six axes and fully specified names
4. [`04-term.md`](04-term.md): term fields, status, and class type
5. [`05-loinc-table.md`](05-loinc-table.md): reading `Loinc.csv`
6. [`06-store.md`](06-store.md): the in-memory store
7. [`07-part-file.md`](07-part-file.md): reading `Part.csv` and `LoincPartLink_Primary.csv`
8. [`08-part-index.md`](08-part-index.md): finding terms by Part code
9. [`09-answer-file.md`](09-answer-file.md): answer lists and their term bindings
10. [`10-fake.md`](10-fake.md): fictional LOINC-shaped data (`loinc-fake`)
11. [`11-cli.md`](11-cli.md): the `loinc` command line (`loinc-cli`)
12. [`12-crates.md`](12-crates.md): the crates and the `loinc-rust` wrapper's features

Process and tooling specs:

- [`tests/optimizations/index.md`](tests/optimizations/index.md): testing and local CI optimizations
- [`locales-for-global-sharing-with-svelte/index.md`](locales-for-global-sharing-with-svelte/index.md): site localization rules
- [`apt/index.md`](apt/index.md): installing `loinc` with apt
- [`cargo-dist/index.md`](cargo-dist/index.md): prebuilt shell and PowerShell installers with cargo-dist
- [`chocolatey/index.md`](chocolatey/index.md): installing `loinc` with Chocolatey
- [`homebrew/index.md`](homebrew/index.md): installing `loinc` with Homebrew
- [`scoop/index.md`](scoop/index.md): installing `loinc` with Scoop
- [`winget/index.md`](winget/index.md): installing `loinc` with winget
- [`monorepo-github-pages/index.md`](monorepo-github-pages/index.md): publishing `loinc-rust.github.io/`
- [`containerization-with-podman/index.md`](containerization-with-podman/index.md): building, verifying, and running the OCI container image with rootless Podman
