// spec/locales-for-global-sharing-with-svelte, Guard against corruption.
import assert from 'node:assert/strict';
import test from 'node:test';
import { checkCatalogue } from './catalogue.ts';

test('only the two source locales can omit a catalogue, and British overrides may be partial', () => {
	const used = new Set(['Color', 'System']);
	for (const locale of ['en-us', 'en-001'] as const) assert.deepEqual(checkCatalogue(locale, used), []);
	for (const locale of ['en-gb', 'fr-fr'] as const) assert.match(checkCatalogue(locale, used).join(), /missing catalogue/);
	assert.deepEqual(checkCatalogue('en-gb', used, { Color: 'Colour' }), []);
	assert.match(checkCatalogue('fr-fr', used, { Color: 'Couleur' }).join(), /missing translation/);
	assert.match(checkCatalogue('en-gb', used, { Other: 'Other' }).join(), /stale/);
});

test('translators may reorder markup and change labels while keeping every fixed value', () => {
	const source = 'Use `loinc` {list} {list} [here]({english}) [docs](https://docs.rs)';
	const translated = '[docs](https://docs.rs) {list} [ici]({english}) {list} avec `loinc`';
	const check = (value: string) => checkCatalogue('fr-fr', new Set([source]), { [source]: value });
	assert.deepEqual(check(translated), []);
	assert.match(check('   ').join(), /empty/);
	for (const part of ['{list}', '`loinc`', 'https://docs.rs', '[ici]']) {
		assert.match(check(translated.replace(part, '')).join(), /changed/);
	}
	for (const stray of [' `', ' {', ' }']) {
		assert.match(check(translated + stray).join(), /changed/);
	}
});
