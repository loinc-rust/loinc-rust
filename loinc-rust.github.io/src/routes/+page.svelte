<script lang="ts">
	// The bare site root shows the default locale, so the plain URL works without a redirect.
	import Home from '#lib/Home.svelte';
	import { DEFAULT_LOCALE } from '#lib/locales.js';
</script>

<Home locale={DEFAULT_LOCALE} />
