import { SITE_URL } from './content.ts';
import { LOCALES, localePath } from './locales.ts';

/** A sitemap of the given paths (each starting with /). */
export function sitemap(paths: string[]): Response {
	const urls = paths.map((path) => `\t<url><loc>${SITE_URL}${path}</loc></url>`).join('\n');
	const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
	return new Response(xml, { headers: { 'content-type': 'application/xml' } });
}

/** Every page of the site: the root, then each locale's pages. */
export const ALL_PATHS = ['/', ...LOCALES.map(localePath)];
