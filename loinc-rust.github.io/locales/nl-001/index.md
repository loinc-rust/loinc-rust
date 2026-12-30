# LOINC voor Rust

Parseer, valideer en doorzoek LOINC-codes in Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) is de internationale standaard voor het identificeren van laboratoriumtesten, klinische waarnemingen en klinische documenten, zodat patiëntendossiers resultaten met dezelfde betekenis kunnen uitwisselen. `loinc-rust` parseert en valideert LOINC-codes, modelleert de zes assen van elke term, leest de officiële `Loinc.csv`-tabel en doorzoekt die in het geheugen, zonder externe afhankelijkheden.

Vertalingen: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Deze vertaling is een concept dat nog niet is nagekeken door een moedertaalspreker. Wijkt ze af van de [Engelse versie](../en-001/), dan is de Engelse versie leidend.

## Neem je eigen LOINC-tabel mee

Deze crate bevat **alleen code**. LOINC-inhoud is gratis te gebruiken, maar wordt door het Regenstrief Institute verspreid onder de [LOINC-licentie](https://loinc.org/license/): download de inhoud via [loinc.org](https://loinc.org/downloads/).

## Zes assen, één vraag

Elke LOINC-term benoemt één vraag; het resultaat is het antwoord. Een term wordt bepaald door zes delen, samengevoegd tot de volledig gespecificeerde naam: `Glucose:MCnc:Pt:Ser/Plas:Qn` is `2345-7`, de massaconcentratie van glucose in serum of plasma.

| As | Betekenis | Voorbeelden |
| --- | --- | --- |
| Component | Wat wordt gemeten of waargenomen | Glucose, hartslag |
| Eigenschap | Het soort grootheid | `MCnc` (massaconcentratie), `NRat` (snelheid) |
| Tijd | Het tijdsinterval van de waarneming | `Pt` (tijdstip), `24H` (24 uur) |
| Systeem | Het monster of het waargenomen object | `Ser/Plas` (serum of plasma), `Bld` (bloed), `Urine` (urine) |
| Schaal | Het type resultaat | `Qn` (kwantitatief), `Ord` (ordinaal), `Nom` (nominaal), `Nar` (narratief) |
| Methode | Hoe het is uitgevoerd, wanneer dat ertoe doet (optioneel) | Teststrip, geautomatiseerde telling |

## Crates

| Crate | Doel |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® voor Rust in één afhankelijkheid: alles uit loinc-core, met loinc-fake en loinc-cli achter features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® voor Rust: LOINC-codes met mod-10-controlecijfers, het termmodel met zes assen, een Loinc.csv-lezer en een termenopslag in het geheugen met zoekfunctie. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | De opdrachtregel loinc: valideer codes, bereken controlecijfers, doorzoek en filter Loinc.csv, en genereer fictieve releases. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Fictieve, deterministische LOINC®-achtige gegevens op basis van een seed: codes, Loinc.csv-tabellen en bijbehorende bestanden voor tests, demo’s en benchmarks. |

## Snel aan de slag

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

- [API-documentatie](https://docs.rs/loinc-rust): Elk type en elke functie op docs.rs, met voorbeelden.
- [Specificatie](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): De projectspecifieke regels die de code implementeert: codes, controlecijfers, assen en het tabelformaat.
- [LOINC bij Regenstrief](https://loinc.org/): De officiële LOINC-site: zoeken, documentatie en downloads.

## Opdrachtregel

Installeer de opdracht `loinc` om codes te valideren en een LOINC-tabel vanuit de shell te doorzoeken, of genereer een fictieve release om alles uit te proberen zonder LOINC te downloaden.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Code onder de licentie [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Gebouwd met [SvelteKit](https://svelte.dev) en het [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® is een in de Verenigde Staten geregistreerd handelsmerk van Regenstrief Institute, Inc. Dit project is een onafhankelijk werk: het is niet verbonden aan, goedgekeurd door of gecertificeerd door het Regenstrief Institute en bevat geen LOINC-inhoud. Het auteursrecht op de LOINC-inhoud © berust bij Regenstrief Institute, Inc. en het LOINC Committee; de inhoud is kosteloos beschikbaar onder de [LOINC-licentie](https://loinc.org/license/).
