# Rust 版 LOINC

用 Rust 解析、验证和搜索 LOINC 代码。

[LOINC](https://loinc.org/)（Logical Observation Identifiers Names and Codes，观测指标标识符逻辑命名与编码系统）是用于标识实验室检验、临床观察和临床文档的国际标准，使健康记录能够以相同的含义交换结果。`loinc-rust` 可解析和验证 LOINC 代码，为每个术语的六个轴建模，读取官方 `Loinc.csv` 表格，并在内存中进行搜索，且不依赖任何外部库。

翻译：[العربية](../ar-001/)、[বাংলা](../bn-001/)、[Cymraeg](../cy-001/)、[Dansk](../da-001/)、[Deutsch](../de-001/)、[English](../en-001/)、[Español](../es-001/)、[Français](../fr-001/)、[हिन्दी](../hi-001/)、[Bahasa Indonesia](../id-001/)、[Italiano](../it-001/)、[日本語](../ja-001/)、[한국어](../ko-001/)、[Nederlands](../nl-001/)、[Português](../pt-001/)、[Русский](../ru-001/)、[Svenska](../sv-001/)、[Kiswahili](../sw-001/)、[اردو](../ur-001/)、[Tiếng Việt](../vi-001/)、[中文](../zh-001/)

> 此翻译为草稿，尚未经母语人士审校。如与[英文版](../en-001/)不一致，以英文版为准。

## 请自备 LOINC 表格

本 crate **仅包含代码**。LOINC 内容可免费使用，但由 Regenstrief Institute 依据 [LOINC 许可证](https://loinc.org/license/)发布：请从 [loinc.org](https://loinc.org/downloads/) 下载。

## 六个轴，一个问题

每个 LOINC 术语代表一个问题，而结果就是它的答案。术语由六个部分定义，这些部分连接起来构成其完全限定名称：`Glucose:MCnc:Pt:Ser/Plas:Qn` 即 `2345-7`，表示血清或血浆中的葡萄糖质量浓度。

| 轴 | 含义 | 示例 |
| --- | --- | --- |
| 成分 | 测量或观察的对象 | 葡萄糖、心率 |
| 属性 | 量的类型 | `MCnc`（质量浓度）、`NRat`（速率） |
| 时间 | 观察的时间区间 | `Pt`（时间点）、`24H`（24 小时） |
| 系统 | 标本或被观察的事物 | `Ser/Plas`（血清或血浆）、`Bld`（血液）、`Urine`（尿液） |
| 标尺 | 结果的类型 | `Qn`（定量）、`Ord`（有序）、`Nom`（名义）、`Nar`（叙述） |
| 方法 | 检测方式，仅在影响结果解读时使用（可选） | 试纸条、自动计数 |

## Crate 列表

| Crate | 用途 |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | 一个依赖即可在 Rust 中使用 LOINC®：包含 loinc-core 的全部内容，loinc-fake 和 loinc-cli 通过功能开关启用。 |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust 版 LOINC®：带 mod-10 校验位的 LOINC 代码、六轴术语模型、Loinc.csv 读取器，以及支持搜索的内存术语库。 |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc 命令行：验证代码、计算校验位、搜索和筛选 Loinc.csv，以及生成虚构版本。 |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | 带种子、确定性的虚构 LOINC® 形态数据：用于测试、演示和基准测试的代码、Loinc.csv 表和附属文件。 |

## 快速入门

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

- [API 文档](https://docs.rs/loinc-rust): docs.rs 上的每个类型和函数，均附示例。
- [规范](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): 代码所实现的项目规则：代码、校验位、轴和表格格式。
- [Regenstrief 的 LOINC](https://loinc.org/): LOINC 官方网站：搜索、文档和下载。

## 命令行

安装 `loinc` 命令，即可在 shell 中验证代码并搜索 LOINC 表；也可以生成一个虚构版本，无需下载 LOINC 就能试用全部功能。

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · 代码依据 [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) 许可 · 使用 [SvelteKit](https://svelte.dev) 和 [Lily Design System](https://lilydesignsystem.github.io/) 构建

LOINC® 是 Regenstrief Institute, Inc. 在美国的注册商标。本项目为独立作品：与 Regenstrief Institute 无关联，未获其认可或认证，且不附带任何 LOINC 内容。LOINC 内容的版权 © 归 Regenstrief Institute, Inc. 和 LOINC 委员会所有，可依据 [LOINC 许可证](https://loinc.org/license/)免费获取。
