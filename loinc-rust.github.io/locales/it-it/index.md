# LOINC per Rust

Analizza, convalida e cerca codici LOINC in Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) è lo standard internazionale per identificare esami di laboratorio, osservazioni cliniche e documenti clinici, così che le cartelle cliniche possano scambiarsi risultati con lo stesso significato. `loinc-rust` analizza e convalida i codici LOINC, modella i sei assi di ogni termine, legge la tabella ufficiale `Loinc.csv` e vi cerca in memoria, senza alcuna dipendenza esterna.

Traduzioni: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Questa traduzione è una bozza non ancora rivista da un madrelingua. Se differisce dalla [versione inglese](../en-001/), fa fede la versione inglese.

## Porta la tua tabella LOINC

Questo crate contiene **solo codice**. I contenuti LOINC sono gratuiti ma sono distribuiti dal Regenstrief Institute con la [licenza LOINC](https://loinc.org/license/): scaricali da [loinc.org](https://loinc.org/downloads/).

## Sei assi, una domanda

Ogni termine LOINC indica una domanda; il risultato ne è la risposta. Un termine è definito da sei parti, unite nel suo nome completamente specificato: `Glucose:MCnc:Pt:Ser/Plas:Qn` è `2345-7`, la concentrazione di massa del glucosio nel siero o nel plasma.

| Asse | Significato | Esempi |
| --- | --- | --- |
| Componente | Ciò che viene misurato od osservato | Glucosio, frequenza cardiaca |
| Proprietà | Il tipo di grandezza | `MCnc` (concentrazione di massa), `NRat` (velocità) |
| Tempo | L'intervallo dell'osservazione | `Pt` (istante), `24H` (24 ore) |
| Sistema | Il campione o l'oggetto osservato | `Ser/Plas` (siero o plasma), `Bld` (sangue), `Urine` (urina) |
| Scala | Il tipo di risultato | `Qn` (quantitativa), `Ord` (ordinale), `Nom` (nominale), `Nar` (narrativa) |
| Metodo | Come è stato eseguito, quando è rilevante (facoltativo) | Striscia reattiva, conteggio automatico |

## Crate

| Crate | Scopo |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® per Rust in una sola dipendenza: tutto loinc-core, con loinc-fake e loinc-cli come funzionalità opzionali. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® per Rust: codici LOINC con cifre di controllo mod-10, il modello dei termini a sei assi, un lettore di Loinc.csv e un archivio di termini in memoria con ricerca. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | La riga di comando loinc: convalida codici, calcola cifre di controllo, cerca e filtra Loinc.csv e genera release fittizie. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Dati fittizi, deterministici e con seme, in forma di LOINC®: codici, tabelle Loinc.csv e file accessori per test, demo e benchmark. |

## Guida rapida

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

- [Documentazione API](https://docs.rs/loinc-rust): Ogni tipo e funzione su docs.rs, con esempi.
- [Specifica](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Le regole del progetto che il codice implementa: codici, cifre di controllo, assi e formato della tabella.
- [LOINC presso Regenstrief](https://loinc.org/): Il sito ufficiale di LOINC: ricerca, documentazione e download.

## Riga di comando

Installa il comando `loinc` per convalidare codici e cercare in una tabella LOINC dalla shell, oppure genera una release fittizia per provare tutto senza scaricare LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Codice con licenza [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Realizzato con [SvelteKit](https://svelte.dev) e il [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® è un marchio registrato negli Stati Uniti di Regenstrief Institute, Inc. Questo progetto è un'opera indipendente: non è affiliato, approvato né certificato da Regenstrief Institute e non include alcun contenuto LOINC. Il copyright dei contenuti LOINC © appartiene a Regenstrief Institute, Inc. e al LOINC Committee; sono disponibili gratuitamente con la [licenza LOINC](https://loinc.org/license/).
