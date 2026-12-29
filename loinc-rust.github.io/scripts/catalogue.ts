import { isDeepStrictEqual } from 'node:util';
import type { Locale } from '../src/lib/locales.ts';

// Match the inline syntax in src/lib/markup.ts. Sorting permits a different
// sentence order while preserving the number of uses of each value.
function fixedParts(text: string) {
	return {
		placeholders: (text.match(/\{\w+\}/g) ?? []).sort(),
		code: (text.match(/`[^`]+`/g) ?? []).sort(),
		links: Array.from(text.matchAll(/\[[^\]]+\]\(([^)\s]+)\)/g), (match) => match[1]).sort(),
		backticks: (text.match(/`/g) ?? []).length,
		openBraces: (text.match(/\{/g) ?? []).length,
		closeBraces: (text.match(/\}/g) ?? []).length
	};
}

export function checkCatalogue(locale: Locale, used: Set<string>, catalogue?: Record<string, string>): string[] {
	if (!catalogue) return locale === 'en-us' || locale === 'en-001' ? [] : [`${locale}: missing catalogue`];

	const problems: string[] = [];
	// en-gb overrides only the strings whose spelling differs.
	if (locale !== 'en-gb') {
		for (const text of used) {
			if (!Object.hasOwn(catalogue, text)) problems.push(`${locale}: missing translation: ${JSON.stringify(text)}`);
		}
	}
	for (const [text, translation] of Object.entries(catalogue)) {
		const source = JSON.stringify(text);
		if (!used.has(text)) problems.push(`${locale}: unused (stale) entry: ${source}`);
		if (typeof translation !== 'string' || !translation.trim()) {
			problems.push(`${locale}: empty or invalid translation: ${source}`);
		} else if (!isDeepStrictEqual(fixedParts(text), fixedParts(translation))) {
			problems.push(`${locale}: changed placeholders, code or link destinations: ${source}`);
		}
	}
	return problems;
}
