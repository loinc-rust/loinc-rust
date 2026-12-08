<script lang="ts">
	import Home from '#lib/Home.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Home locale={data.locale} />
