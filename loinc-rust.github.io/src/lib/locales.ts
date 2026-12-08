// Locales, per spec/locales-for-global-sharing-with-svelte/index.md.
//
// The site's text is written once, in American English, in src/lib/content.ts.
// en-us and en-001 use it as written. Every other locale has a catalogue in
// locales/<locale>/messages.json that maps each English source string to its
// translation; en-gb's catalogue holds only the strings whose British spelling
// differs. `node scripts/locales.ts --check` fails when a catalogue is missing
// a string or keeps one the site no longer uses.
import enGb from '../../locales/en-gb/messages.json' with { type: 'json' };
import zhCn from '../../locales/zh-cn/messages.json' with { type: 'json' };
import zh001 from '../../locales/zh-001/messages.json' with { type: 'json' };
import hiIn from '../../locales/hi-in/messages.json' with { type: 'json' };
import hi001 from '../../locales/hi-001/messages.json' with { type: 'json' };
import cyGb from '../../locales/cy-gb/messages.json' with { type: 'json' };
import cy001 from '../../locales/cy-001/messages.json' with { type: 'json' };
import arEg from '../../locales/ar-eg/messages.json' with { type: 'json' };
import ar001 from '../../locales/ar-001/messages.json' with { type: 'json' };

/** Every locale, sorted by code, which is also the picker order. */
export const LOCALES = [
	'ar-001',
	'ar-eg',
	'cy-001',
	'cy-gb',
	'en-001',
	'en-gb',
	'en-us',
	'hi-001',
	'hi-in',
	'zh-001',
	'zh-cn'
] as const;
export type Locale = (typeof LOCALES)[number];

/** The locale the bare site root shows. */
export const DEFAULT_LOCALE: Locale = 'en-001';

/** Picker labels, each in its own language. */
export const LOCALE_LABELS: Record<Locale, string> = {
	'ar-001': 'العربية (العالم)',
	'ar-eg': 'العربية (مصر)',
	'cy-001': 'Cymraeg (Byd)',
	'cy-gb': 'Cymraeg (Y Deyrnas Unedig)',
	'en-001': 'English (World)',
	'en-gb': 'English (United Kingdom)',
	'en-us': 'English (United States)',
	'hi-001': 'हिन्दी (विश्व)',
	'hi-in': 'हिन्दी (भारत)',
	'zh-001': '中文（世界）',
	'zh-cn': '中文（中国）'
};

/** BCP 47 tags with canonical case, for <html lang> and hreflang. */
export const LOCALE_TAGS: Record<Locale, string> = {
	'ar-001': 'ar-001',
	'ar-eg': 'ar-EG',
	'cy-001': 'cy-001',
	'cy-gb': 'cy-GB',
	'en-001': 'en-001',
	'en-gb': 'en-GB',
	'en-us': 'en-US',
	'hi-001': 'hi-001',
	'hi-in': 'hi-IN',
	'zh-001': 'zh-001',
	'zh-cn': 'zh-CN'
};

/**
 * The world (-001) locale of each language, named in that language, for the
 * hero's "Translations:" sentence. Sorted by code.
 */
export const WORLD_LOCALES: { code: Locale; name: string }[] = [
	{ code: 'ar-001', name: 'العربية' },
	{ code: 'cy-001', name: 'Cymraeg' },
	{ code: 'en-001', name: 'English' },
	{ code: 'hi-001', name: 'हिन्दी' },
	{ code: 'zh-001', name: '中文' }
];

export const CATALOGUES: Partial<Record<Locale, Record<string, string>>> = {
	'en-gb': enGb,
	'zh-cn': zhCn,
	'zh-001': zh001,
	'hi-in': hiIn,
	'hi-001': hi001,
	'cy-gb': cyGb,
	'cy-001': cy001,
	'ar-eg': arEg,
	'ar-001': ar001
};

export function isLocale(value: string | undefined): value is Locale {
	return (LOCALES as readonly string[]).includes(value ?? '');
}

export function localeDir(locale: Locale): 'ltr' | 'rtl' {
	return locale.startsWith('ar-') ? 'rtl' : 'ltr';
}

/** The path of a locale's home page. */
export function localePath(locale: Locale): string {
	return `/${locale}/`;
}

/** Whether a locale is a translation, and so a draft until a first-language speaker reviews it. */
export function isTranslated(locale: Locale): boolean {
	return !locale.startsWith('en-');
}

/** The separator between items of a list of names, such as language names. */
export function listSeparator(locale: Locale): string {
	if (locale.startsWith('zh-')) return '、';
	if (locale.startsWith('ar-')) return '، ';
	return ', ';
}

/** A function giving the text for `locale`: the catalogue's translation, else the English source. */
export function translator(locale: Locale): (text: string) => string {
	const catalogue = CATALOGUES[locale] ?? {};
	return (text) => catalogue[text] ?? text;
}
