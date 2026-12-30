# LOINC untuk Rust

Mengurai, memvalidasi, dan mencari kode LOINC di Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) adalah standar internasional untuk mengidentifikasi pemeriksaan laboratorium, observasi klinis, dan dokumen klinis, sehingga rekam kesehatan dapat bertukar hasil dengan makna yang sama. `loinc-rust` mengurai dan memvalidasi kode LOINC, memodelkan keenam sumbu setiap istilah, membaca tabel resmi `Loinc.csv`, dan mencarinya di memori, tanpa dependensi eksternal.

Terjemahan: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Terjemahan ini adalah draf yang belum ditinjau oleh penutur asli. Jika berbeda dengan [versi bahasa Inggris](../en-001/), versi bahasa Inggris yang benar.

## Siapkan tabel LOINC Anda sendiri

Crate ini hanya berisi **kode**. Konten LOINC gratis digunakan, tetapi didistribusikan oleh Regenstrief Institute di bawah [Lisensi LOINC](https://loinc.org/license/): unduh dari [loinc.org](https://loinc.org/downloads/).

## Enam sumbu, satu pertanyaan

Setiap istilah LOINC menamai satu pertanyaan; hasilnya adalah jawabannya. Sebuah istilah didefinisikan oleh enam bagian yang digabung menjadi nama lengkapnya: `Glucose:MCnc:Pt:Ser/Plas:Qn` adalah `2345-7`, konsentrasi massa glukosa dalam serum atau plasma.

| Sumbu | Arti | Contoh |
| --- | --- | --- |
| Komponen | Apa yang diukur atau diamati | Glukosa, denyut jantung |
| Properti | Jenis besaran | `MCnc` (konsentrasi massa), `NRat` (laju) |
| Waktu | Rentang waktu pengamatan | `Pt` (satu titik waktu), `24H` (24 jam) |
| Sistem | Spesimen atau hal yang diamati | `Ser/Plas` (serum atau plasma), `Bld` (darah), `Urine` (urine) |
| Skala | Jenis hasil | `Qn` (kuantitatif), `Ord` (ordinal), `Nom` (nominal), `Nar` (naratif) |
| Metode | Cara pelaksanaannya, bila penting (opsional) | Strip uji, penghitungan otomatis |

## Crate

| Crate | Tujuan |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® untuk Rust dalam satu dependensi: semua isi loinc-core, dengan loinc-fake dan loinc-cli sebagai fitur opsional. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® untuk Rust: kode LOINC dengan digit pemeriksa mod-10, model istilah enam sumbu, pembaca Loinc.csv, dan penyimpanan istilah di memori dengan fitur pencarian. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Baris perintah loinc: validasi kode, hitung digit periksa, cari dan saring Loinc.csv, serta buat rilis fiktif. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Data fiktif berbentuk LOINC® yang deterministik dan memakai seed: kode, tabel Loinc.csv, dan berkas pelengkap untuk pengujian, demo, dan tolok ukur. |

## Mulai cepat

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

- [Dokumentasi API](https://docs.rs/loinc-rust): Setiap tipe dan fungsi di docs.rs, lengkap dengan contoh.
- [Spesifikasi](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Aturan proyek yang diimplementasikan kode: kode, digit pemeriksa, sumbu, dan format tabel.
- [LOINC di Regenstrief](https://loinc.org/): Situs resmi LOINC: pencarian, dokumentasi, dan unduhan.

## Baris perintah

Instal perintah `loinc` untuk memvalidasi kode dan mencari tabel LOINC dari shell, atau buat rilis fiktif untuk mencoba semuanya tanpa mengunduh LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Kode berlisensi [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Dibangun dengan [SvelteKit](https://svelte.dev) dan [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® adalah merek dagang terdaftar di Amerika Serikat milik Regenstrief Institute, Inc. Proyek ini adalah karya independen: tidak berafiliasi dengan, didukung oleh, atau disertifikasi oleh Regenstrief Institute, dan tidak menyertakan konten LOINC apa pun. Hak cipta konten LOINC © Regenstrief Institute, Inc. dan Komite LOINC, tersedia tanpa biaya di bawah [Lisensi LOINC](https://loinc.org/license/).
