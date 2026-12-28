# Locales

Translations of the loinc-rust website, per
[spec/locales-for-global-sharing-with-svelte](../../spec/locales-for-global-sharing-with-svelte/index.md).

The site's text is written once, in American English, in
[`src/lib/content.ts`](../src/lib/content.ts). Each translated locale has a
`messages.json` catalogue here that maps each English source string to its
translation. Strings may carry inline markup (`**bold**`, `\`code\``,
`[text](url)`, `{placeholder}`): keep it, and keep URLs and code unchanged.

Each locale directory also has:

- `index.md`: the locale's own README, the home page as Markdown. Generated; do not edit.
- `README.md`: a symlink to `index.md`.
- `.locale-peer-id`: the home page's peer id, the same in every locale.

| Locale | Language | Status |
| --- | --- | --- |
| `en-us` | English (United States) | Source text |
| `en-001` | English (World) | Source text, as en-us |
| `en-gb` | English (United Kingdom) | British spellings in [`en-gb/messages.json`](en-gb/messages.json); everything else as en-us |
| `zh-cn` | 中文（中国） (Simplified Chinese, China) | Draft: needs review by a first-language Chinese speaker |
| `zh-001` | 中文（世界） (Simplified Chinese, World) | Draft: a copy of `zh-cn`; keep the two in step |
| `hi-in` | हिन्दी (भारत) (Hindi, India) | Draft: needs review by a first-language Hindi speaker |
| `hi-001` | हिन्दी (विश्व) (Hindi, World) | Draft: a copy of `hi-in`; keep the two in step |
| `cy-gb` | Cymraeg (Y Deyrnas Unedig) (Welsh, United Kingdom) | Draft: needs review by a first-language Welsh speaker |
| `cy-001` | Cymraeg (Byd) (Welsh, World) | Draft: a copy of `cy-gb`; keep the two in step |
| `ar-eg` | العربية (مصر) (Arabic, Egypt) | Draft: Modern Standard Arabic; needs review by a first-language Arabic speaker; right to left |
| `ar-001` | العربية (العالم) (Arabic, World) | Draft: a copy of `ar-eg`; keep the two in step |
| `es-mx` | Español (México) (Spanish, Mexico) | Draft: needs review by a first-language Spanish speaker |
| `es-001` | Español (Mundo) (Spanish, World) | Draft: a copy of `es-mx`; keep the two in step |
| `es-es` | Español (España) (Spanish, Spain) | Draft: `es-mx` with a few Spain spellings and terms |
| `fr-fr` | Français (France) (French, France) | Draft: needs review by a first-language French speaker |
| `fr-001` | Français (Monde) (French, World) | Draft: a copy of `fr-fr`; keep the two in step |
| `fr-ca` | Français (Canada) (French, Canada) | Draft: `fr-fr` with a few Canadian terms |
| `ru-ru` | Русский (Россия) (Russian, Russia) | Draft: needs review by a first-language Russian speaker |
| `ru-001` | Русский (Мир) (Russian, World) | Draft: a copy of `ru-ru`; keep the two in step |
| `ru-by` | Русский (Беларусь) (Russian, Belarus) | Draft: a copy of `ru-ru`; keep the two in step |
| `zh-tw` | 中文（台灣） (Traditional Chinese, Taiwan) | Draft: needs review by a first-language Chinese speaker; Traditional characters |
| `hi-np` | हिन्दी (नेपाल) (Hindi, Nepal) | Draft: a copy of `hi-in`; keep the two in step |
| `cy-ar` | Cymraeg (Yr Ariannin) (Welsh, Argentina) | Draft: a copy of `cy-gb`; keep the two in step |
| `ar-dz` | العربية (الجزائر) (Arabic, Algeria) | Draft: a copy of `ar-eg`; keep the two in step; right to left |
| `bn-bd` | বাংলা (বাংলাদেশ) (Bengali, Bangladesh) | Draft: needs review by a first-language Bengali speaker |
| `bn-001` | বাংলা (বিশ্ব) (Bengali, World) | Draft: a copy of `bn-bd`; keep the two in step |
| `bn-in` | বাংলা (ভারত) (Bengali, India) | Draft: a copy of `bn-bd`; keep the two in step |
| `id-id` | Bahasa Indonesia (Indonesia) (Indonesian, Indonesia) | Draft: needs review by a first-language Indonesian speaker |
| `id-001` | Bahasa Indonesia (Dunia) (Indonesian, World) | Draft: a copy of `id-id`; keep the two in step |
| `id-my` | Bahasa Indonesia (Malaysia) (Indonesian, Malaysia) | Draft: a copy of `id-id`; keep the two in step |
| `ja-jp` | 日本語（日本） (Japanese, Japan) | Draft: needs review by a first-language Japanese speaker |
| `ja-001` | 日本語（世界） (Japanese, World) | Draft: a copy of `ja-jp`; keep the two in step |
| `ko-kr` | 한국어 (대한민국) (Korean, South Korea) | Draft: needs review by a first-language Korean speaker |
| `ko-001` | 한국어 (세계) (Korean, World) | Draft: a copy of `ko-kr`; keep the two in step |
| `sw-tz` | Kiswahili (Tanzania) (Swahili, Tanzania) | Draft: needs review by a first-language Swahili speaker |
| `sw-001` | Kiswahili (Dunia) (Swahili, World) | Draft: a copy of `sw-tz`; keep the two in step |
| `sv-se` | Svenska (Sverige) (Swedish, Sweden) | Draft: needs review by a first-language Swedish speaker |
| `sv-001` | Svenska (Världen) (Swedish, World) | Draft: a copy of `sv-se`; keep the two in step |
| `nl-nl` | Nederlands (Nederland) (Dutch, Netherlands) | Draft: needs review by a first-language Dutch speaker |
| `nl-001` | Nederlands (Wereld) (Dutch, World) | Draft: a copy of `nl-nl`; keep the two in step |
| `vi-vn` | Tiếng Việt (Việt Nam) (Vietnamese, Vietnam) | Draft: needs review by a first-language Vietnamese speaker |
| `vi-001` | Tiếng Việt (Thế giới) (Vietnamese, World) | Draft: a copy of `vi-vn`; keep the two in step |
| `de-de` | Deutsch (Deutschland) (German, Germany) | Draft: needs review by a first-language German speaker |
| `de-001` | Deutsch (Welt) (German, World) | Draft: a copy of `de-de`; keep the two in step |
| `de-at` | Deutsch (Österreich) (German, Austria) | Draft: a copy of `de-de`; keep the two in step |
| `pt-br` | Português (Brasil) (Portuguese, Brazil) | Draft: needs review by a first-language Portuguese speaker |
| `pt-001` | Português (Mundo) (Portuguese, World) | Draft: a copy of `pt-br`; keep the two in step |
| `pt-pt` | Português (Portugal) (Portuguese, Portugal) | Draft: `pt-br` with a few European Portuguese terms |
| `it-it` | Italiano (Italia) (Italian, Italy) | Draft: needs review by a first-language Italian speaker |
| `it-001` | Italiano (Mondo) (Italian, World) | Draft: a copy of `it-it`; keep the two in step |
| `da-001` | Dansk (Verden) (Danish, World) | Draft: needs review by a first-language Danish speaker |
| `ur-001` | اردو (دنیا) (Urdu, World) | Draft: needs review by a first-language Urdu speaker; right to left |

## Changing text

1. Change the English in `src/lib/content.ts`.
2. Run `pnpm run check:locales`. It lists every catalogue entry that is now
   missing or stale. Add the new translations and delete the old keys.
3. Run `pnpm run locales` to regenerate each `index.md`.

CI runs `pnpm run check:locales` to catch missing catalogues, blank translations,
changes to placeholders, code or link destinations, and stale Markdown.
You can reorder phrases and translate link labels. A first-language speaker
still needs to review the wording.

## Adding a locale

Add it to `LOCALES`, `LOCALE_LABELS`, `LOCALE_TAGS`, and `CATALOGUES` in
[`src/lib/locales.ts`](../src/lib/locales.ts) (and `WORLD_LOCALES` for a
new language's `-001` locale), add its `messages.json`, then run
`pnpm run locales`.
