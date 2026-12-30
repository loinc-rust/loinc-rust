# LOINC kwa Rust

Changanua, thibitisha na tafuta misimbo ya LOINC katika Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) ni kiwango cha kimataifa cha kutambua vipimo vya maabara, uchunguzi wa kitabibu na nyaraka za kitabibu, ili rekodi za afya ziweze kubadilishana matokeo kwa maana ileile. `loinc-rust` hubadilisha na kuthibitisha misimbo ya LOINC, huunda modeli ya shoka sita za kila istilahi, husoma jedwali rasmi la `Loinc.csv`, na kulitafuta kwenye kumbukumbu, bila utegemezi wowote wa nje.

Tafsiri: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Tafsiri hii ni rasimu ambayo mzungumzaji wa lugha ya kwanza bado hajaikagua. Ikitofautiana na [toleo la Kiingereza](../en-001/), toleo la Kiingereza ndilo sahihi.

## Leta jedwali lako la LOINC

Crate hii ina **msimbo tu**. Maudhui ya LOINC ni bure kutumia lakini husambazwa na Regenstrief Institute chini ya [Leseni ya LOINC](https://loinc.org/license/): yapakue kutoka [loinc.org](https://loinc.org/downloads/).

## Shoka sita, swali moja

Kila istilahi ya LOINC hutaja swali moja; matokeo ni jibu lake. Istilahi hufafanuliwa kwa sehemu sita, zinazounganishwa kuwa jina lake kamili: `Glucose:MCnc:Pt:Ser/Plas:Qn` ni `2345-7`, yaani mkusanyiko wa wingi wa glukosi kwenye seramu au plazma.

| Mhimili | Maana | Mifano |
| --- | --- | --- |
| Kijenzi | Kinachopimwa au kuchunguzwa | Glukosi, kasi ya moyo |
| Sifa | Aina ya kiasi | `MCnc` (mkusanyiko wa wingi), `NRat` (kasi) |
| Muda | Kipindi cha uchunguzi | `Pt` (wakati mahususi), `24H` (saa 24) |
| Mfumo | Sampuli au kitu kinachochunguzwa | `Ser/Plas` (seramu au plazma), `Bld` (damu), `Urine` (mkojo) |
| Kipimo | Aina ya matokeo | `Qn` (kiidadi), `Ord` (kidaraja), `Nom` (kijina), `Nar` (simulizi) |
| Mbinu | Jinsi ilivyofanywa, inapohusika (hiari) | Kipimo cha utepe, hesabu ya kiotomatiki |

## Crate

| Crate | Madhumuni |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® kwa Rust katika tegemeo moja: kila kitu kilicho katika loinc-core, pamoja na loinc-fake na loinc-cli kama vipengele vya hiari. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® kwa Rust: misimbo ya LOINC yenye tarakimu za ukaguzi za mod-10, modeli ya istilahi ya shoka sita, kisomaji cha Loinc.csv, na hifadhi ya istilahi kwenye kumbukumbu yenye utafutaji. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Mstari wa amri wa loinc: thibitisha misimbo, kokotoa tarakimu hakiki, tafuta na chuja Loinc.csv, na tengeneza matoleo ya kubuni. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Data ya kubuni yenye umbo la LOINC®, inayotabirika na yenye mbegu: misimbo, majedwali ya Loinc.csv, na faili saidizi kwa majaribio, maonyesho, na vipimo vya utendaji. |

## Anza haraka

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

- [Nyaraka za API](https://docs.rs/loinc-rust): Kila aina na kitendakazi kwenye docs.rs, pamoja na mifano.
- [Vipimo](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Kanuni za mradi ambazo msimbo unatekeleza: misimbo, tarakimu za ukaguzi, shoka na muundo wa jedwali.
- [LOINC katika Regenstrief](https://loinc.org/): Tovuti rasmi ya LOINC: utafutaji, nyaraka na upakuaji.

## Mstari wa amri

Sakinisha amri ya `loinc` ili kuthibitisha misimbo na kutafuta jedwali la LOINC kutoka kwenye shell, au tengeneza toleo la kubuni ili kujaribu kila kitu bila kupakua LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Msimbo una leseni ya [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Imejengwa kwa [SvelteKit](https://svelte.dev) na [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® ni alama ya biashara iliyosajiliwa nchini Marekani ya Regenstrief Institute, Inc. Mradi huu ni kazi huru: hauhusiani na, haujaidhinishwa wala kuthibitishwa na Regenstrief Institute, na hauna maudhui yoyote ya LOINC. Hakimiliki ya maudhui ya LOINC © Regenstrief Institute, Inc. na Kamati ya LOINC, inapatikana bila malipo chini ya [Leseni ya LOINC](https://loinc.org/license/).
