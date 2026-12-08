<script lang="ts">
	import {
		Hero,
		HeroHeadline,
		ActionLink,
		Card,
		Tag,
		TagGroup,
		Alert,
		Separator,
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { page } from '$app/state';
	import { crates } from '#lib/crates.js';

	const install = 'cargo add loinc-rust';

	const quickStart = `use loinc_rust::prelude::*;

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

	const axes = [
		['Component', 'What is measured or observed', 'Glucose, Heart rate'],
		['Property', 'The kind of quantity', 'MCnc (mass concentration), NRat (rate)'],
		['Time', 'The interval of the observation', 'Pt (point in time), 24H'],
		['System', 'The specimen or thing observed', 'Ser/Plas, Bld, Urine'],
		['Scale', 'The type of result', 'Qn, Ord, Nom, Nar, Doc'],
		['Method', 'How it was done, when that matters (optional)', 'Test strip, Automated count']
	];
</script>

<svelte:head>
	<title>{page.data.title}</title>
	<meta
		name="description"
		content="A Rust crate for LOINC: parse and validate LOINC codes with the mod-10 check digit, model the six axes, read Loinc.csv, and search terms in memory — zero external dependencies."
	/>
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="loinc-rust">
				{#snippet media()}
					<TagGroup label="Project tags">
						<Tag label="Language">Rust</Tag>
						<Tag label="Domain">Healthcare terminology</Tag>
						<Tag label="License">MIT or Apache-2.0</Tag>
					</TagGroup>
				{/snippet}
				<h1>LOINC for Rust</h1>
				<p>
					<a href="https://loinc.org/">LOINC</a> (Logical Observation Identifiers Names and Codes) is
					the international standard for identifying laboratory tests, clinical observations, and
					clinical documents, so that health records can exchange results with the same meaning.
					<code>loinc-rust</code> parses and validates LOINC codes, models each term's six axes, reads
					the official <code>Loinc.csv</code> table, and searches it in memory, with zero external
					dependencies.
				</p>
				<div class="cta-row">
					<ActionLink href="https://crates.io/crates/loinc-rust">crates.io</ActionLink>
					<ActionLink class="secondary" href="https://docs.rs/loinc-rust">API docs</ActionLink>
					<ActionLink class="secondary" href="https://github.com/loinc-rust/loinc-rust">GitHub</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="license-note-heading">
		<div class="container">
			<h2 id="license-note-heading" class="visually-hidden">License note</h2>
			<Alert type="info" heading="Bring your own LOINC table">
				<p>
					This crate contains <strong>code only</strong>. LOINC content is free to use but is
					distributed by Regenstrief Institute under the
					<a href="https://loinc.org/license/">LOINC license</a>: download it from
					<a href="https://loinc.org/downloads/">loinc.org</a>.
				</p>
			</Alert>
		</div>
	</section>

	<section aria-labelledby="axes-heading">
		<div class="container">
			<h2 id="axes-heading">Six axes, one question</h2>
			<p>
				Each LOINC term names one question; the result is its answer. A term is defined by six parts,
				joined into its fully specified name: <code>Glucose:MCnc:Pt:Ser/Plas:Qn</code> is
				<code>2345-7</code>, glucose mass concentration in serum or plasma.
			</p>
			<div class="table-scroll">
				<DataTable label="The six LOINC axes">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Axis</DataTableTH>
							<DataTableTH scope="col">Meaning</DataTableTH>
							<DataTableTH scope="col">Examples</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each axes as [axis, meaning, examples] (axis)}
							<DataTableRow>
								<DataTableTD><strong>{axis}</strong></DataTableTD>
								<DataTableTD>{meaning}</DataTableTD>
								<DataTableTD>{examples}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="crates-heading">
		<div class="container">
			<h2 id="crates-heading">Crates</h2>
			<div class="table-scroll">
				<DataTable label="Crates in the loinc-rust workspace">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Crate</DataTableTH>
							<DataTableTH scope="col">Purpose</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each crates as crate (crate.name)}
							<DataTableRow>
								<DataTableTD>
									<a href={`https://crates.io/crates/${crate.name}`}>
										<code>{crate.name}</code>
									</a>
								</DataTableTD>
								<DataTableTD>{crate.purpose}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="quick-start-heading">
		<div class="container">
			<h2 id="quick-start-heading">Quick start</h2>
			<pre class="code-block" role="region" aria-label="Install command"><code>{install}</code></pre>
			<!-- Not Lily's CodeBlock: 0.13 renders its own <pre> with an indent inside it. -->
			<pre class="code-block" role="region" aria-label="Rust quick start example"><code>{quickStart}</code></pre>
			<Separator label="End of quick start" />
			<div class="card-grid">
				<Card heading="API documentation" headingLevel={3} href="https://docs.rs/loinc-rust">
					<p>Every type and function on docs.rs, with examples.</p>
				</Card>
				<Card heading="Specification" headingLevel={3} href="https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md">
					<p>The project-local rules the code implements: codes, check digits, axes, and the table format.</p>
				</Card>
				<Card heading="LOINC at Regenstrief" headingLevel={3} href="https://loinc.org/">
					<p>The official LOINC site: search, documentation, and downloads.</p>
				</Card>
			</div>
		</div>
	</section>
</main>

<style>
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
