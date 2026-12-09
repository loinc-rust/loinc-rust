// Locales, per spec/locales-for-global-sharing-with-svelte/index.md.
//
// The site's text is written once, in American English, in src/lib/content.ts.
// en-us and en-001 use it as written. Every other locale has a catalogue in
// locales/<locale>/messages.json that maps each English source string to its
// translation; en-gb's catalogue holds only the strings whose British spelling
// differs. `node scripts/locales.ts --check` fails when a catalogue is missing
// a string or keeps one the site no longer uses.
import ar001 from '../../locales/ar-001/messages.json' with { type: 'json' };
import arDz from '../../locales/ar-dz/messages.json' with { type: 'json' };
import arEg from '../../locales/ar-eg/messages.json' with { type: 'json' };
import bn001 from '../../locales/bn-001/messages.json' with { type: 'json' };
import bnBd from '../../locales/bn-bd/messages.json' with { type: 'json' };
import bnIn from '../../locales/bn-in/messages.json' with { type: 'json' };
import cy001 from '../../locales/cy-001/messages.json' with { type: 'json' };
import cyAr from '../../locales/cy-ar/messages.json' with { type: 'json' };
import cyGb from '../../locales/cy-gb/messages.json' with { type: 'json' };
import da001 from '../../locales/da-001/messages.json' with { type: 'json' };
import de001 from '../../locales/de-001/messages.json' with { type: 'json' };
import deAt from '../../locales/de-at/messages.json' with { type: 'json' };
import deDe from '../../locales/de-de/messages.json' with { type: 'json' };
import enGb from '../../locales/en-gb/messages.json' with { type: 'json' };
import es001 from '../../locales/es-001/messages.json' with { type: 'json' };
import esEs from '../../locales/es-es/messages.json' with { type: 'json' };
import esMx from '../../locales/es-mx/messages.json' with { type: 'json' };
import fr001 from '../../locales/fr-001/messages.json' with { type: 'json' };
import frCa from '../../locales/fr-ca/messages.json' with { type: 'json' };
import frFr from '../../locales/fr-fr/messages.json' with { type: 'json' };
import hi001 from '../../locales/hi-001/messages.json' with { type: 'json' };
import hiIn from '../../locales/hi-in/messages.json' with { type: 'json' };
import hiNp from '../../locales/hi-np/messages.json' with { type: 'json' };
import id001 from '../../locales/id-001/messages.json' with { type: 'json' };
import idId from '../../locales/id-id/messages.json' with { type: 'json' };
import idMy from '../../locales/id-my/messages.json' with { type: 'json' };
import it001 from '../../locales/it-001/messages.json' with { type: 'json' };
import itIt from '../../locales/it-it/messages.json' with { type: 'json' };
import ja001 from '../../locales/ja-001/messages.json' with { type: 'json' };
import jaJp from '../../locales/ja-jp/messages.json' with { type: 'json' };
import ko001 from '../../locales/ko-001/messages.json' with { type: 'json' };
import koKr from '../../locales/ko-kr/messages.json' with { type: 'json' };
import nl001 from '../../locales/nl-001/messages.json' with { type: 'json' };
import nlNl from '../../locales/nl-nl/messages.json' with { type: 'json' };
import pt001 from '../../locales/pt-001/messages.json' with { type: 'json' };
import ptBr from '../../locales/pt-br/messages.json' with { type: 'json' };
import ptPt from '../../locales/pt-pt/messages.json' with { type: 'json' };
import ru001 from '../../locales/ru-001/messages.json' with { type: 'json' };
import ruBy from '../../locales/ru-by/messages.json' with { type: 'json' };
import ruRu from '../../locales/ru-ru/messages.json' with { type: 'json' };
import sv001 from '../../locales/sv-001/messages.json' with { type: 'json' };
import svSe from '../../locales/sv-se/messages.json' with { type: 'json' };
import sw001 from '../../locales/sw-001/messages.json' with { type: 'json' };
import swTz from '../../locales/sw-tz/messages.json' with { type: 'json' };
import ur001 from '../../locales/ur-001/messages.json' with { type: 'json' };
import vi001 from '../../locales/vi-001/messages.json' with { type: 'json' };
import viVn from '../../locales/vi-vn/messages.json' with { type: 'json' };
import zh001 from '../../locales/zh-001/messages.json' with { type: 'json' };
import zhCn from '../../locales/zh-cn/messages.json' with { type: 'json' };
import zhTw from '../../locales/zh-tw/messages.json' with { type: 'json' };

