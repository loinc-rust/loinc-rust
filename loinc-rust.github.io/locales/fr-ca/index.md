# LOINC pour Rust

Analysez, validez et recherchez des codes LOINC en Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) est la norme internationale pour identifier les examens de laboratoire, les observations cliniques et les documents cliniques, afin que les dossiers de santé puissent échanger des résultats avec le même sens. `loinc-rust` analyse et valide les codes LOINC, modélise les six axes de chaque terme, lit la table officielle `Loinc.csv` et la parcourt en mémoire, sans aucune dépendance externe.

Traductions : [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Cette traduction est un brouillon qui n'a pas encore été relu par un locuteur natif. Si elle diffère de la [version anglaise](../en-001/), la version anglaise fait foi.

## Apportez votre propre table LOINC

Ce crate contient **uniquement du code**. Le contenu LOINC est libre d'utilisation, mais il est distribué par Regenstrief Institute sous la [licence LOINC](https://loinc.org/license/) : téléchargez-le depuis [loinc.org](https://loinc.org/downloads/).

## Six axes, une question

Chaque terme LOINC désigne une question ; le résultat en est la réponse. Un terme est défini par six parties, assemblées dans son nom complet : `Glucose:MCnc:Pt:Ser/Plas:Qn` correspond à `2345-7`, la concentration massique de glucose dans le sérum ou le plasma.

| Axe | Signification | Exemples |
| --- | --- | --- |
| Composant | Ce qui est mesuré ou observé | Glucose, fréquence cardiaque |
| Propriété | Le type de grandeur | `MCnc` (concentration massique), `NRat` (taux) |
| Temps | L'intervalle de l'observation | `Pt` (instant donné), `24H` (24 heures) |
| Système | Le prélèvement ou l'objet observé | `Ser/Plas` (sérum ou plasma), `Bld` (sang), `Urine` (urine) |
| Échelle | Le type de résultat | `Qn` (quantitatif), `Ord` (ordinal), `Nom` (nominal), `Nar` (narratif) |
| Méthode | Comment cela a été fait, lorsque c'est pertinent (facultatif) | Bandelette réactive, comptage automatisé |

## Crates

| Crate | Rôle |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® pour Rust en une seule dépendance : tout loinc-core, avec loinc-fake et loinc-cli en fonctionnalités optionnelles. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® pour Rust : codes LOINC avec chiffres de contrôle mod-10, modèle de termes à six axes, lecteur de Loinc.csv et magasin de termes en mémoire avec recherche. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | La ligne de commande loinc : validez des codes, calculez des chiffres de contrôle, recherchez et filtrez dans Loinc.csv, et générez des versions fictives. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Des données fictives, déterministes et initialisées par une graine, en forme de LOINC® : codes, tables Loinc.csv et fichiers annexes pour les tests, les démonstrations et les mesures de performance. |

## Démarrage rapide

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

- [Documentation de l'API](https://docs.rs/loinc-rust): Chaque type et chaque fonction sur docs.rs, avec des exemples.
- [Spécification](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Les règles propres au projet que le code met en œuvre : codes, chiffres de contrôle, axes et format de la table.
- [LOINC chez Regenstrief](https://loinc.org/): Le site officiel de LOINC : recherche, documentation et téléchargements.

## Ligne de commande

Installez la commande `loinc` pour valider des codes et rechercher dans une table LOINC depuis le terminal, ou générez une version fictive pour tout essayer sans télécharger LOINC.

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

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Code sous licence [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Réalisé avec [SvelteKit](https://svelte.dev) et le [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® est une marque déposée de Regenstrief Institute, Inc. aux États-Unis. Ce projet est un travail indépendant : il n'est ni affilié à Regenstrief Institute, ni approuvé ou certifié par celui-ci, et il ne fournit aucun contenu LOINC. Le contenu LOINC est protégé par le droit d'auteur © Regenstrief Institute, Inc. et le comité LOINC, et disponible gratuitement sous la [licence LOINC](https://loinc.org/license/).
