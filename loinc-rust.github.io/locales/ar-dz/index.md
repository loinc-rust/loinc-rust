# LOINC للغة Rust

حلّل رموز LOINC وتحقّق منها وابحث فيها باستخدام Rust.

يُعدّ [LOINC](https://loinc.org/) ‏(Logical Observation Identifiers Names and Codes) المعيارَ الدولي لتعريف الفحوص المخبرية والملاحظات السريرية والوثائق السريرية، كي تتمكن السجلات الصحية من تبادل النتائج بالمعنى نفسه. تحلّل مكتبة `loinc-rust` رموز LOINC وتتحقق منها، وتنمذج المحاور الستة لكل مصطلح، وتقرأ الجدول الرسمي `Loinc.csv`، وتبحث فيه داخل الذاكرة، دون أي اعتماديات خارجية.

الترجمات: [العربية](../ar-001/)، [বাংলা](../bn-001/)، [Cymraeg](../cy-001/)، [Dansk](../da-001/)، [Deutsch](../de-001/)، [English](../en-001/)، [Español](../es-001/)، [Français](../fr-001/)، [हिन्दी](../hi-001/)، [Bahasa Indonesia](../id-001/)، [Italiano](../it-001/)، [日本語](../ja-001/)، [한국어](../ko-001/)، [Nederlands](../nl-001/)، [Português](../pt-001/)، [Русский](../ru-001/)، [Svenska](../sv-001/)، [Kiswahili](../sw-001/)، [اردو](../ur-001/)، [Tiếng Việt](../vi-001/)، [中文](../zh-001/)

> هذه الترجمة مسودة لم يراجعها بعدُ متحدث أصلي باللغة. إذا اختلفت عن [النسخة الإنجليزية](../en-001/)، فالنسخة الإنجليزية هي الصحيحة.

## أحضر جدول LOINC الخاص بك

تحتوي هذه الحزمة على **الشيفرة البرمجية فقط**. محتوى LOINC مجاني الاستخدام، لكن Regenstrief Institute يوزّعه بموجب [ترخيص LOINC](https://loinc.org/license/): نزّله من [loinc.org](https://loinc.org/downloads/).

## ستة محاور، سؤال واحد

يسمّي كل مصطلح في LOINC سؤالًا واحدًا، والنتيجة هي إجابته. يُعرَّف المصطلح بستة أجزاء تُجمع في اسمه المحدد بالكامل: `Glucose:MCnc:Pt:Ser/Plas:Qn` هو `2345-7`، أي التركيز الكتلي للغلوكوز في المصل أو البلازما.

| المحور | المعنى | أمثلة |
| --- | --- | --- |
| المكوّن | ما يُقاس أو يُلاحَظ | الغلوكوز، معدل ضربات القلب |
| الخاصية | نوع الكمية | `MCnc` (التركيز الكتلي)، `NRat` (المعدل) |
| الزمن | الفترة الزمنية للملاحظة | `Pt` (نقطة زمنية)، `24H` (24 ساعة) |
| النظام | العيّنة أو الشيء الملاحَظ | `Ser/Plas` (المصل أو البلازما)، `Bld` (الدم)، `Urine` (البول) |
| المقياس | نوع النتيجة | `Qn` (كمّي)، `Ord` (ترتيبي)، `Nom` (اسمي)، `Nar` (سردي) |
| الطريقة | كيف أُجري، حين يكون لذلك أثر (اختياري) | شريط اختبار، عدّ آلي |

## الحزم

| الحزمة | الغرض |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® للغة Rust باعتمادية واحدة: كل ما في loinc-core، مع loinc-fake وloinc-cli خلف ميزات اختيارية. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® للغة Rust: رموز LOINC مع أرقام التحقق mod-10، ونموذج المصطلحات ذو المحاور الستة، وقارئ لملف Loinc.csv، ومخزن مصطلحات داخل الذاكرة يدعم البحث. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | سطر أوامر loinc: تحقق من الرموز، واحسب أرقام التحقق، وابحث في Loinc.csv وصفِّه، وأنشئ إصدارات وهمية. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | بيانات وهمية حتمية ذات بذرة على شكل LOINC®: رموز وجداول Loinc.csv وملفات ملحقة للاختبارات والعروض التوضيحية وقياس الأداء. |

## بدء سريع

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

- [توثيق واجهة البرمجة](https://docs.rs/loinc-rust): كل نوع ودالة على docs.rs، مع أمثلة.
- [المواصفة](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): قواعد المشروع التي تنفّذها الشيفرة: الرموز، وأرقام التحقق، والمحاور، وتنسيق الجدول.
- [LOINC لدى Regenstrief](https://loinc.org/): موقع LOINC الرسمي: البحث، والتوثيق، والتنزيلات.

## سطر الأوامر

ثبّت الأمر `loinc` للتحقق من الرموز والبحث في جدول LOINC من الطرفية، أو أنشئ إصدارًا وهميًا لتجربة كل شيء دون تنزيل LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · الشيفرة مرخّصة بموجب [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · مبنيّ باستخدام [SvelteKit](https://svelte.dev) و[Lily Design System](https://lilydesignsystem.github.io/)

LOINC® علامة تجارية مسجلة في الولايات المتحدة لصالح Regenstrief Institute, Inc. هذا المشروع عمل مستقل: لا يرتبط بـ Regenstrief Institute، ولم يحصل على تأييده أو اعتماده، ولا يتضمن أي محتوى من LOINC. حقوق النشر لمحتوى LOINC © محفوظة لـ Regenstrief Institute, Inc. ولجنة LOINC، وهو متاح مجانًا بموجب [ترخيص LOINC](https://loinc.org/license/).
