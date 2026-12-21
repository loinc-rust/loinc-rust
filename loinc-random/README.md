# loinc-random

Seeded, deterministic, **fictional** LOINC®-shaped data for tests, demos,
benchmarks, and tutorials: term codes, `LP`/`LA`/`LL`/`LG` codes, whole
`Loinc.csv` tables, and the Part and answer-list accessory files, all
readable by [`loinc-rust`](https://crates.io/crates/loinc-rust).

No LOINC download needed. No dependencies outside the workspace. No
`unsafe`.

```rust
use loinc_random::{generate, RandomOptions};

let release = generate(&RandomOptions::new().with_terms(500).with_seed(42))?;

// Use it in memory...
let store = release.store();
for term in store.search("glucose serum").into_iter().take(3) {
    println!("{}  {}", term.code, term.long_common_name);
}

// ...or write a directory laid out like a LOINC download.
let dir = std::env::temp_dir().join("fake-loinc");
release.write_release(&dir)?;
# std::fs::remove_dir_all(&dir)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Just codes:

```rust
use loinc_random::{loinc_codes, prefixed_codes};
use loinc_rust::CodePrefix;

let terms = loinc_codes(7, 3)?;                       // e.g. 9000017-3, ...
let parts = prefixed_codes(7, CodePrefix::Part, 3)?;  // e.g. LP9000017-..., ...
assert!(terms.iter().all(|c| c.has_valid_check_digit()));
assert!(parts.iter().all(|c| c.has_valid_check_digit()));
# Ok::<(), loinc_random::RandomError>(())
```

## What you get

| File | Contents |
|---|---|
| `LoincTable/Loinc.csv` | terms with all 11 required and 6 optional columns |
| `AccessoryFiles/PartFile/Part.csv` | one `LP` Part per distinct axis value |
| `AccessoryFiles/PartFile/LoincPartLink_Primary.csv` | each term's primary Part links |
| `AccessoryFiles/AnswerFile/AnswerList.csv` | enumerated answer lists (`LL`) and answers (`LA`) |
| `AccessoryFiles/AnswerFile/LoincAnswerListLink.csv` | ordinal terms bound to fitting lists |
| `README.txt` | says the data is synthetic and how to regenerate it |

Terms read like LOINC (`Glucose [Mass/volume] in Serum or Plasma`,
`Glucose:MCnc:Pt:Ser/Plas:Qn`, `Glucose SerPl-mCnc`) because their parts
come from a vocabulary of generic laboratory and clinical words that fit
together. They mean nothing clinically.

## Guarantees ([spec/10](../spec/10-random.md))

- **Deterministic**: the same options and seed give the same output
  everywhere, in every release.
- **Recognisably fictional**: every item number is in `9000000..=9999999`
  (never assigned by LOINC), and every term has the synonym `Synthetic`.
- **Valid**: correct check digits, distinct ascending codes, and files that
  load through every `loinc-rust` reader with no errors.
- **Never panics**: asking for too much is a `RandomError`.

Never use generated data for patient care or as a stand-in for the real
LOINC table. `Rng` is not cryptographically secure.

Examples: `cargo run -p loinc-random --example random_codes`,
`--example synthetic_store`, `--example write_release -- ./fake 5000 42`.
From the shell, use `loinc random` in
[`loinc-cli`](https://crates.io/crates/loinc-cli).

## License

MIT OR Apache-2.0, at your option.

LOINC® is a registered United States trademark of Regenstrief Institute,
Inc. This project is an independent work: it is not affiliated with,
endorsed by, or certified by Regenstrief Institute, and it ships no LOINC
content.
