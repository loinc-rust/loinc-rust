import { defineParams } from '@sveltejs/kit/params';
import { isLocale, type Locale } from './lib/locales.ts';

// [locale=locale] matches only a supported locale code.
export const params = defineParams({
	locale: (param: string) => (isLocale(param) ? (param as Locale) : undefined)
});
