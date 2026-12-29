// spec/locales-for-global-sharing-with-svelte, Localized metadata.
import assert from 'node:assert/strict';
import test from 'node:test';
import { content, SITE_URL } from '../src/lib/content.ts';
import { DEFAULT_LOCALE, LOCALES, LOCALE_TAGS, localePath } from '../src/lib/locales.ts';
import { plain } from '../src/lib/markup.ts';
import { schemaScriptTag } from '../src/lib/schema.ts';

test('structured data matches the localized page and its crate table', () => {
	for (const route of [null, ...LOCALES]) {
		const locale = route ?? DEFAULT_LOCALE;
		const path = route ? localePath(route) : '/';
		const c = content(locale);
		const tag = schemaScriptTag(locale, route === null);
		const json = tag.match(/^<script type="application\/ld\+json">([^<]+)<\/script>$/);
		assert.ok(json, path);
		const graph: Record<string, unknown>[] = JSON.parse(json[1])['@graph'];
		const page = graph.find((entry) => entry['@id'] === SITE_URL + path + '#webpage');
		assert.ok(page, path);
		assert.equal(page.inLanguage, LOCALE_TAGS[locale], path);
		assert.equal(page.name, c.title, path);
		assert.equal(page.description, c.description, path);
		assert.equal(page.url, SITE_URL + path, path);
		const software = graph.find((entry) => entry['@type'] === 'SoftwareSourceCode');
		assert.ok(software, path);
		const row = c.crates.rows.find((row) => row.name === software.name);
		assert.ok(row, path);
		assert.equal(software.description, plain(row.purpose), path);
	}
});
