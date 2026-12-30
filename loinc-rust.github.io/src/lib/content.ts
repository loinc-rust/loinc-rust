// Every string the site shows, in its American English source form, passed
// through the locale's translator. The Svelte pages render this, and
// scripts/locales.ts writes each locale's index.md from it, so the page and
// the Markdown cannot drift apart. Strings may use the inline markup of
// src/lib/markup.ts.
import { crates } from './crates.ts';
import {
	isTranslated,
	listSeparator,
	localeDir,
	translator,
	WORLD_LOCALES,
	type Locale
} from './locales.ts';

export const SITE_URL = 'https://loinc-rust.github.io';
export const REPO_URL = 'https://github.com/loinc-rust/loinc-rust';

/**
 * The home page's locale peer id: the same in every locale, so it is how the
 * project finds "this page, in locale X" (spec/locales-for-global-sharing-with-svelte).
 */
export const LOCALE_PEER_ID = '7c85046df69445e094db79e9c28b2806';

export const INSTALL = 'cargo add loinc-rust';

export const CLI_INSTALL = `cargo install loinc-cli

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
scoop install loinc-rust/loinc`;

/** Shell commands, so not translated. */
export const CLI_EXAMPLE = `# No data needed
loinc code 8480-6 LP14082-9
loinc check-digit 8480 --prefix LP

# Generate a fictional release, then query it
loinc fake release ./fake --terms 2000 --seed 7
loinc stats ./fake
loinc search ./fake glucose serum
loinc filter ./fake --system Urine --format tsv`;

/** Rust source, so not translated. */
export const QUICK_START = `use loinc_rust::prelude::*;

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
// 2345-7 Glucose:MCnc:Pt:Ser/Plas:Qn`;

/** The site's text for `locale`. `t` is replaceable so scripts/locales.ts can record which strings are used. */
export function content(locale: Locale, t: (text: string) => string = translator(locale)) {
	const tagline = t('LOINC for Rust');
	return {
		locale,
		dir: localeDir(locale),
		title: `loinc-rust — ${tagline}`,
		description: t(
			'A Rust crate for LOINC: parse and validate LOINC codes with the mod-10 check digit, model the six axes, read Loinc.csv, and search terms in memory, with zero external dependencies.'
		),
		ui: {
			skip: t('Skip to content'),
			header: t('Site header'),
			footer: t('Site footer'),
			nav: t('Primary'),
			language: t('Language'),
			theme: t('Color theme'),
			themes: { light: t('Light'), dark: t('Dark') },
			system: t('Match system'),
			textSize: t('Text size'),
			sizes: { small: t('Small'), medium: t('Medium'), large: t('Large'), 'x-large': t('Extra large') },
			share: t('Share this page'),
			copy: t('Copy link'),
			copied: t('Link copied'),
			copyFailed: t("Couldn't copy link")
		},
		nav: {
			axes: t('Six axes'),
			crates: t('Crates'),
			quickStart: t('Quick start'),
			cli: t('Command line'),
			docs: t('Docs')
		},
		hero: {
			headline: tagline,
			subheadline: t('Parse, validate, and search LOINC codes in Rust.'),
			intro: t(
				"[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) is the international standard for identifying laboratory tests, clinical observations, and clinical documents, so that health records can exchange results with the same meaning. `loinc-rust` parses and validates LOINC codes, models each term's six axes, reads the official `Loinc.csv` table, and searches it in memory, with zero external dependencies."
			),
			tagsLabel: t('Project tags'),
			tags: [
				{ label: t('Language'), value: 'Rust' },
				{ label: t('Domain'), value: t('Healthcare terminology') },
				{ label: t('License'), value: t('MIT or Apache-2.0') }
			],
			apiDocs: t('API docs'),
			/** Fill {list} with the world locales' names, joined by `separator`. */
			translations: t('Translations: {list}'),
			separator: listSeparator(locale),
			worldLocales: WORLD_LOCALES
		},
		/** Shown on translated pages; fill {english} with the English page's URL. */
		draftNotice: isTranslated(locale)
			? t(
					'This translation is a draft that a first-language speaker has not yet reviewed. If it differs from the [English version]({english}), the English version is correct.'
				)
			: null,
		license: {
			hiddenHeading: t('License note'),
			heading: t('Bring your own LOINC table'),
			body: t(
				'This crate contains **code only**. LOINC content is free to use but is distributed by Regenstrief Institute under the [LOINC License](https://loinc.org/license/): download it from [loinc.org](https://loinc.org/downloads/).'
			)
		},
		axes: {
			heading: t('Six axes, one question'),
			intro: t(
				'Each LOINC term names one question; the result is its answer. A term is defined by six parts, joined into its fully specified name: `Glucose:MCnc:Pt:Ser/Plas:Qn` is `2345-7`, glucose mass concentration in serum or plasma.'
			),
			tableLabel: t('The six LOINC axes'),
			columns: [t('Axis'), t('Meaning'), t('Examples')],
			rows: [
				[t('Component'), t('What is measured or observed'), t('Glucose, heart rate')],
				[t('Property'), t('The kind of quantity'), t('`MCnc` (mass concentration), `NRat` (rate)')],
				[t('Time'), t('The interval of the observation'), t('`Pt` (point in time), `24H` (24 hours)')],
				[
					t('System'),
					t('The specimen or thing observed'),
					t('`Ser/Plas` (serum or plasma), `Bld` (blood), `Urine` (urine)')
				],
				[
					t('Scale'),
					t('The type of result'),
					t('`Qn` (quantitative), `Ord` (ordinal), `Nom` (nominal), `Nar` (narrative)')
				],
				[t('Method'), t('How it was done, when that matters (optional)'), t('Test strip, automated count')]
			]
		},
		crates: {
			heading: t('Crates'),
			tableLabel: t('Crates in the loinc-rust workspace'),
			columns: [t('Crate'), t('Purpose')],
			rows: crates.map((crate) => ({ name: crate.name, purpose: t(crate.purpose) }))
		},
		quickStart: {
			heading: t('Quick start'),
			installLabel: t('Install command'),
			exampleLabel: t('Rust quick start example'),
			end: t('End of quick start'),
			cards: [
				{
					heading: t('API documentation'),
					href: 'https://docs.rs/loinc-rust',
					body: t('Every type and function on docs.rs, with examples.')
				},
				{
					heading: t('Specification'),
					href: `${REPO_URL}/blob/main/spec/README.md`,
					body: t('The project-local rules the code implements: codes, check digits, axes, and the table format.')
				},
				{
					heading: t('LOINC at Regenstrief'),
					href: 'https://loinc.org/',
					body: t('The official LOINC site: search, documentation, and downloads.')
				}
			]
		},
		cli: {
			heading: t('Command line'),
			intro: t(
				'Install the `loinc` command to validate codes and search a LOINC table from the shell, or generate a fictional release to try everything without a LOINC download.'
			),
			installLabel: t('Install command'),
			exampleLabel: t('Command-line example')
		},
		footer: {
			credits: t(
				'Code licensed [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Built with [SvelteKit](https://svelte.dev) and the [Lily Design System](https://lilydesignsystem.github.io/)'
			),
			trademark: t(
				'LOINC® is a registered United States trademark of Regenstrief Institute, Inc. This project is an independent work: it is not affiliated with, endorsed by, or certified by Regenstrief Institute, and it ships no LOINC content. LOINC content is copyright © Regenstrief Institute, Inc. and the LOINC Committee, available at no cost under the [LOINC License](https://loinc.org/license/).'
			)
		}
	};
}

export type Content = ReturnType<typeof content>;
