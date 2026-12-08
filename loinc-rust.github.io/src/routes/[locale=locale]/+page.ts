import { LOCALES } from '#lib/locales.js';
import type { EntryGenerator } from './$types';

// Prerender every locale's page, not only those reachable by links.
export const entries: EntryGenerator = () => LOCALES.map((locale) => ({ locale }));