/** Every locale, sorted by code, which is also the picker order. */
export const LOCALES = [
	'ar-001',
	'ar-dz',
	'ar-eg',
	'bn-001',
	'bn-bd',
	'bn-in',
	'cy-001',
	'cy-ar',
	'cy-gb',
	'da-001',
	'de-001',
	'de-at',
	'de-de',
	'en-001',
	'en-gb',
	'en-us',
	'es-001',
	'es-es',
	'es-mx',
	'fr-001',
	'fr-ca',
	'fr-fr',
	'hi-001',
	'hi-in',
	'hi-np',
	'id-001',
	'id-id',
	'id-my',
	'it-001',
	'it-it',
	'ja-001',
	'ja-jp',
	'ko-001',
	'ko-kr',
	'nl-001',
	'nl-nl',
	'pt-001',
	'pt-br',
	'pt-pt',
	'ru-001',
	'ru-by',
	'ru-ru',
	'sv-001',
	'sv-se',
	'sw-001',
	'sw-tz',
	'ur-001',
	'vi-001',
	'vi-vn',
	'zh-001',
	'zh-cn',
	'zh-tw'
] as const;
export type Locale = (typeof LOCALES)[number];

/** The locale the bare site root shows. */
export const DEFAULT_LOCALE: Locale = 'en-001';

/** Picker labels, each in its own language. */
export const LOCALE_LABELS: Record<Locale, string> = {
	'ar-001': 'العربية (العالم)',
	'ar-dz': 'العربية (الجزائر)',
	'ar-eg': 'العربية (مصر)',
	'bn-001': 'বাংলা (বিশ্ব)',
	'bn-bd': 'বাংলা (বাংলাদেশ)',
	'bn-in': 'বাংলা (ভারত)',
	'cy-001': 'Cymraeg (Byd)',
	'cy-ar': 'Cymraeg (Yr Ariannin)',
	'cy-gb': 'Cymraeg (Y Deyrnas Unedig)',
	'da-001': 'Dansk (Verden)',
	'de-001': 'Deutsch (Welt)',
	'de-at': 'Deutsch (Österreich)',
	'de-de': 'Deutsch (Deutschland)',
	'en-001': 'English (World)',
	'en-gb': 'English (United Kingdom)',
	'en-us': 'English (United States)',
	'es-001': 'Español (Mundo)',
	'es-es': 'Español (España)',
	'es-mx': 'Español (México)',
	'fr-001': 'Français (Monde)',
	'fr-ca': 'Français (Canada)',
	'fr-fr': 'Français (France)',
	'hi-001': 'हिन्दी (विश्व)',
	'hi-in': 'हिन्दी (भारत)',
	'hi-np': 'हिन्दी (नेपाल)',
	'id-001': 'Bahasa Indonesia (Dunia)',
	'id-id': 'Bahasa Indonesia (Indonesia)',
	'id-my': 'Bahasa Indonesia (Malaysia)',
	'it-001': 'Italiano (Mondo)',
	'it-it': 'Italiano (Italia)',
	'ja-001': '日本語（世界）',
	'ja-jp': '日本語（日本）',
	'ko-001': '한국어 (세계)',
	'ko-kr': '한국어 (대한민국)',
	'nl-001': 'Nederlands (Wereld)',
	'nl-nl': 'Nederlands (Nederland)',
	'pt-001': 'Português (Mundo)',
	'pt-br': 'Português (Brasil)',
	'pt-pt': 'Português (Portugal)',
	'ru-001': 'Русский (Мир)',
	'ru-by': 'Русский (Беларусь)',
	'ru-ru': 'Русский (Россия)',
	'sv-001': 'Svenska (Världen)',
	'sv-se': 'Svenska (Sverige)',
	'sw-001': 'Kiswahili (Dunia)',
	'sw-tz': 'Kiswahili (Tanzania)',
	'ur-001': 'اردو (دنیا)',
	'vi-001': 'Tiếng Việt (Thế giới)',
	'vi-vn': 'Tiếng Việt (Việt Nam)',
	'zh-001': '中文（世界）',
	'zh-cn': '中文（中国）',
	'zh-tw': '中文（台灣）'
};

