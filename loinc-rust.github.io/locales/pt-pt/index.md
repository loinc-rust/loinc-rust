# LOINC para Rust

Analise, valide e pesquise códigos LOINC em Rust.

O [LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) é o padrão internacional para identificar exames laboratoriais, observações clínicas e documentos clínicos, para que os prontuários de saúde troquem resultados com o mesmo significado. O `loinc-rust` analisa e valida códigos LOINC, modela os seis eixos de cada termo, lê a tabela oficial `Loinc.csv` e a pesquisa na memória, sem nenhuma dependência externa.

Traduções: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Esta tradução é um rascunho que ainda não foi revisado por um falante nativo. Se diferir da [versão em inglês](../en-001/), a versão em inglês é a correta.

## Traga a sua própria tabela LOINC

Este crate contém **apenas código**. O conteúdo do LOINC é de uso gratuito, mas é distribuído pelo Regenstrief Institute sob a [Licença LOINC](https://loinc.org/license/): descarregue-o em [loinc.org](https://loinc.org/downloads/).

## Seis eixos, uma pergunta

Cada termo LOINC nomeia uma pergunta; o resultado é a resposta. Um termo é definido por seis partes, unidas em seu nome totalmente especificado: `Glucose:MCnc:Pt:Ser/Plas:Qn` é `2345-7`, concentração em massa de glicose no soro ou plasma.

| Eixo | Significado | Exemplos |
| --- | --- | --- |
| Componente | O que é medido ou observado | Glicose, frequência cardíaca |
| Propriedade | O tipo de grandeza | `MCnc` (concentração em massa), `NRat` (taxa) |
| Tempo | O intervalo da observação | `Pt` (ponto no tempo), `24H` (24 horas) |
| Sistema | A amostra ou o objeto observado | `Ser/Plas` (soro ou plasma), `Bld` (sangue), `Urine` (urina) |
| Escala | O tipo de resultado | `Qn` (quantitativo), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrativo) |
| Método | Como foi feito, quando isso importa (opcional) | Tira-teste, contagem automática |

## Crates

| Crate | Finalidade |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® para Rust numa única dependência: tudo do loinc-core, com loinc-fake e loinc-cli como funcionalidades opcionais. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® para Rust: códigos LOINC com dígitos verificadores mod-10, o modelo de termos de seis eixos, um leitor de Loinc.csv e um repositório de termos em memória com pesquisa. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | A linha de comandos loinc: valide códigos, calcule dígitos de controlo, pesquise e filtre o Loinc.csv e gere versões fictícias. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Dados fictícios, determinísticos e com semente, no formato LOINC®: códigos, tabelas Loinc.csv e ficheiros complementares para testes, demonstrações e benchmarks. |

## Início rápido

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

- [Documentação da API](https://docs.rs/loinc-rust): Todos os tipos e funções no docs.rs, com exemplos.
- [Especificação](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): As regras do projeto que o código implementa: códigos, dígitos verificadores, eixos e o formato da tabela.
- [LOINC no Regenstrief](https://loinc.org/): O sítio oficial do LOINC: pesquisa, documentação e transferências.

## Linha de comandos

Instale o comando `loinc` para validar códigos e pesquisar uma tabela LOINC no terminal, ou gere uma versão fictícia para experimentar tudo sem descarregar o LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Código licenciado sob [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Feito com [SvelteKit](https://svelte.dev) e o [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® é uma marca registrada nos Estados Unidos do Regenstrief Institute, Inc. Este projeto é um trabalho independente: não é afiliado, endossado nem certificado pelo Regenstrief Institute e não inclui nenhum conteúdo LOINC. Os direitos de autor do conteúdo LOINC © pertencem ao Regenstrief Institute, Inc. e ao LOINC Committee, disponível sem custos sob a [Licença LOINC](https://loinc.org/license/).
