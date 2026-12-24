<script lang="ts">
	// The home page in one locale. The bare root and every /<locale>/ page render this.
	import {
		Hero,
		HeroHeadline,
		ActionLink,
		Card,
		CodeBlock,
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
	import { CLI_EXAMPLE, CLI_INSTALL, content, INSTALL, QUICK_START, REPO_URL } from './content.ts';
	import { localePath, LOCALE_TAGS, type Locale } from './locales.ts';
	import { fill, inline } from './markup.ts';

	let { locale }: { locale: Locale } = $props();
	const c = $derived(content(locale));
	const translations = $derived(
		fill(c.hero.translations, {
			list: c.hero.worldLocales
				.map(({ code, name }) => `[${name}](${localePath(code)})`)
				.join(c.hero.separator)
		})
	);
</script>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="loinc-rust">
				{#snippet media()}
					<TagGroup label={c.hero.tagsLabel}>
						{#each c.hero.tags as tag (tag.label)}
							<Tag label={tag.label}>{tag.value}</Tag>
						{/each}
					</TagGroup>
				{/snippet}
				<h1>{c.hero.headline}</h1>
				<p class="hero-subheadline">{c.hero.subheadline}</p>
				<p>{@html inline(c.hero.intro)}</p>
				<p class="hero-translations">{@html inline(translations)}</p>
				<div class="cta-row">
					<ActionLink href="https://crates.io/crates/loinc-rust">crates.io</ActionLink>
					<ActionLink class="secondary" href="https://docs.rs/loinc-rust">{c.hero.apiDocs}</ActionLink>
					<ActionLink class="secondary" href={REPO_URL}>GitHub</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	{#if c.draftNotice}
		<section class="draft-notice">
			<div class="container">
				<Alert type="warning" role="status" live="off">
					<p>{@html inline(c.draftNotice, { english: localePath('en-001') })}</p>
				</Alert>
			</div>
		</section>
	{/if}

	<section aria-labelledby="license-note-heading">
		<div class="container">
			<h2 id="license-note-heading" class="visually-hidden">{c.license.hiddenHeading}</h2>
			<Alert type="info" heading={c.license.heading} role="status" live="off">
				<p>{@html inline(c.license.body)}</p>
			</Alert>
		</div>
	</section>

	<section aria-labelledby="axes-heading">
		<div class="container">
			<h2 id="axes-heading">{c.axes.heading}</h2>
			<p>{@html inline(c.axes.intro)}</p>
			<div class="table-scroll">
				<DataTable label={c.axes.tableLabel}>
					<DataTableHead>
						<DataTableRow>
							{#each c.axes.columns as column (column)}
								<DataTableTH scope="col">{column}</DataTableTH>
							{/each}
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each c.axes.rows as [axis, meaning, examples] (axis)}
							<DataTableRow>
								<DataTableTD><strong>{axis}</strong></DataTableTD>
								<DataTableTD>{meaning}</DataTableTD>
								<DataTableTD>{@html inline(examples)}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="crates-heading">
		<div class="container">
			<h2 id="crates-heading">{c.crates.heading}</h2>
			<div class="table-scroll">
				<DataTable label={c.crates.tableLabel}>
					<DataTableHead>
						<DataTableRow>
							{#each c.crates.columns as column (column)}
								<DataTableTH scope="col">{column}</DataTableTH>
							{/each}
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each c.crates.rows as crate (crate.name)}
							<DataTableRow>
								<DataTableTD>
									<a href={`https://crates.io/crates/${crate.name}`}><code dir="ltr">{crate.name}</code></a>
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
			<h2 id="quick-start-heading">{c.quickStart.heading}</h2>
			<!-- tabindex: long lines scroll, and the keyboard needs focus to scroll them.
			     aria-labelledby: "Install command" labels two blocks, so add the heading. -->
			<CodeBlock id="quick-start-install" dir="ltr" tabindex={0} label={c.quickStart.installLabel} aria-labelledby="quick-start-heading quick-start-install"><code>{INSTALL}</code></CodeBlock>
			<CodeBlock dir="ltr" tabindex={0} label={c.quickStart.exampleLabel}><code>{QUICK_START}</code></CodeBlock>
			<Separator label={c.quickStart.end} />
			<div class="card-grid">
				{#each c.quickStart.cards as card (card.href)}
					<Card heading={card.heading} headingLevel={3} href={card.href}>
						<p>{card.body}</p>
					</Card>
				{/each}
			</div>
		</div>
	</section>

	<section aria-labelledby="cli-heading">
		<div class="container">
			<h2 id="cli-heading">{c.cli.heading}</h2>
			<p>{@html inline(c.cli.intro)}</p>
			<CodeBlock id="cli-install" dir="ltr" tabindex={0} label={c.cli.installLabel} aria-labelledby="cli-heading cli-install"><code>{CLI_INSTALL}</code></CodeBlock>
			<CodeBlock dir="ltr" tabindex={0} label={c.cli.exampleLabel}><code>{CLI_EXAMPLE}</code></CodeBlock>
		</div>
	</section>
</main>

<!-- The locale is also on <html lang>; this keeps it right after client-side navigation between locales. -->
<svelte:head>
	<meta name="description" content={c.description} />
	<meta property="og:locale" content={LOCALE_TAGS[locale].replace('-', '_')} />
</svelte:head>
