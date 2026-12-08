import { LOCALES, localePath } from '#lib/locales.js';
import { sitemap } from '#lib/sitemap.js';
import type { EntryGenerator, RequestHandler } from './$types';

export const prerender = true;

export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));

/** The pages under this locale's directory. */
export const GET: RequestHandler = ({ params }) => sitemap([localePath(params.locale)]);
