import type { LayoutLoad } from './$types';
import { content } from '#lib/content.js';
import { DEFAULT_LOCALE, isLocale } from '#lib/locales.js';

// Prerender every route to a static file for the adapter-static / GitHub Pages build.
export const prerender = true;

// Each page is a directory with an index.html (/ar-eg/), which is what GitHub Pages serves.
export const trailingSlash = 'always';

// Every route's data carries its `locale` (the default locale at the bare root)
// and a `title` in that locale, so layout-level UI reads one source.
export const load: LayoutLoad = ({ params }) => {
	const locale = isLocale(params.locale) ? params.locale : DEFAULT_LOCALE;
	return { locale, root: !params.locale, title: content(locale).title };
};
