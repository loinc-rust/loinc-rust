# LOINC för Rust

Tolka, validera och sök LOINC-koder i Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) är den internationella standarden för att identifiera laboratorieprover, kliniska observationer och kliniska dokument, så att hälsojournaler kan utbyta resultat med samma betydelse. `loinc-rust` tolkar och validerar LOINC-koder, modellerar varje terms sex axlar, läser den officiella tabellen `Loinc.csv` och söker i den i minnet, helt utan externa beroenden.

Översättningar: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Den här översättningen är ett utkast som ännu inte har granskats av en person med språket som modersmål. Om den skiljer sig från den [engelska versionen](../en-001/) är den engelska versionen den korrekta.

## Ta med din egen LOINC-tabell

Detta crate innehåller **enbart kod**. LOINC-innehållet är gratis att använda men distribueras av Regenstrief Institute enligt [LOINC-licensen](https://loinc.org/license/): ladda ner det från [loinc.org](https://loinc.org/downloads/).

## Sex axlar, en fråga

Varje LOINC-term anger en fråga; resultatet är svaret. En term definieras av sex delar som sätts ihop till dess fullständiga namn: `Glucose:MCnc:Pt:Ser/Plas:Qn` är `2345-7`, massakoncentration av glukos i serum eller plasma.

| Axel | Betydelse | Exempel |
| --- | --- | --- |
| Komponent | Det som mäts eller observeras | Glukos, hjärtfrekvens |
| Egenskap | Typ av storhet | `MCnc` (massakoncentration), `NRat` (hastighet) |
| Tid | Observationens tidsintervall | `Pt` (tidpunkt), `24H` (24 timmar) |
| System | Provet eller det som observeras | `Ser/Plas` (serum eller plasma), `Bld` (blod), `Urine` (urin) |
| Skala | Typ av resultat | `Qn` (kvantitativ), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrativ) |
| Metod | Hur det utfördes, när det spelar roll (valfritt) | Teststicka, automatisk räkning |

## Crates

| Crate | Syfte |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® för Rust i ett enda beroende: allt i loinc-core, med loinc-fake och loinc-cli bakom features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® för Rust: LOINC-koder med kontrollsiffror enligt mod-10, termmodellen med sex axlar, en läsare för Loinc.csv och ett termlager i minnet med sökning. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Kommandoraden loinc: validera koder, beräkna kontrollsiffror, sök och filtrera i Loinc.csv, och generera fiktiva utgåvor. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Fröade, deterministiska, fiktiva data i LOINC®-form: koder, Loinc.csv-tabeller och tillhörande filer för tester, demor och prestandamätningar. |

## Snabbstart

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

- [API-dokumentation](https://docs.rs/loinc-rust): Varje typ och funktion på docs.rs, med exempel.
- [Specifikation](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): De projektspecifika regler som koden implementerar: koder, kontrollsiffror, axlar och tabellformatet.
- [LOINC hos Regenstrief](https://loinc.org/): Den officiella LOINC-webbplatsen: sök, dokumentation och nedladdningar.

## Kommandorad

Installera kommandot `loinc` för att validera koder och söka i en LOINC-tabell från skalet, eller generera en fiktiv utgåva för att prova allt utan att ladda ner LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Koden är licensierad under [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Byggd med [SvelteKit](https://svelte.dev) och [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® är ett registrerat varumärke i USA som tillhör Regenstrief Institute, Inc. Det här projektet är ett oberoende verk: det är inte knutet till, godkänt av eller certifierat av Regenstrief Institute och innehåller inget LOINC-innehåll. Upphovsrätten till LOINC-innehållet © tillhör Regenstrief Institute, Inc. och LOINC Committee, och det är tillgängligt utan kostnad enligt [LOINC-licensen](https://loinc.org/license/).
