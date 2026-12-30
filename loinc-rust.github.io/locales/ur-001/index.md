# Rust کے لیے LOINC

Rust میں LOINC کوڈز کو پارس، تصدیق اور تلاش کریں۔

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) لیبارٹری ٹیسٹوں، طبی مشاہدات اور طبی دستاویزات کی شناخت کا بین الاقوامی معیار ہے، تاکہ صحت کے ریکارڈ ایک ہی مفہوم کے ساتھ نتائج کا تبادلہ کر سکیں۔ `loinc-rust` LOINC کوڈز کو پارس اور ان کی تصدیق کرتا ہے، ہر اصطلاح کے چھ محوروں کا ماڈل بناتا ہے، سرکاری `Loinc.csv` جدول پڑھتا ہے اور اسے میموری میں تلاش کرتا ہے، بغیر کسی بیرونی انحصار کے۔

تراجم: [العربية](../ar-001/)، [বাংলা](../bn-001/)، [Cymraeg](../cy-001/)، [Dansk](../da-001/)، [Deutsch](../de-001/)، [English](../en-001/)، [Español](../es-001/)، [Français](../fr-001/)، [हिन्दी](../hi-001/)، [Bahasa Indonesia](../id-001/)، [Italiano](../it-001/)، [日本語](../ja-001/)، [한국어](../ko-001/)، [Nederlands](../nl-001/)، [Português](../pt-001/)، [Русский](../ru-001/)، [Svenska](../sv-001/)، [Kiswahili](../sw-001/)، [اردو](../ur-001/)، [Tiếng Việt](../vi-001/)، [中文](../zh-001/)

> یہ ترجمہ ایک مسودہ ہے جس کا کسی مادری زبان بولنے والے نے ابھی جائزہ نہیں لیا۔ اگر یہ [انگریزی نسخے](../en-001/) سے مختلف ہو تو انگریزی نسخہ درست ہے۔

## اپنا LOINC جدول خود لائیں

اس کریٹ میں **صرف کوڈ** ہے۔ LOINC کا مواد مفت استعمال کیا جا سکتا ہے لیکن Regenstrief Institute اسے [LOINC لائسنس](https://loinc.org/license/) کے تحت تقسیم کرتا ہے: اسے [loinc.org](https://loinc.org/downloads/) سے ڈاؤن لوڈ کریں۔

## چھ محور، ایک سوال

ہر LOINC اصطلاح ایک سوال کا نام ہے؛ نتیجہ اس کا جواب ہے۔ ایک اصطلاح چھ حصوں سے متعین ہوتی ہے، جو مل کر اس کا مکمل مخصوص نام بناتے ہیں: `Glucose:MCnc:Pt:Ser/Plas:Qn` دراصل `2345-7` ہے، یعنی سیرم یا پلازما میں گلوکوز کا کمیتی ارتکاز۔

| محور | مفہوم | مثالیں |
| --- | --- | --- |
| جزو | جو ناپا یا مشاہدہ کیا جاتا ہے | گلوکوز، دل کی دھڑکن کی شرح |
| خاصیت | مقدار کی قسم | `MCnc` (کمیتی ارتکاز)، `NRat` (شرح) |
| وقت | مشاہدے کا وقفہ | `Pt` (وقت کا ایک نقطہ)، `24H` (24 گھنٹے) |
| نظام | نمونہ یا مشاہدہ کی جانے والی چیز | `Ser/Plas` (سیرم یا پلازما)، `Bld` (خون)، `Urine` (پیشاب) |
| پیمانہ | نتیجے کی قسم | `Qn` (مقداری)، `Ord` (ترتیبی)، `Nom` (اسمی)، `Nar` (بیانیہ) |
| طریقہ | یہ کیسے کیا گیا، جب یہ اہم ہو (اختیاری) | ٹیسٹ سٹرپ، خودکار گنتی |

## کریٹس

| کریٹ | مقصد |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | ایک ہی انحصار میں Rust کے لیے LOINC®: loinc-core کی ہر چیز، اور فیچرز کے ذریعے loinc-fake اور loinc-cli۔ |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust کے لیے LOINC®: mod-10 چیک ڈیجٹ والے LOINC کوڈز، چھ محوروں والا اصطلاحی ماڈل، Loinc.csv ریڈر، اور تلاش کے ساتھ میموری میں اصطلاحات کا ذخیرہ۔ |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc کمانڈ لائن: کوڈز کی توثیق کریں، چیک ڈیجٹ شمار کریں، Loinc.csv میں تلاش اور فلٹر کریں، اور فرضی ریلیزز بنائیں۔ |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | سیڈ والا، متعین، فرضی LOINC®-شکل کا ڈیٹا: ٹیسٹس، ڈیموز اور بینچ مارکس کے لیے کوڈز، Loinc.csv ٹیبلز اور معاون فائلیں۔ |

## فوری آغاز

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

- [API دستاویزات](https://docs.rs/loinc-rust): docs.rs پر ہر ٹائپ اور فنکشن، مثالوں کے ساتھ۔
- [تفصیلی وضاحت](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): پروجیکٹ کے وہ مقامی قواعد جنہیں کوڈ نافذ کرتا ہے: کوڈز، چیک ڈیجٹس، محور اور جدول کی ساخت۔
- [Regenstrief پر LOINC](https://loinc.org/): LOINC کی سرکاری سائٹ: تلاش، دستاویزات اور ڈاؤن لوڈز۔

## کمانڈ لائن

شیل سے کوڈز کی توثیق اور LOINC ٹیبل میں تلاش کے لیے `loinc` کمانڈ انسٹال کریں، یا LOINC ڈاؤن لوڈ کیے بغیر سب کچھ آزمانے کے لیے ایک فرضی ریلیز بنائیں۔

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · کوڈ [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) لائسنس کے تحت · [SvelteKit](https://svelte.dev) اور [Lily Design System](https://lilydesignsystem.github.io/) سے بنایا گیا

LOINC® ریاستہائے متحدہ میں Regenstrief Institute, Inc. کا رجسٹرڈ ٹریڈ مارک ہے۔ یہ پروجیکٹ ایک آزاد کام ہے: اس کا Regenstrief Institute سے کوئی الحاق نہیں، نہ اس کی توثیق یا سند ہے، اور اس کے ساتھ LOINC کا کوئی مواد شامل نہیں۔ LOINC مواد کا کاپی رائٹ © Regenstrief Institute, Inc. اور LOINC کمیٹی کے پاس ہے، جو [LOINC لائسنس](https://loinc.org/license/) کے تحت بلا معاوضہ دستیاب ہے۔
