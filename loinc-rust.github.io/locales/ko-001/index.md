# Rust용 LOINC

Rust에서 LOINC 코드를 파싱, 검증, 검색합니다.

[LOINC](https://loinc.org/)(Logical Observation Identifiers Names and Codes)는 검사실 검사, 임상 관찰, 임상 문서를 식별하기 위한 국제 표준으로, 건강 기록이 같은 의미로 결과를 교환할 수 있게 합니다. `loinc-rust`는 LOINC 코드를 파싱하고 검증하며, 각 용어의 여섯 가지 축을 모델링하고, 공식 `Loinc.csv` 표를 읽어 메모리에서 검색합니다. 외부 의존성이 전혀 없습니다.

번역: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> 이 번역은 모국어 화자의 검토를 아직 받지 않은 초안입니다. [영어판](../en-001/)과 다를 경우 영어판이 정확합니다.

## LOINC 표는 직접 준비하세요

이 크레이트에는 **코드만** 들어 있습니다. LOINC 콘텐츠는 무료로 사용할 수 있지만 Regenstrief Institute가 [LOINC 라이선스](https://loinc.org/license/)에 따라 배포합니다. [loinc.org](https://loinc.org/downloads/)에서 내려받으세요.

## 여섯 가지 축, 하나의 질문

각 LOINC 용어는 하나의 질문을 나타내며, 결과는 그 답입니다. 용어는 여섯 부분으로 정의되고, 이를 이어 붙인 것이 완전 지정 이름입니다. `Glucose:MCnc:Pt:Ser/Plas:Qn`은 `2345-7`로, 혈청 또는 혈장의 포도당 질량 농도입니다.

| 축 | 의미 | 예 |
| --- | --- | --- |
| 성분 | 측정하거나 관찰하는 대상 | 포도당, 심박수 |
| 속성 | 양의 종류 | `MCnc`(질량 농도), `NRat`(비율) |
| 시간 | 관찰의 시간 간격 | `Pt`(시점), `24H`(24시간) |
| 계 | 검체 또는 관찰 대상 | `Ser/Plas`(혈청 또는 혈장), `Bld`(혈액), `Urine`(소변) |
| 척도 | 결과의 유형 | `Qn`(정량), `Ord`(순서), `Nom`(명목), `Nar`(서술) |
| 방법 | 수행 방법, 중요한 경우에만(선택) | 시험지, 자동 계수 |

## 크레이트

| 크레이트 | 용도 |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | 의존성 하나로 쓰는 Rust용 LOINC®: loinc-core의 모든 것을 담고, loinc-fake와 loinc-cli는 기능 플래그로 켭니다. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | Rust용 LOINC®: mod-10 검사 숫자가 있는 LOINC 코드, 여섯 축 용어 모델, Loinc.csv 리더, 검색을 지원하는 메모리 내 용어 저장소. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | loinc 명령줄: 코드 검증, 검사 숫자 계산, Loinc.csv 검색 및 필터링, 가상 릴리스 생성. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | 시드 기반의 결정적인 가상 LOINC® 형식 데이터: 테스트, 데모, 벤치마크를 위한 코드, Loinc.csv 테이블, 부속 파일. |

## 빠른 시작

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

- [API 문서](https://docs.rs/loinc-rust): docs.rs의 모든 타입과 함수를 예제와 함께 제공합니다.
- [명세](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): 코드가 구현하는 프로젝트 고유 규칙: 코드, 검사 숫자, 축, 표 형식.
- [Regenstrief의 LOINC](https://loinc.org/): 공식 LOINC 사이트: 검색, 문서, 다운로드.

## 명령줄

`loinc` 명령을 설치하면 셸에서 코드를 검증하고 LOINC 테이블을 검색할 수 있으며, 가상 릴리스를 생성해 LOINC를 내려받지 않고도 모든 기능을 시험해 볼 수 있습니다.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · 코드 라이선스 [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · [SvelteKit](https://svelte.dev) 및 [Lily Design System](https://lilydesignsystem.github.io/)으로 제작

LOINC®는 Regenstrief Institute, Inc.의 미국 등록 상표입니다. 이 프로젝트는 독립적인 작업물로, Regenstrief Institute와 제휴하거나 승인 또는 인증을 받지 않았으며 LOINC 콘텐츠를 포함하지 않습니다. LOINC 콘텐츠의 저작권은 © Regenstrief Institute, Inc.와 LOINC 위원회에 있으며, [LOINC 라이선스](https://loinc.org/license/)에 따라 무료로 이용할 수 있습니다.
