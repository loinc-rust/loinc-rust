# LOINC til Rust

Fortolk, validér og søg i LOINC-koder i Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) er den internationale standard til at identificere laboratorieundersøgelser, kliniske observationer og kliniske dokumenter, så sundhedsjournaler kan udveksle resultater med samme betydning. `loinc-rust` fortolker og validerer LOINC-koder, modellerer hver terms seks akser, læser den officielle `Loinc.csv`-tabel og søger i den i hukommelsen, helt uden eksterne afhængigheder.

Oversættelser: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Denne oversættelse er et udkast, som endnu ikke er gennemgået af en person med sproget som modersmål. Hvis den afviger fra den [engelske version](../en-001/), er det den engelske version, der gælder.

## Medbring din egen LOINC-tabel

Dette crate indeholder **kun kode**. LOINC-indhold er gratis at bruge, men distribueres af Regenstrief Institute under [LOINC-licensen](https://loinc.org/license/): download det fra [loinc.org](https://loinc.org/downloads/).

## Seks akser, ét spørgsmål

Hver LOINC-term angiver ét spørgsmål; resultatet er svaret. En term defineres af seks dele, der sættes sammen til dens fuldt specificerede navn: `Glucose:MCnc:Pt:Ser/Plas:Qn` er `2345-7`, massekoncentrationen af glukose i serum eller plasma.

| Akse | Betydning | Eksempler |
| --- | --- | --- |
| Komponent | Det, der måles eller observeres | Glukose, hjertefrekvens |
| Egenskab | Typen af størrelse | `MCnc` (massekoncentration), `NRat` (rate) |
| Tid | Observationens tidsinterval | `Pt` (tidspunkt), `24H` (24 timer) |
| System | Prøven eller det, der observeres | `Ser/Plas` (serum eller plasma), `Bld` (blod), `Urine` (urin) |
| Skala | Typen af resultat | `Qn` (kvantitativ), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrativ) |
| Metode | Hvordan det blev gjort, når det har betydning (valgfrit) | Teststrimmel, automatisk optælling |

## Crates

| Crate | Formål |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® til Rust i én afhængighed: alt i loinc-core, med loinc-fake og loinc-cli bag features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® til Rust: LOINC-koder med mod-10-kontrolcifre, termmodellen med seks akser, en Loinc.csv-læser og et termlager i hukommelsen med søgning. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Kommandolinjen loinc: valider koder, beregn kontrolcifre, søg i og filtrer Loinc.csv, og generer fiktive udgivelser. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Seedede, deterministiske, fiktive LOINC®-formede data: koder, Loinc.csv-tabeller og tilhørende filer til test, demoer og benchmarks. |

## Kom hurtigt i gang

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

- [API-dokumentation](https://docs.rs/loinc-rust): Alle typer og funktioner på docs.rs, med eksempler.
- [Specifikation](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): De projektspecifikke regler, som koden implementerer: koder, kontrolcifre, akser og tabelformatet.
- [LOINC hos Regenstrief](https://loinc.org/): Det officielle LOINC-websted: søgning, dokumentation og downloads.

## Kommandolinje

Installer kommandoen `loinc` for at validere koder og søge i en LOINC-tabel fra skallen, eller generer en fiktiv udgivelse for at prøve det hele uden at downloade LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Koden er licenseret under [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Bygget med [SvelteKit](https://svelte.dev) og [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® er et registreret varemærke i USA tilhørende Regenstrief Institute, Inc. Dette projekt er et uafhængigt værk: det er ikke tilknyttet, godkendt eller certificeret af Regenstrief Institute og indeholder intet LOINC-indhold. Ophavsretten til LOINC-indholdet © tilhører Regenstrief Institute, Inc. og LOINC Committee og er tilgængeligt uden beregning under [LOINC-licensen](https://loinc.org/license/).
