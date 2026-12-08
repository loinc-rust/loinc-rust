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

## Changing text

1. Change the English in `src/lib/content.ts`.
2. Run `pnpm run check:locales`. It lists every catalogue entry that is now
   missing or stale. Add the new translations and delete the old keys.
3. Run `pnpm run locales` to regenerate each `index.md`.

CI runs `pnpm run check:locales`, so an incomplete catalogue or an
out-of-date `index.md` fails the build.

## Adding a locale

Add it to `LOCALES`, `LOCALE_LABELS`, `LOCALE_TAGS`, and `CATALOGUES` in
[`src/lib/locales.ts`](../src/lib/locales.ts) (and `WORLD_LOCALES` for a
new language's `-001` locale), add its `messages.json`, then run
`pnpm run locales`.
