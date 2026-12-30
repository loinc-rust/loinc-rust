---
name: loinc-rust-skill
description: Use the loinc-rust crate to parse and validate LOINC codes, read Loinc.csv, Part and answer-list files, and look up or search LOINC terms in Rust; loinc-fake for fictional test data; and the loinc command line. Use when Rust code or a shell task handles LOINC codes, LOINC release files, or lab test terminology.
---

# Using loinc-rust

`loinc-rust` is a zero-dependency, `unsafe`-free Rust crate for LOINC®.
Add it with `cargo add loinc-rust` (features `fake`, `cli`, `full`); import with `use loinc_rust::prelude::*;`.
API docs: <https://docs.rs/loinc-rust>. Rules: `spec/` in the repository.

## Codes

```rust
use loinc_rust::prelude::*;
let code: LoincCode = "8480-6".parse()?;          // checks the mod-10 digit
assert!("8480-5".parse::<LoincCode>().is_err());  // wrong digit: CodeError
assert_eq!(LoincCode::from_item(2345)?.to_string(), "2345-7");
let part: PrefixedCode = "LP14082-9".parse()?;    // LP, LA, LL, LG shapes
assert!(part.has_valid_check_digit());            // opt-in prefix + item check (spec/02 rule 4)
# Ok::<(), Box<dyn std::error::Error>>(())
```

A few published codes carry a nonstandard check digit (LOINC Users' Guide
Appendix C.1). Use `LoincCode::parse_published` (and the table reader) to
accept exactly those spellings; strict parsing still rejects them
(spec/01 rule 7). `PrefixedCode` parsing keeps the supplied digit on
syntax-valid input; call `has_valid_check_digit()` when you want Appendix
C.2 verification (spec/02 rules 3–4). `Scale` covers all 11 LOINC 2.83
codes (`Qn`, `Ord`, `OrdQn`, `SemiQn`, `Nom`, `Nar`, `Multi`, `Doc`,
`Set`, `-`, `*`; spec/03 rule 3).

## Reading a release

The crate ships no LOINC content. The caller downloads the release from
<https://loinc.org/downloads/> and passes readers in:

```rust,no_run
use loinc_rust::prelude::*;
let file = std::io::BufReader::new(std::fs::File::open("Loinc.csv")?);
let store = LoincStore::from_reader(file)?;      // or LoincTableReader to stream
let term = store.get_str("2345-7");
for term in store.search("glucose serum") { println!("{} {}", term.code, term.long_common_name); }
# Ok::<(), Box<dyn std::error::Error>>(())
```

- `LoincTableReader` streams rows and reports errors by line and column,
  continuing past bad rows.
- `LoincStore` filters by axis (`with_part`) and class (`in_class`);
  `search` scans. Build `store.search_index()` once when searching many times;
  it returns the same results in the same order.
- `PartReader` + `PartLinkReader` → `PartIndex`: terms that use a Part code.
- `AnswerListReader` + `AnswerListLinkReader` → `AnswerIndex`: answer lists
  and their term bindings.

## Fictional data and the command line

No LOINC download for tests or demos? `loinc-fake` (`cargo add --dev
loinc-fake`) generates seeded, deterministic, fictional LOINC-shaped data
that every reader above loads (spec/10):

```rust
use loinc_fake::{generate, loinc_codes, FakeOptions};
let release = generate(&FakeOptions::new().with_terms(500).with_seed(42))?;
let store = release.store();                  // or release.write_release(dir)?
let parts = release.part_index()?;            // and release.answer_index()?
let codes = loinc_codes(7, 3)?;               // just codes, valid check digits
# Ok::<(), Box<dyn std::error::Error>>(())
```

Generated item numbers are in `9000000..=9999999` (never assigned by LOINC)
and every term has the synonym `Synthetic`. Never use it for patient care.

`cargo install loinc-cli`, `brew install loinc-rust/tap/loinc` (macOS, Linux),
`sudo apt install loinc` (Debian, Ubuntu, after adding `https://loinc-rust.github.io/apt`),
`curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh` (macOS, Linux),
`powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"` (Windows),
`winget install loinc` (Windows, not yet available),
`choco install loinc` (Windows, not yet available),
or `scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket && scoop install loinc-rust/loinc` (Windows) installs the `loinc`
binary (spec/11): `loinc code 8480-6`,
`loinc check-digit 8480 --prefix LP`, `loinc search TABLE glucose`,
`loinc filter TABLE --system Bld --format tsv`, `loinc stats TABLE`, and
`loinc fake release DIR --terms 5000`. Each `fake` run picks a random seed
and says which; add `--seed N` when a test or script needs the same data
each time. Exit status 0 ok, 1 failed, 2 usage. `loinc_cli::run(&args)` returns the output as a string.

## Rules of thumb

- Errors and `Scale` are `#[non_exhaustive]` enums; match with a wildcard arm.
- Public APIs never panic.
- Never commit LOINC release files. Keep LOINC's copyright notice with any
  hand-typed LOINC rows (see <https://loinc.org/license>).
