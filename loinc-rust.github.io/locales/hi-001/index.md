# Rust के लिए LOINC

Rust में LOINC कोड पार्स करें, सत्यापित करें और खोजें।

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) प्रयोगशाला परीक्षणों, नैदानिक अवलोकनों और नैदानिक दस्तावेज़ों की पहचान के लिए अंतरराष्ट्रीय मानक है, ताकि स्वास्थ्य रिकॉर्ड एक ही अर्थ के साथ परिणामों का आदान-प्रदान कर सकें। `loinc-rust` LOINC कोड को पार्स और सत्यापित करता है, हर पद के छह अक्षों को मॉडल करता है, आधिकारिक `Loinc.csv` तालिका पढ़ता है और उसे मेमोरी में खोजता है, वह भी बिना किसी बाहरी निर्भरता के।

अनुवाद: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> यह अनुवाद एक मसौदा है, जिसकी समीक्षा अभी तक किसी मातृभाषी ने नहीं की है। यदि यह [अंग्रेज़ी संस्करण](../en-001/) से भिन्न हो, तो अंग्रेज़ी संस्करण ही सही है।

## अपनी LOINC तालिका स्वयं लाएँ

इस crate में **केवल कोड** है। LOINC सामग्री का उपयोग निःशुल्क है, लेकिन Regenstrief Institute इसे [LOINC लाइसेंस](https://loinc.org/license/) के तहत वितरित करता है: इसे [loinc.org](https://loinc.org/downloads/) से डाउनलोड करें।

## छह अक्ष, एक प्रश्न

हर LOINC पद एक प्रश्न का नाम है; परिणाम उसका उत्तर है। एक पद छह भागों से परिभाषित होता है, जिन्हें जोड़कर उसका पूर्ण निर्दिष्ट नाम बनता है: `Glucose:MCnc:Pt:Ser/Plas:Qn` का कोड `2345-7` है, यानी सीरम या प्लाज़्मा में ग्लूकोज़ की द्रव्यमान सांद्रता।

| अक्ष | अर्थ | उदाहरण |
| --- | --- | --- |
| घटक | क्या मापा या देखा जाता है | ग्लूकोज़, हृदय गति |
| गुण | मात्रा का प्रकार | `MCnc` (द्रव्यमान सांद्रता), `NRat` (दर) |
| समय | अवलोकन की समयावधि | `Pt` (समय का एक बिंदु), `24H` (24 घंटे) |
| प्रणाली | नमूना या देखी जाने वाली वस्तु | `Ser/Plas` (सीरम या प्लाज़्मा), `Bld` (रक्त), `Urine` (मूत्र) |
| पैमाना | परिणाम का प्रकार | `Qn` (मात्रात्मक), `Ord` (क्रमसूचक), `Nom` (नामिक), `Nar` (वर्णनात्मक) |
| विधि | इसे कैसे किया गया, जब इससे फ़र्क पड़ता हो (वैकल्पिक) | टेस्ट स्ट्रिप, स्वचालित गणना |

## क्रेट

| क्रेट | उद्देश्य |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | एक ही निर्भरता में Rust के लिए LOINC®: loinc-core का सब कुछ, साथ में फ़ीचर के रूप में loinc-fake और loinc-cli। |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust के लिए LOINC®: mod-10 चेक अंकों वाले LOINC कोड, छह-अक्ष पद मॉडल, Loinc.csv रीडर, और खोज सुविधा वाला इन-मेमोरी पद भंडार। |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc कमांड लाइन: कोड सत्यापित करें, चेक डिजिट की गणना करें, Loinc.csv में खोजें और फ़िल्टर करें, और काल्पनिक रिलीज़ बनाएँ। |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | सीड वाला, नियतात्मक, काल्पनिक LOINC®-आकार का डेटा: परीक्षण, डेमो और बेंचमार्क के लिए कोड, Loinc.csv तालिकाएँ और सहायक फ़ाइलें। |

## त्वरित शुरुआत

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

- [API दस्तावेज़ीकरण](https://docs.rs/loinc-rust): docs.rs पर हर टाइप और फ़ंक्शन, उदाहरणों सहित।
- [विनिर्देश](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): वे परियोजना-स्तरीय नियम जिन्हें कोड लागू करता है: कोड, चेक अंक, अक्ष और तालिका प्रारूप।
- [Regenstrief पर LOINC](https://loinc.org/): आधिकारिक LOINC साइट: खोज, दस्तावेज़ीकरण और डाउनलोड।

## कमांड लाइन

शेल से कोड सत्यापित करने और LOINC तालिका खोजने के लिए `loinc` कमांड इंस्टॉल करें, या LOINC डाउनलोड किए बिना सब कुछ आज़माने के लिए एक काल्पनिक रिलीज़ बनाएँ।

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · कोड [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) के तहत लाइसेंस प्राप्त · [SvelteKit](https://svelte.dev) और [Lily Design System](https://lilydesignsystem.github.io/) से निर्मित

LOINC® संयुक्त राज्य अमेरिका में Regenstrief Institute, Inc. का पंजीकृत ट्रेडमार्क है। यह परियोजना एक स्वतंत्र कार्य है: यह Regenstrief Institute से संबद्ध, समर्थित या प्रमाणित नहीं है, और इसमें कोई LOINC सामग्री शामिल नहीं है। LOINC सामग्री का कॉपीराइट © Regenstrief Institute, Inc. और LOINC समिति के पास है, और यह [LOINC लाइसेंस](https://loinc.org/license/) के तहत निःशुल्क उपलब्ध है।
