# LOINC para Rust

Analiza, valida y busca códigos LOINC en Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) es el estándar internacional para identificar pruebas de laboratorio, observaciones clínicas y documentos clínicos, de modo que los registros de salud puedan intercambiar resultados con el mismo significado. `loinc-rust` analiza y valida códigos LOINC, modela los seis ejes de cada término, lee la tabla oficial `Loinc.csv` y la busca en memoria, sin dependencias externas.

Traducciones: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Esta traducción es un borrador que aún no ha revisado un hablante nativo. Si difiere de la [versión en inglés](../en-001/), la versión en inglés es la correcta.

## Aporta tu propia tabla LOINC

Este crate contiene **solo código**. El contenido de LOINC es de uso gratuito, pero Regenstrief Institute lo distribuye bajo la [Licencia LOINC](https://loinc.org/license/): descárgalo desde [loinc.org](https://loinc.org/downloads/).

## Seis ejes, una pregunta

Cada término LOINC nombra una pregunta; el resultado es su respuesta. Un término se define con seis partes, unidas en su nombre completamente especificado: `Glucose:MCnc:Pt:Ser/Plas:Qn` es `2345-7`, la concentración de masa de glucosa en suero o plasma.

| Eje | Significado | Ejemplos |
| --- | --- | --- |
| Componente | Lo que se mide u observa | Glucosa, frecuencia cardíaca |
| Propiedad | El tipo de magnitud | `MCnc` (concentración de masa), `NRat` (tasa) |
| Tiempo | El intervalo de la observación | `Pt` (punto en el tiempo), `24H` (24 horas) |
| Sistema | La muestra o cosa observada | `Ser/Plas` (suero o plasma), `Bld` (sangre), `Urine` (orina) |
| Escala | El tipo de resultado | `Qn` (cuantitativo), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrativo) |
| Método | Cómo se realizó, cuando eso importa (opcional) | Tira reactiva, recuento automatizado |

## Crates

| Crate | Propósito |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® para Rust en una sola dependencia: todo lo de loinc-core, con loinc-fake y loinc-cli como características opcionales. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® para Rust: códigos LOINC con dígitos verificadores mod-10, el modelo de términos de seis ejes, un lector de Loinc.csv y un almacén de términos en memoria con búsqueda. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | La línea de comandos loinc: valida códigos, calcula dígitos de control, busca y filtra en Loinc.csv, y genera versiones ficticias. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Datos ficticios, deterministas y con semilla, con forma de LOINC®: códigos, tablas Loinc.csv y archivos complementarios para pruebas, demostraciones y mediciones de rendimiento. |

## Inicio rápido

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

- [Documentación de la API](https://docs.rs/loinc-rust): Cada tipo y función en docs.rs, con ejemplos.
- [Especificación](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Las reglas del proyecto que implementa el código: códigos, dígitos verificadores, ejes y el formato de la tabla.
- [LOINC en Regenstrief](https://loinc.org/): El sitio oficial de LOINC: búsqueda, documentación y descargas.

## Línea de comandos

Instala el comando `loinc` para validar códigos y buscar en una tabla LOINC desde la terminal, o genera una versión ficticia para probarlo todo sin descargar LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Código con licencia [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Creado con [SvelteKit](https://svelte.dev) y el [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® es una marca registrada de Regenstrief Institute, Inc. en Estados Unidos. Este proyecto es una obra independiente: no está afiliado a Regenstrief Institute, ni cuenta con su respaldo o certificación, y no incluye contenido de LOINC. El contenido de LOINC tiene copyright © Regenstrief Institute, Inc. y el Comité LOINC, y está disponible sin costo bajo la [Licencia LOINC](https://loinc.org/license/).
