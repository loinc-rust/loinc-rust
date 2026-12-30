# LOINC für Rust

LOINC-Codes in Rust parsen, validieren und durchsuchen.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) ist der internationale Standard zur Identifizierung von Laboruntersuchungen, klinischen Beobachtungen und klinischen Dokumenten, damit Gesundheitsakten Ergebnisse mit derselben Bedeutung austauschen können. `loinc-rust` parst und validiert LOINC-Codes, modelliert die sechs Achsen jedes Begriffs, liest die offizielle Tabelle `Loinc.csv` ein und durchsucht sie im Arbeitsspeicher – ohne externe Abhängigkeiten.

Übersetzungen: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Diese Übersetzung ist ein Entwurf, der noch nicht von einer Person mit dieser Muttersprache geprüft wurde. Weicht sie von der [englischen Fassung](../en-001/) ab, gilt die englische Fassung.

## Eigene LOINC-Tabelle mitbringen

Dieses Crate enthält **nur Code**. LOINC-Inhalte sind kostenlos nutzbar, werden aber vom Regenstrief Institute unter der [LOINC-Lizenz](https://loinc.org/license/) verbreitet: Laden Sie sie von [loinc.org](https://loinc.org/downloads/) herunter.

## Sechs Achsen, eine Frage

Jeder LOINC-Begriff benennt eine Frage; das Ergebnis ist ihre Antwort. Ein Begriff wird durch sechs Teile definiert, die zu seinem vollständig spezifizierten Namen zusammengefügt werden: `Glucose:MCnc:Pt:Ser/Plas:Qn` ist `2345-7`, die Massenkonzentration von Glukose in Serum oder Plasma.

| Achse | Bedeutung | Beispiele |
| --- | --- | --- |
| Komponente | Was gemessen oder beobachtet wird | Glukose, Herzfrequenz |
| Eigenschaft | Die Art der Größe | `MCnc` (Massenkonzentration), `NRat` (Rate) |
| Zeit | Der Zeitraum der Beobachtung | `Pt` (Zeitpunkt), `24H` (24 Stunden) |
| System | Die Probe oder das Beobachtete | `Ser/Plas` (Serum oder Plasma), `Bld` (Blut), `Urine` (Urin) |
| Skala | Die Art des Ergebnisses | `Qn` (quantitativ), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrativ) |
| Methode | Wie es durchgeführt wurde, wenn es darauf ankommt (optional) | Teststreifen, automatisierte Zählung |

## Crates

| Crate | Zweck |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® für Rust in einer Abhängigkeit: alles aus loinc-core, dazu loinc-fake und loinc-cli als optionale Features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® für Rust: LOINC-Codes mit Mod-10-Prüfziffern, das Begriffsmodell mit sechs Achsen, ein Loinc.csv-Leser und ein Begriffsspeicher im Arbeitsspeicher mit Suche. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Die Kommandozeile loinc: Codes validieren, Prüfziffern berechnen, Loinc.csv durchsuchen und filtern sowie fiktive Releases erzeugen. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Mit Seed erzeugte, deterministische, fiktive Daten in LOINC®-Form: Codes, Loinc.csv-Tabellen und Zusatzdateien für Tests, Demos und Benchmarks. |

## Schnellstart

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

- [API-Dokumentation](https://docs.rs/loinc-rust): Jeder Typ und jede Funktion auf docs.rs, mit Beispielen.
- [Spezifikation](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Die projektspezifischen Regeln, die der Code umsetzt: Codes, Prüfziffern, Achsen und das Tabellenformat.
- [LOINC beim Regenstrief Institute](https://loinc.org/): Die offizielle LOINC-Website: Suche, Dokumentation und Downloads.

## Kommandozeile

Installieren Sie den Befehl `loinc`, um Codes zu validieren und eine LOINC-Tabelle in der Shell zu durchsuchen, oder erzeugen Sie ein fiktives Release, um alles ohne LOINC-Download auszuprobieren.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Code unter der Lizenz [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Erstellt mit [SvelteKit](https://svelte.dev) und dem [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® ist eine in den Vereinigten Staaten eingetragene Marke von Regenstrief Institute, Inc. Dieses Projekt ist ein unabhängiges Werk: Es steht in keiner Verbindung zum Regenstrief Institute, wird von diesem weder unterstützt noch zertifiziert und enthält keine LOINC-Inhalte. Das Urheberrecht an den LOINC-Inhalten liegt bei © Regenstrief Institute, Inc. und dem LOINC Committee; sie sind unter der [LOINC-Lizenz](https://loinc.org/license/) kostenlos verfügbar.
