# Rust 版 LOINC

以 Rust 解析、驗證及搜尋 LOINC 代碼。

[LOINC](https://loinc.org/)（Logical Observation Identifiers Names and Codes，觀察指標標識符邏輯命名與編碼系統）是用於識別檢驗項目、臨床觀察與臨床文件的國際標準，讓健康紀錄能以相同的意義交換結果。`loinc-rust` 可解析並驗證 LOINC 代碼，為每個術語的六個軸建立模型，讀取官方 `Loinc.csv` 表格，並在記憶體中進行搜尋，且不依賴任何外部套件。

翻譯：[العربية](../ar-001/)、[বাংলা](../bn-001/)、[Cymraeg](../cy-001/)、[Dansk](../da-001/)、[Deutsch](../de-001/)、[English](../en-001/)、[Español](../es-001/)、[Français](../fr-001/)、[हिन्दी](../hi-001/)、[Bahasa Indonesia](../id-001/)、[Italiano](../it-001/)、[日本語](../ja-001/)、[한국어](../ko-001/)、[Nederlands](../nl-001/)、[Português](../pt-001/)、[Русский](../ru-001/)、[Svenska](../sv-001/)、[Kiswahili](../sw-001/)、[اردو](../ur-001/)、[Tiếng Việt](../vi-001/)、[中文](../zh-001/)

> 此翻譯為草稿，尚未經母語人士審閱。如與[英文版](../en-001/)不一致，以英文版為準。

## 請自備 LOINC 表格

本 crate **僅包含程式碼**。LOINC 內容可免費使用，但由 Regenstrief Institute 依據 [LOINC 授權條款](https://loinc.org/license/)發布：請從 [loinc.org](https://loinc.org/downloads/) 下載。

## 六個軸，一個問題

每個 LOINC 術語代表一個問題，而結果就是它的答案。術語由六個部分定義，這些部分串接起來構成其完整指定名稱：`Glucose:MCnc:Pt:Ser/Plas:Qn` 即 `2345-7`，表示血清或血漿中的葡萄糖質量濃度。

| 軸 | 意義 | 範例 |
| --- | --- | --- |
| 成分 | 測量或觀察的對象 | 葡萄糖、心率 |
| 屬性 | 量的類型 | `MCnc`（質量濃度）、`NRat`（速率） |
| 時間 | 觀察的時間區間 | `Pt`（時間點）、`24H`（24 小時） |
| 系統 | 檢體或被觀察的事物 | `Ser/Plas`（血清或血漿）、`Bld`（血液）、`Urine`（尿液） |
| 尺度 | 結果的類型 | `Qn`（定量）、`Ord`（有序）、`Nom`（名義）、`Nar`（敘述） |
| 方法 | 檢測方式，僅在影響結果解讀時使用（選用） | 試紙、自動計數 |

## Crate 列表

| Crate | 用途 |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | 只需一個相依套件即可在 Rust 中使用 LOINC®：包含 loinc-core 的全部內容，loinc-fake 和 loinc-cli 透過功能旗標啟用。 |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust 版 LOINC®：具 mod-10 檢查碼的 LOINC 代碼、六軸術語模型、Loinc.csv 讀取器，以及支援搜尋的記憶體術語庫。 |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc 命令列：驗證代碼、計算檢查碼、搜尋和篩選 Loinc.csv，以及產生虛構版本。 |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | 帶種子、確定性的虛構 LOINC® 形態資料：用於測試、展示和效能評測的代碼、Loinc.csv 表和附屬檔案。 |

## 快速入門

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

- [API 文件](https://docs.rs/loinc-rust): docs.rs 上的每個型別與函式，均附範例。
- [規格](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): 程式碼所實作的專案規則：代碼、檢查碼、軸與表格格式。
- [Regenstrief 的 LOINC](https://loinc.org/): LOINC 官方網站：搜尋、文件與下載。

## 命令列

安裝 `loinc` 指令，即可在 shell 中驗證代碼並搜尋 LOINC 表；也可以產生一個虛構版本，無須下載 LOINC 就能試用全部功能。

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · 程式碼依據 [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) 授權 · 使用 [SvelteKit](https://svelte.dev) 與 [Lily Design System](https://lilydesignsystem.github.io/) 建置

LOINC® 是 Regenstrief Institute, Inc. 在美國的註冊商標。本專案為獨立作品：與 Regenstrief Institute 無關聯，未獲其認可或認證，且不附帶任何 LOINC 內容。LOINC 內容的著作權 © 歸 Regenstrief Institute, Inc. 與 LOINC 委員會所有，可依據 [LOINC 授權條款](https://loinc.org/license/)免費取得。
