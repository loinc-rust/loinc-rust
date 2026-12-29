<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import LocalePicker from '@lilydesignsystem/svelte-locale-picker';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { shareTargets } from '#lib/share-targets.js';
	import { content, REPO_URL, SITE_URL } from '#lib/content.js';
	import { inline } from '#lib/markup.js';
	import { schemaScriptTag } from '#lib/schema.js';
	import {
		DEFAULT_LOCALE,
		isLocale,
		LOCALES,
		LOCALE_LABELS,
		LOCALE_TAGS,
		localeDir,
		localePath
	} from '#lib/locales.js';

	let { data, children } = $props();

	const locale = $derived(data.locale);
	const c = $derived(content(locale));
	const home = $derived(data.root ? '/' : localePath(locale));
	const year = new Date().getFullYear();
	let headerHeight = $state(0);

	// The prerendered HTML already carries the right lang and dir (src/hooks.server.ts);
	// this keeps them right after client-side navigation to another locale.
	$effect(() => {
		document.documentElement.lang = LOCALE_TAGS[locale];
		document.documentElement.dir = localeDir(locale);
	});

	// Each locale is a separate prerendered page, so picking one navigates there.
	function changeLocale(code: string) {
		if (code !== locale && isLocale(code)) goto(localePath(code));
	}

	// LocalePicker writes its raw locale value to `target.lang`; giving it a
	// detached element keeps <html lang> in canonical BCP 47 case (LOCALE_TAGS).
	const pickerTarget =
		typeof document === 'undefined' ? undefined : document.createElement('span');
</script>

<svelte:head>
	<title>{data.title}</title>
	<link rel="icon" href={favicon} />
	<link rel="canonical" href={`${SITE_URL}${home}`} />
	{#each LOCALES as code (code)}
		<link rel="alternate" hreflang={LOCALE_TAGS[code]} href={`${SITE_URL}${localePath(code)}`} />
	{/each}
	<link rel="alternate" hreflang="x-default" href={`${SITE_URL}/`} />
	{@html schemaScriptTag(locale, data.root)}
</svelte:head>

<SkipLink href="#content" label={c.ui.skip} />

<Header label={c.ui.header}>
	<div class="container" bind:clientHeight={headerHeight} style:--header-height="{headerHeight}px">
		<a class="brand" href={home}>
			loinc-rust <small>{c.hero.headline}</small>
		</a>
		<div class="header-right">
			<NavigationMenu label={c.ui.nav}>
				<a href="#axes-heading">{c.nav.axes}</a>
				<a href="#crates-heading">{c.nav.crates}</a>
				<a href="#quick-start-heading">{c.nav.quickStart}</a>
				<a href="#cli-heading">{c.nav.cli}</a>
				<a href="https://docs.rs/loinc-rust">{c.nav.docs}</a>
				<a href={REPO_URL}>GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<LocalePicker
					label={c.ui.language}
					locales={[...LOCALES]}
					value={locale}
					defaultValue={DEFAULT_LOCALE}
					localeLabels={LOCALE_LABELS}
					target={pickerTarget}
					applyDir={false}
					onChange={changeLocale}
				/>
				<ThemePicker
					label={c.ui.theme}
					themesUrl="/themes"
					themes={['light', 'dark']}
					themeLabels={c.ui.themes}
					systemLabel={c.ui.system}
					detectFromSystem
					storageKey="loinc-rust-theme"
				/>
				<TextSizePicker
					label={c.ui.textSize}
					sizes={['small', 'medium', 'large', 'x-large']}
					sizeLabels={c.ui.sizes}
					storageKey="loinc-rust-text-size"
				/>
				<SharePicker
					label={c.ui.share}
					url={page.url.href}
					title={data.title}
					targets={shareTargets}
					copyLabel={c.ui.copy}
					copiedLabel={c.ui.copied}
					copyFailedLabel={c.ui.copyFailed}
				/>
			</div>
		</div>
	</div>
</Header>

{@render children()}

<Footer label={c.ui.footer}>
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/loinc-rust">loinc-rust</a>
			· {@html inline(c.footer.credits)}
		</p>
		<p>{@html inline(c.footer.trademark)}</p>
	</div>
</Footer>
