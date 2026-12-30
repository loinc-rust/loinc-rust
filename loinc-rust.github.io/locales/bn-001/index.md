# Rust-এর জন্য LOINC

Rust-এ LOINC কোড পার্স, যাচাই ও অনুসন্ধান করুন।

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) হলো পরীক্ষাগারের পরীক্ষা, ক্লিনিক্যাল পর্যবেক্ষণ ও ক্লিনিক্যাল নথি শনাক্ত করার আন্তর্জাতিক মান, যাতে স্বাস্থ্য-নথিগুলো একই অর্থে ফলাফল বিনিময় করতে পারে। `loinc-rust` LOINC কোড পার্স ও যাচাই করে, প্রতিটি টার্মের ছয়টি অক্ষের মডেল তৈরি করে, সরকারি `Loinc.csv` টেবিল পড়ে এবং মেমরিতে তা খোঁজে, কোনো বাহ্যিক নির্ভরতা ছাড়াই।

অনুবাদ: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> এই অনুবাদটি একটি খসড়া, যা এখনো কোনো মাতৃভাষী পর্যালোচনা করেননি। [ইংরেজি সংস্করণ](../en-001/)-এর সাথে পার্থক্য থাকলে ইংরেজি সংস্করণই সঠিক।

## নিজের LOINC টেবিল সংগ্রহ করুন

এই crate-এ **শুধু কোড** আছে। LOINC বিষয়বস্তু বিনামূল্যে ব্যবহার করা যায়, তবে Regenstrief Institute তা [LOINC লাইসেন্স](https://loinc.org/license/)-এর অধীনে বিতরণ করে: এটি [loinc.org](https://loinc.org/downloads/) থেকে ডাউনলোড করুন।

## ছয়টি অক্ষ, একটি প্রশ্ন

প্রতিটি LOINC টার্ম একটি প্রশ্নের নাম; ফলাফল হলো তার উত্তর। একটি টার্ম ছয়টি অংশ দিয়ে সংজ্ঞায়িত হয়, যা জুড়ে তার পূর্ণ নির্দিষ্ট নাম তৈরি হয়: `Glucose:MCnc:Pt:Ser/Plas:Qn` হলো `2345-7`, অর্থাৎ সিরাম বা প্লাজমায় গ্লুকোজের ভর-ঘনত্ব।

| অক্ষ | অর্থ | উদাহরণ |
| --- | --- | --- |
| উপাদান | যা পরিমাপ বা পর্যবেক্ষণ করা হয় | গ্লুকোজ, হৃদস্পন্দনের হার |
| বৈশিষ্ট্য | রাশির ধরন | `MCnc` (ভর-ঘনত্ব), `NRat` (হার) |
| সময় | পর্যবেক্ষণের সময়কাল | `Pt` (নির্দিষ্ট সময়বিন্দু), `24H` (২৪ ঘণ্টা) |
| ব্যবস্থা | নমুনা বা যে বিষয় পর্যবেক্ষণ করা হয় | `Ser/Plas` (সিরাম বা প্লাজমা), `Bld` (রক্ত), `Urine` (প্রস্রাব) |
| স্কেল | ফলাফলের ধরন | `Qn` (পরিমাণগত), `Ord` (ক্রমবাচক), `Nom` (নামবাচক), `Nar` (বর্ণনামূলক) |
| পদ্ধতি | কীভাবে করা হয়েছে, যখন তা গুরুত্বপূর্ণ (ঐচ্ছিক) | টেস্ট স্ট্রিপ, স্বয়ংক্রিয় গণনা |

## ক্রেট

| ক্রেট | উদ্দেশ্য |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | এক নির্ভরতায় Rust-এর জন্য LOINC®: loinc-core-এর সবকিছু, আর loinc-fake ও loinc-cli ফিচারের মাধ্যমে। |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust-এর জন্য LOINC®: mod-10 চেক ডিজিটসহ LOINC কোড, ছয়-অক্ষের টার্ম মডেল, একটি Loinc.csv রিডার এবং অনুসন্ধানসহ মেমরিভিত্তিক টার্ম স্টোর। |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc কমান্ড লাইন: কোড যাচাই করুন, চেক ডিজিট গণনা করুন, Loinc.csv অনুসন্ধান ও ফিল্টার করুন, এবং কাল্পনিক রিলিজ তৈরি করুন। |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | সিডযুক্ত, নির্ধারিত, কাল্পনিক LOINC®-আকৃতির ডেটা: পরীক্ষা, ডেমো ও বেঞ্চমার্কের জন্য কোড, Loinc.csv টেবিল এবং আনুষঙ্গিক ফাইল। |

## দ্রুত শুরু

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

- [API ডকুমেন্টেশন](https://docs.rs/loinc-rust): docs.rs-এ প্রতিটি টাইপ ও ফাংশন, উদাহরণসহ।
- [স্পেসিফিকেশন](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): কোড যে প্রকল্প-নির্দিষ্ট নিয়মগুলো বাস্তবায়ন করে: কোড, চেক ডিজিট, অক্ষ ও টেবিলের ফরম্যাট।
- [Regenstrief-এ LOINC](https://loinc.org/): LOINC-এর সরকারি সাইট: অনুসন্ধান, ডকুমেন্টেশন ও ডাউনলোড।

## কমান্ড লাইন

শেল থেকে কোড যাচাই ও LOINC টেবিল অনুসন্ধানের জন্য `loinc` কমান্ড ইনস্টল করুন, অথবা LOINC ডাউনলোড ছাড়াই সবকিছু চেষ্টা করতে একটি কাল্পনিক রিলিজ তৈরি করুন।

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · কোড [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) লাইসেন্সপ্রাপ্ত · [SvelteKit](https://svelte.dev) ও [Lily Design System](https://lilydesignsystem.github.io/) দিয়ে তৈরি

LOINC® হলো Regenstrief Institute, Inc.-এর একটি মার্কিন যুক্তরাষ্ট্রে নিবন্ধিত ট্রেডমার্ক। এই প্রকল্প একটি স্বাধীন কাজ: এটি Regenstrief Institute-এর সাথে যুক্ত নয়, তাদের দ্বারা অনুমোদিত বা প্রত্যয়িত নয় এবং এতে কোনো LOINC বিষয়বস্তু অন্তর্ভুক্ত নেই। LOINC বিষয়বস্তুর কপিরাইট © Regenstrief Institute, Inc. ও LOINC কমিটির, যা [LOINC লাইসেন্স](https://loinc.org/license/)-এর অধীনে বিনামূল্যে পাওয়া যায়।
