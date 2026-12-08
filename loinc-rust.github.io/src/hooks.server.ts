import type { Handle } from '@sveltejs/kit/hooks';
import { DEFAULT_LOCALE, isLocale, localeDir, LOCALE_TAGS } from '#lib/locales.js';

// Sets <html lang> and <html dir> per page at prerender time, so each locale's files carry the right language.
export const handle: Handle = async ({ event, resolve }) => {
	const first = event.url.pathname.split('/').filter(Boolean)[0];
	const locale = isLocale(first) ? first : DEFAULT_LOCALE;
	return resolve(event, {
		transformPageChunk: ({ html }) => html.replace('%lang%', LOCALE_TAGS[locale]).replace('%dir%', localeDir(locale))
	});
};
