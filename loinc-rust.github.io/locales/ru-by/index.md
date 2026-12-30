# LOINC для Rust

Разбирайте, проверяйте и ищите коды LOINC на Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) — международный стандарт для обозначения лабораторных исследований, клинических наблюдений и клинических документов, позволяющий медицинским записям обмениваться результатами с одинаковым смыслом. `loinc-rust` разбирает и проверяет коды LOINC, моделирует шесть осей каждого термина, читает официальную таблицу `Loinc.csv` и выполняет поиск по ней в памяти, без внешних зависимостей.

Переводы: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Этот перевод — черновик, который ещё не проверил носитель языка. Если он расходится с [английской версией](../en-001/), верна английская версия.

## Используйте собственную таблицу LOINC

Этот крейт содержит **только код**. Содержимое LOINC можно использовать бесплатно, но Regenstrief Institute распространяет его по [лицензии LOINC](https://loinc.org/license/): скачайте его на [loinc.org](https://loinc.org/downloads/).

## Шесть осей, один вопрос

Каждый термин LOINC задаёт один вопрос, а результат — ответ на него. Термин определяется шестью частями, из которых складывается его полное наименование: `Glucose:MCnc:Pt:Ser/Plas:Qn` — это `2345-7`, массовая концентрация глюкозы в сыворотке или плазме.

| Ось | Значение | Примеры |
| --- | --- | --- |
| Компонент | Что измеряется или наблюдается | Глюкоза, частота сердечных сокращений |
| Свойство | Вид величины | `MCnc` (массовая концентрация), `NRat` (скорость) |
| Время | Интервал наблюдения | `Pt` (момент времени), `24H` (24 часа) |
| Система | Образец или наблюдаемый объект | `Ser/Plas` (сыворотка или плазма), `Bld` (кровь), `Urine` (моча) |
| Шкала | Тип результата | `Qn` (количественный), `Ord` (порядковый), `Nom` (номинальный), `Nar` (описательный) |
| Метод | Как это было выполнено, если это важно (необязательно) | Тест-полоска, автоматический подсчёт |

## Крейты

| Крейт | Назначение |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® для Rust одной зависимостью: всё из loinc-core, а loinc-fake и loinc-cli подключаются через features. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® для Rust: коды LOINC с контрольными цифрами mod-10, модель терминов с шестью осями, чтение Loinc.csv и хранилище терминов в памяти с поиском. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Командная строка loinc: проверка кодов, вычисление контрольных цифр, поиск и фильтрация по Loinc.csv и создание вымышленных выпусков. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Вымышленные детерминированные данные в форме LOINC® с заданным зерном: коды, таблицы Loinc.csv и вспомогательные файлы для тестов, демонстраций и бенчмарков. |

## Быстрый старт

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

- [Документация API](https://docs.rs/loinc-rust): Каждый тип и функция на docs.rs, с примерами.
- [Спецификация](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Правила проекта, которые реализует код: коды, контрольные цифры, оси и формат таблицы.
- [LOINC на сайте Regenstrief](https://loinc.org/): Официальный сайт LOINC: поиск, документация и загрузки.

## Командная строка

Установите команду `loinc`, чтобы проверять коды и искать по таблице LOINC из оболочки, или создайте вымышленный выпуск, чтобы попробовать всё без загрузки LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Код под лицензией [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Создано с помощью [SvelteKit](https://svelte.dev) и [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® — зарегистрированный в США товарный знак Regenstrief Institute, Inc. Этот проект — независимая работа: он не связан с Regenstrief Institute, не одобрен и не сертифицирован им и не содержит материалов LOINC. Авторские права на содержимое LOINC © принадлежат Regenstrief Institute, Inc. и комитету LOINC; оно доступно бесплатно по [лицензии LOINC](https://loinc.org/license/).