/** BCP 47 tags with canonical case, for <html lang> and hreflang. */
export const LOCALE_TAGS: Record<Locale, string> = {
	'ar-001': 'ar-001',
	'ar-dz': 'ar-DZ',
	'ar-eg': 'ar-EG',
	'bn-001': 'bn-001',
	'bn-bd': 'bn-BD',
	'bn-in': 'bn-IN',
	'cy-001': 'cy-001',
	'cy-ar': 'cy-AR',
	'cy-gb': 'cy-GB',
	'da-001': 'da-001',
	'de-001': 'de-001',
	'de-at': 'de-AT',
	'de-de': 'de-DE',
	'en-001': 'en-001',
	'en-gb': 'en-GB',
	'en-us': 'en-US',
	'es-001': 'es-001',
	'es-es': 'es-ES',
	'es-mx': 'es-MX',
	'fr-001': 'fr-001',
	'fr-ca': 'fr-CA',
	'fr-fr': 'fr-FR',
	'hi-001': 'hi-001',
	'hi-in': 'hi-IN',
	'hi-np': 'hi-NP',
	'id-001': 'id-001',
	'id-id': 'id-ID',
	'id-my': 'id-MY',
	'it-001': 'it-001',
	'it-it': 'it-IT',
	'ja-001': 'ja-001',
	'ja-jp': 'ja-JP',
	'ko-001': 'ko-001',
	'ko-kr': 'ko-KR',
	'nl-001': 'nl-001',
	'nl-nl': 'nl-NL',
	'pt-001': 'pt-001',
	'pt-br': 'pt-BR',
	'pt-pt': 'pt-PT',
	'ru-001': 'ru-001',
	'ru-by': 'ru-BY',
	'ru-ru': 'ru-RU',
	'sv-001': 'sv-001',
	'sv-se': 'sv-SE',
	'sw-001': 'sw-001',
	'sw-tz': 'sw-TZ',
	'ur-001': 'ur-001',
	'vi-001': 'vi-001',
	'vi-vn': 'vi-VN',
	'zh-001': 'zh-001',
	'zh-cn': 'zh-CN',
	'zh-tw': 'zh-TW'
};

/**
 * The world (-001) locale of each language, named in that language, for the
 * hero's "Translations:" sentence. Sorted by code.
 */
export const WORLD_LOCALES: { code: Locale; name: string }[] = [
	{ code: 'ar-001', name: 'العربية' },
	{ code: 'bn-001', name: 'বাংলা' },
	{ code: 'cy-001', name: 'Cymraeg' },
	{ code: 'da-001', name: 'Dansk' },
	{ code: 'de-001', name: 'Deutsch' },
	{ code: 'en-001', name: 'English' },
	{ code: 'es-001', name: 'Español' },
	{ code: 'fr-001', name: 'Français' },
	{ code: 'hi-001', name: 'हिन्दी' },
	{ code: 'id-001', name: 'Bahasa Indonesia' },
	{ code: 'it-001', name: 'Italiano' },
	{ code: 'ja-001', name: '日本語' },
	{ code: 'ko-001', name: '한국어' },
	{ code: 'nl-001', name: 'Nederlands' },
	{ code: 'pt-001', name: 'Português' },
	{ code: 'ru-001', name: 'Русский' },
	{ code: 'sv-001', name: 'Svenska' },
	{ code: 'sw-001', name: 'Kiswahili' },
	{ code: 'ur-001', name: 'اردو' },
	{ code: 'vi-001', name: 'Tiếng Việt' },
	{ code: 'zh-001', name: '中文' }
];

export const CATALOGUES: Partial<Record<Locale, Record<string, string>>> = {
	'ar-001': ar001,
	'ar-dz': arDz,
	'ar-eg': arEg,
	'bn-001': bn001,
	'bn-bd': bnBd,
	'bn-in': bnIn,
	'cy-001': cy001,
	'cy-ar': cyAr,
	'cy-gb': cyGb,
	'da-001': da001,
	'de-001': de001,
	'de-at': deAt,
	'de-de': deDe,
	'en-gb': enGb,
	'es-001': es001,
	'es-es': esEs,
	'es-mx': esMx,
	'fr-001': fr001,
	'fr-ca': frCa,
	'fr-fr': frFr,
	'hi-001': hi001,
	'hi-in': hiIn,
	'hi-np': hiNp,
	'id-001': id001,
	'id-id': idId,
	'id-my': idMy,
	'it-001': it001,
	'it-it': itIt,
	'ja-001': ja001,
	'ja-jp': jaJp,
	'ko-001': ko001,
	'ko-kr': koKr,
	'nl-001': nl001,
	'nl-nl': nlNl,
	'pt-001': pt001,
	'pt-br': ptBr,
	'pt-pt': ptPt,
	'ru-001': ru001,
	'ru-by': ruBy,
	'ru-ru': ruRu,
	'sv-001': sv001,
	'sv-se': svSe,
	'sw-001': sw001,
	'sw-tz': swTz,
	'ur-001': ur001,
	'vi-001': vi001,
	'vi-vn': viVn,
	'zh-001': zh001,
	'zh-cn': zhCn,
	'zh-tw': zhTw
};

export function isLocale(value: string | undefined): value is Locale {
	return (LOCALES as readonly string[]).includes(value ?? '');
}

export function localeDir(locale: Locale): 'ltr' | 'rtl' {
	return locale.startsWith('ar-') || locale.startsWith('ur-') ? 'rtl' : 'ltr';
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
	if (locale.startsWith('ar-') || locale.startsWith('ur-')) return '، ';
	return ', ';
}

/** A function giving the text for `locale`: the catalogue's translation, else the English source. */
export function translator(locale: Locale): (text: string) => string {
	const catalogue = CATALOGUES[locale] ?? {};
	return (text) => catalogue[text] ?? text;
}
