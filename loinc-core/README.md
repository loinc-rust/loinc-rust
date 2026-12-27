# loinc-core

Most programs can depend on [`loinc-rust`](https://crates.io/crates/loinc-rust), which re-exports this crate. Up to 0.3.2 this code was published under that name.

LOINC® for Rust: identifiers and names for laboratory tests, clinical
observations, and documents.

- **`LoincCode`**: term codes such as `8480-6` (systolic blood pressure),
  parsed and validated with the LOINC mod-10 check digit, built from an
  item number with `LoincCode::from_item`, or parsed with
  `LoincCode::parse_published` to accept the 14 historical exceptions in
  LOINC Users' Guide Appendix C.1.
- **`PrefixedCode`**: part (`LP`), answer (`LA`), answer list (`LL`), and
  group (`LG`) codes. Parsing preserves the supplied digit. Call
  `has_valid_check_digit()` to verify it with the prefix included, or
  build a code with its digit with `PrefixedCode::from_item`.
- **`Parts` / `Axis` / `Scale`**: the six axes (component, property, time,
  system, scale, method) and fully specified names such as
  `Glucose:MCnc:Pt:Ser/Plas:Qn`.
- **`LoincTerm`**: one LOINC table row, with `Status` and `ClassType`.
- **`LoincTableReader`**: streams terms from `Loinc.csv`, finding columns
  by header name, with line-numbered errors. A CSV record larger than 1 MiB, including line endings, stops iteration.
- **`LoincStore` / `SearchIndex`**: in-memory, code-ordered lookup, axis
  and class filters, and case-insensitive multi-word search over names and
  synonyms, plus an opt-in trigram `SearchIndex`.
- **`PartReader` / `PartLinkReader` / `PartIndex`**: stream `Part.csv` and
  `LoincPartLink_Primary.csv` and find terms by Part (`LP`) code.
- **`AnswerListReader` / `AnswerListLinkReader` / `AnswerIndex`**: stream
  `AnswerList.csv` and `LoincAnswerListLink.csv` and look up enumerated or
  external answer lists and panel-context bindings.

No dependencies outside the Rust standard library. No `unsafe`.

## Example

```rust,no_run
use loinc_core::prelude::*;

let code: LoincCode = "2345-7".parse()?; // Glucose [Mass/volume] in Serum or Plasma
assert_eq!(code.item(), 2345);
assert!("2345-6".parse::<LoincCode>().is_err()); // wrong check digit

let file = std::io::BufReader::new(std::fs::File::open("Loinc.csv")?);
let store = LoincStore::from_reader(file)?;
for term in store.search("glucose serum") {
    println!("{} {}", term.code, term.long_common_name);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

Try it on a real table: `cargo run --example lookup -- Loinc.csv 8480-6`.

## Getting LOINC data

This crate ships no LOINC content. Download the LOINC table (free, with an
account) from <https://loinc.org/downloads/>; `Loinc.csv` is in its
`LoincTable/` directory.

For tests and demos without a download, the companion
[`loinc-fake`](https://crates.io/crates/loinc-fake) crate generates
fictional, LOINC-shaped tables, and
[`loinc-cli`](https://crates.io/crates/loinc-cli) provides the `loinc`
command line.

## License

Code: MIT OR Apache-2.0, at your option.

LOINC® is a registered United States trademark of Regenstrief Institute,
Inc. This project is an independent work: it is not affiliated with,
endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
content. LOINC content is copyright © Regenstrief Institute, Inc. and the
LOINC Committee, available at no cost under the license at
<https://loinc.org/license>.
