# LOINC for Rust

Parse, validate, and search LOINC codes in Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) is the international standard for identifying laboratory tests, clinical observations, and clinical documents, so that health records can exchange results with the same meaning. `loinc-rust` parses and validates LOINC codes, models each term's six axes, reads the official `Loinc.csv` table, and searches it in memory, with zero external dependencies.

Translations: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

## Bring your own LOINC table

This crate contains **code only**. LOINC content is free to use but is distributed by Regenstrief Institute under the [LOINC License](https://loinc.org/license/): download it from [loinc.org](https://loinc.org/downloads/).

## Six axes, one question

Each LOINC term names one question; the result is its answer. A term is defined by six parts, joined into its fully specified name: `Glucose:MCnc:Pt:Ser/Plas:Qn` is `2345-7`, glucose mass concentration in serum or plasma.

| Axis | Meaning | Examples |
| --- | --- | --- |
| Component | What is measured or observed | Glucose, heart rate |
| Property | The kind of quantity | `MCnc` (mass concentration), `NRat` (rate) |
| Time | The interval of the observation | `Pt` (point in time), `24H` (24 hours) |
| System | The specimen or thing observed | `Ser/Plas` (serum or plasma), `Bld` (blood), `Urine` (urine) |
| Scale | The type of result | `Qn` (quantitative), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrative) |
| Method | How it was done, when that matters (optional) | Test strip, automated count |

## Crates

| Crate | Purpose |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® for Rust in one dependency: everything in loinc-core, with loinc-fake and loinc-cli behind features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® for Rust: LOINC codes with mod-10 check digits, the six-axis term model, a Loinc.csv reader, and an in-memory term store with search. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | The loinc command line: validate codes, compute check digits, search and filter Loinc.csv, and generate fictional releases. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Seeded, deterministic, fictional LOINC®-shaped data: codes, Loinc.csv tables, and accessory files for tests, demos, and benchmarks. |

## Quick start

```sh
cargo add loinc-rust
```

```rust
use loinc_rust::prelude::*;

// Parse and validate a LOINC code, mod-10 check digit and all.
let code: LoincCode = "8480-6".parse()?; // Systolic blood pressure
assert_eq!(code.item(), 8480);
assert!("8480-5".parse::<LoincCode>().is_err());

// Compute the check digit for an item number.
assert_eq!(LoincCode::from_item(2345)?.to_string(), "2345-7");

// Load the LOINC table and search it.
let file = std::io::BufReader::new(std::fs::File::open("Loinc.csv")?);
let store = LoincStore::from_reader(file)?;
for term in store.search("glucose serum") {
    println!("{} {}", term.code, term.fully_specified_name());
}
// 2345-7 Glucose:MCnc:Pt:Ser/Plas:Qn
```

- [API documentation](https://docs.rs/loinc-rust): Every type and function on docs.rs, with examples.
- [Specification](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): The project-local rules the code implements: codes, check digits, axes, and the table format.
- [LOINC at Regenstrief](https://loinc.org/): The official LOINC site: search, documentation, and downloads.

## Command line

Install the `loinc` command to validate codes and search a LOINC table from the shell, or generate a fictional release to try everything without a LOINC download.

```sh
cargo install loinc-cli

# or with Homebrew (macOS, Linux)
brew install loinc-rust/tap/loinc

# or with apt (Debian, Ubuntu)
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSL https://loinc-rust.github.io/apt/loinc-archive-keyring.gpg -o /etc/apt/keyrings/loinc.gpg
echo "deb [signed-by=/etc/apt/keyrings/loinc.gpg] https://loinc-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/loinc.list
sudo apt update && sudo apt install loinc

# or with the prebuilt shell installer (macOS, Linux)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh

# or with the prebuilt PowerShell installer (Windows)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"

# or with winget (Windows): not yet available
winget install loinc

# or with Chocolatey (Windows): not yet available
choco install loinc

# or with Scoop (Windows)
scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket
scoop install loinc-rust/loinc
```

```sh
# No data needed
loinc code 8480-6 LP14082-9
loinc check-digit 8480 --prefix LP

# Generate a fictional release, then query it
loinc fake release ./fake --terms 2000 --seed 7
loinc stats ./fake
loinc search ./fake glucose serum
loinc filter ./fake --system Urine --format tsv
```

---

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Code licensed [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Built with [SvelteKit](https://svelte.dev) and the [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® is a registered United States trademark of Regenstrief Institute, Inc. This project is an independent work: it is not affiliated with, endorsed by, or certified by Regenstrief Institute, and it ships no LOINC content. LOINC content is copyright © Regenstrief Institute, Inc. and the LOINC Committee, available at no cost under the [LOINC License](https://loinc.org/license/).
