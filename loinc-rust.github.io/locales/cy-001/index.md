# LOINC ar gyfer Rust

Dosrannu, dilysu a chwilio codau LOINC yn Rust.

Mae [LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) yn safon ryngwladol ar gyfer adnabod profion labordy, arsylwadau clinigol a dogfennau clinigol, fel y gall cofnodion iechyd gyfnewid canlyniadau sydd â’r un ystyr. Mae `loinc-rust` yn dosrannu ac yn dilysu codau LOINC, yn modelu chwe echelin pob term, yn darllen y tabl swyddogol `Loinc.csv`, ac yn ei chwilio yn y cof, heb unrhyw ddibyniaethau allanol.

Cyfieithiadau: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Drafft yw’r cyfieithiad hwn, ac nid yw siaradwr iaith gyntaf wedi’i adolygu eto. Os yw’n wahanol i’r [fersiwn Saesneg](../en-001/), y fersiwn Saesneg sy’n gywir.

## Dewch â’ch tabl LOINC eich hun

Mae’r crate hwn yn cynnwys **cod yn unig**. Mae cynnwys LOINC am ddim i’w ddefnyddio, ond mae Regenstrief Institute yn ei ddosbarthu o dan y [drwydded LOINC](https://loinc.org/license/): lawrlwythwch ef o [loinc.org](https://loinc.org/downloads/).

## Chwe echelin, un cwestiwn

Mae pob term LOINC yn enwi un cwestiwn; y canlyniad yw’r ateb. Caiff term ei ddiffinio gan chwe rhan, wedi’u cyfuno yn ei enw wedi’i nodi’n llawn: `Glucose:MCnc:Pt:Ser/Plas:Qn` yw `2345-7`, crynodiad màs glwcos mewn serwm neu blasma.

| Echelin | Ystyr | Enghreifftiau |
| --- | --- | --- |
| Cydran | Beth sy’n cael ei fesur neu ei arsylwi | Glwcos, cyfradd curiad y galon |
| Priodwedd | Y math o swm | `MCnc` (crynodiad màs), `NRat` (cyfradd) |
| Amser | Cyfnod yr arsylwi | `Pt` (pwynt mewn amser), `24H` (24 awr) |
| System | Y sbesimen neu’r peth a arsylwir | `Ser/Plas` (serwm neu blasma), `Bld` (gwaed), `Urine` (wrin) |
| Graddfa | Y math o ganlyniad | `Qn` (meintiol), `Ord` (trefnol), `Nom` (enwol), `Nar` (naratif) |
| Dull | Sut y’i gwnaed, pan fo hynny’n bwysig (dewisol) | Stribed profi, cyfrif awtomatig |

## Cratiau

| Crate | Diben |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® ar gyfer Rust mewn un ddibyniaeth: popeth yn loinc-core, gyda loinc-fake a loinc-cli y tu ôl i nodweddion dewisol. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® ar gyfer Rust: codau LOINC gyda digidau gwirio mod-10, y model termau chwe echelin, darllenydd Loinc.csv, a storfa termau yn y cof gyda chwilio. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Llinell orchymyn loinc: dilysu codau, cyfrifo digidau gwirio, chwilio a hidlo Loinc.csv, a chynhyrchu rhyddhadau ffuglennol. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Data ffuglennol, penderfynedig, wedi’i hadu, ar ffurf LOINC®: codau, tablau Loinc.csv, a ffeiliau ategol ar gyfer profion, arddangosiadau, a meincnodau. |

## Dechrau cyflym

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

- [Dogfennaeth API](https://docs.rs/loinc-rust): Pob math a ffwythiant ar docs.rs, gydag enghreifftiau.
- [Manyleb](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Rheolau’r prosiect y mae’r cod yn eu gweithredu: codau, digidau gwirio, echelinau a fformat y tabl.
- [LOINC yn Regenstrief](https://loinc.org/): Gwefan swyddogol LOINC: chwilio, dogfennaeth a lawrlwythiadau.

## Llinell orchymyn

Gosodwch y gorchymyn `loinc` i ddilysu codau a chwilio tabl LOINC o’r gragen, neu cynhyrchwch ryddhad ffuglennol i roi cynnig ar bopeth heb lawrlwytho LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Cod wedi’i drwyddedu o dan [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Wedi’i adeiladu gyda [SvelteKit](https://svelte.dev) a [Lily Design System](https://lilydesignsystem.github.io/)

Mae LOINC® yn nod masnach cofrestredig yn yr Unol Daleithiau sy’n eiddo i Regenstrief Institute, Inc. Gwaith annibynnol yw’r prosiect hwn: nid yw’n gysylltiedig â Regenstrief Institute, nac wedi’i gymeradwyo na’i ardystio ganddo, ac nid yw’n cynnwys unrhyw gynnwys LOINC. Mae hawlfraint cynnwys LOINC © yn eiddo i Regenstrief Institute, Inc. a Phwyllgor LOINC, ac mae ar gael am ddim o dan y [drwydded LOINC](https://loinc.org/license/).
