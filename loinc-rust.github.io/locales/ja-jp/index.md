# Rust 向け LOINC

Rust で LOINC コードを解析・検証・検索します。

[LOINC](https://loinc.org/)（Logical Observation Identifiers Names and Codes：臨床検査・観測識別子名称コード）は、臨床検査、臨床観察、臨床文書を識別するための国際標準で、健康記録どうしが同じ意味で結果をやり取りできるようにします。`loinc-rust` は LOINC コードを解析・検証し、各用語の 6 つの軸をモデル化し、公式の `Loinc.csv` テーブルを読み込んでメモリ上で検索します。外部依存はありません。

翻訳：[العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> この翻訳は草稿であり、母語話者による確認はまだ行われていません。[英語版](../en-001/)と異なる場合は、英語版が正となります。

## LOINC テーブルはご自身でご用意ください

このクレートに含まれるのは**コードのみ**です。LOINC のコンテンツは無料で利用できますが、Regenstrief Institute が [LOINC ライセンス](https://loinc.org/license/)の下で配布しています。[loinc.org](https://loinc.org/downloads/) からダウンロードしてください。

## 6 つの軸、1 つの問い

LOINC の各用語は 1 つの問いを表し、結果がその答えです。用語は 6 つの部分で定義され、それらを連結したものが完全指定名になります。`Glucose:MCnc:Pt:Ser/Plas:Qn` は `2345-7`、すなわち血清または血漿中のグルコース質量濃度です。

| 軸 | 意味 | 例 |
| --- | --- | --- |
| 成分 | 測定または観察の対象 | グルコース、心拍数 |
| 特性 | 量の種類 | `MCnc`（質量濃度）、`NRat`（速度） |
| 時間 | 観察の時間間隔 | `Pt`（時点）、`24H`（24 時間） |
| 系 | 検体または観察対象 | `Ser/Plas`（血清または血漿）、`Bld`（血液）、`Urine`（尿） |
| 尺度 | 結果の種類 | `Qn`（定量）、`Ord`（順序）、`Nom`（名義）、`Nar`（記述） |
| 方法 | 実施方法（結果の解釈に関わる場合のみ・任意） | 試験紙、自動計数 |

## クレート

| クレート | 目的 |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | 依存関係ひとつで使える Rust 向け LOINC®：loinc-core のすべてに加え、loinc-fake と loinc-cli は機能フラグで有効化できます。 |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust 向け LOINC®：mod-10 チェックディジット付き LOINC コード、6 軸の用語モデル、Loinc.csv リーダー、検索機能付きのメモリ上の用語ストア。 |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc コマンドライン：コードの検証、チェックディジットの計算、Loinc.csv の検索と絞り込み、架空のリリースの生成。 |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | シード付きで決定的な、架空の LOINC® 形式のデータ：テスト、デモ、ベンチマーク用のコード、Loinc.csv テーブル、付属ファイル。 |

## クイックスタート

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

- [API ドキュメント](https://docs.rs/loinc-rust): docs.rs 上のすべての型と関数を、例とともに掲載。
- [仕様](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): コードが実装するプロジェクト独自の規則：コード、チェックディジット、軸、テーブル形式。
- [Regenstrief の LOINC](https://loinc.org/): LOINC 公式サイト：検索、ドキュメント、ダウンロード。

## コマンドライン

`loinc` コマンドをインストールすると、シェルからコードを検証して LOINC テーブルを検索できます。また、架空のリリースを生成すれば、LOINC をダウンロードせずにすべてを試せます。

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · コードのライセンスは [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · [SvelteKit](https://svelte.dev) と [Lily Design System](https://lilydesignsystem.github.io/) で構築

LOINC® は Regenstrief Institute, Inc. の米国における登録商標です。本プロジェクトは独立した成果物であり、Regenstrief Institute とは提携・承認・認証の関係になく、LOINC のコンテンツも含みません。LOINC のコンテンツの著作権は © Regenstrief Institute, Inc. および LOINC 委員会に帰属し、[LOINC ライセンス](https://loinc.org/license/)の下で無償で利用できます。
