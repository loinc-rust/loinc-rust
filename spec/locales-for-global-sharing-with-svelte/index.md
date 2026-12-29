# Locales for major projects with SvelteKit

Translate content into multiple locales.

How this site supports multiple locales end to end: content, web
routing, UI chrome, and bugs.

Read locales via file `locales.tsv`.

Locale code priority order:

- en-us then copy to en-001 and adjust to en-gb
- zh-cn then copy to zh-001
- hi-in then copy to hi-001
- cy-gb then copy to cy-001
- ar-eg then copy to ar-001

## .locale-peer.id file

`.locale-peer-id` file is a byte-identical 32-character hexadecimal lowercase
number then newline, across every locale's version of "the same" topic,
regardless of slug.

`.locale-peer-id` id is how the project resolves "this page, in locale X".

## Guidance

- en-us: consistent American spelling; fix any stray en-gb forms (organisation→organization, licence→license, programme→program, cancelled→canceled, analogue→analog).

- en-gb: the -ize/-ise family (optimise, realise, organise, prioritise, utilise, etc.), -or/-our (colour, behaviour, favour, labour, neighbours), -er/-re (centre, theatre for the metaphorical sense), -ense/-ce (defence, licence), doubled-L forms (modelled, labelled, cancelled, enrol/enrolment), analogue, programme, and math→maths.

- en-gb-oxendict: use en-gb then revert just the -ise family back to Oxford -ize spelling (optimize, realise→realize, organise→organize, etc.), while correctly keeping -yse forms (analyse/analysable) unchanged, since Oxford style never uses -yze, and keeping all other British forms (colour, centre, defence, licence, programme, maths, modelled) intact.

## Guard against corruption

Keep proper nouns unconverted. Example: "Hospital Readmissions Reduction Program" (a real United States federal program name).

For this site, `pnpm run check:locales` requires a catalogue for each translated
locale and the British spelling overrides for `en-gb`. Only `en-us` and `en-001`
use the source text directly. Each translation must be nonempty and preserve
placeholders, inline code and link destinations, including repeated occurrences.
Word order and link labels may change. Run these checks before regenerating
Markdown so a malformed catalogue leaves the existing pages intact.

## Localized metadata

On the root page and each locale page, the Schema.org JSON-LD web page
must use the page's canonical URL, language tag, title and description.
The `SoftwareSourceCode` description must match the purpose shown for the
same crate in that page's translated table.

## Verify

For each locale subdirectory:

- File exists: `index.md`
- Symlink exists: `README.md`
- Locale peer id tracking file exists: `.locale-peer-id`

Then:

- Fix any broken internal links
- Fix any residual wrong-dialect spellings
- Update `./spec/locale/index.md`

## Content structure (book side)

Each locale is `locales/<code>/` in the book repo, containing:

- `locales/<code>/topics/<slug>/index.md` + `.locale-peer-id` — one per topic.
  `README.md` is a symlink to `index.md`.
- `locales/<code>/index.md` + `.locale-peer-id` + `README.md` symlink — the
  locale's own translated README (site home/contents page source). Every
  locale gets this file scaffolded (matching the topic-file pattern) even
  before it has a translation; it starts empty.

## Slugs

Slugs are per-locale, not shared.** Translated locales rename topic directories
to native-script/accented slugs.

Example: `es-001` `año-de-vida-ajustado-por-calidad`, `ur-001` `صحت-ایڈجسٹڈ-متوقع-زندگی`.

Nothing in the site assumes slugs match across locales.

## Locale picker (labels + ordering)

At widths of 320 CSS pixels and above, keep the language, theme, text size
and sharing menus inside the page horizontally. On a 320 × 568 screen,
opening a menu at the top of the page must leave the page content in place.
Scroll the menu to the selected option without moving the page, even when
translated navigation wraps onto several lines. Check both reading
directions and every text size. Long headings and cards wrap within the
page. Tables and code blocks can scroll within their own containers.

- Labels live in `locales.js`'s `LOCALE_LABELS`, one entry per code, in that
  language (e.g. `'fr-001': 'Français (Monde)'`). Falls back to the raw code
  via `localeLabel()` if a code has no label yet.
- Header `PickerBar` order comes from `content.js`'s `locales()` (sorted by
  code) — the `-001` suffix happens to sort before any letter-starting
  regional suffix, so variants already come first there.
- Home page's locale list (`+page.server.js`) sorts explicitly: default
  locale first, then grouped by language name (label text before the `(`),
  with the `-001`/World variant sorted before its regional siblings within
  each group, then alphabetically by label. This does NOT fall out of
  alphabetical-by-label sort on its own (e.g. "España" < "Mundo") — it needs
  the explicit `-001` check.

## Bug fixes (regression watch-list)

### Bug: ASCII-only `\w` regexes broke every non-Latin/non-accented slug

Bug: matched topic slugs with `[\w.-]+` (ASCII word chars only). Any locale with
an accented or native-script slug (Spanish, French, Russian, Chinese, Arabic,
Welsh, Hindi, Bengali, Portuguese, Indonesian, Urdu) silently failed peer-id
resolution and cross-topic links.

Fix by widening the slug capture group to `[^/]+`.

### Bug: Every locale's home/contents page showed canonical English content

Bug: code and content always read a single top-level `/README.md` for title,
intro, "New here?" picks, part headings, and blurbs — only topic _links_ were
ever localized.

Fix: populate the previously-empty `locales/<code>/index.md` per locale.

## Bug: Link extraction was hardcoded to literal English phrase

Bug: link silently found nothing once the README was translated.

Fix: extract all links from the whole pre-`##` intro block instead of
regex-matching the English sentence.

### Bug: UI chrome was hardcoded English in the `.svelte` templates

Bug: nav labels, subtitles, page titles, intros, breadcrumbs, topic position,
pagination, picker/share labels.

Fix: add `i18n.js` and threading `ui(locale)` through every locale-scoped route
and `+layout.svelte`.

### Bug: header/footer brand wordmark stayed English

Bug: wordmark came only from the root (locale-agnostic) `+layout.server.js`,
which deliberately never picks a locale.

Fix: have `locales/[locale]/+layout.server.js` supply this locale's own title,
which overrides the root layout's canonical one via SvelteKit's merged
`page.data` on any route under `/locales/<locale>/` — the root picker and
`/about/` (no locale in the URL) correctly keep the canonical English title.

## Defer to do manually

Goal: translate our projects into locales; work serially NOT subagents.

Verify project website "https://<project>.github.io/" works and page has translations (and fix any missing or errors):

- hero headline
- hero subheadline
- hero one-paragraph introduction
- if the project is lily-design-system then show icons of frameworks
- hero one-sentence "Translations: " with comma list of *-001 translation locale endodyms; example using locale en-001: "Translations: العربية, বাংলা, Cymraeg, Deutsch, English, Español, Français, हिन्दी, Bahasa Indonesia, 日本語, 한국어, Português, Русский, اردو, 中文"
- each pickerbar button: hover changes the color
- each pickerbar button: dropdown appears under the button, and does not shift the page
- has file `https://<project>.github.io/sitemap.xml` that is a site map XML of the website

For each locale in order:

- en-us then copy to en-001 and adjust to en-gb
- zh-cn then copy to zh-001
- hi-in then copy to hi-001
- cy-gb then copy to cy-001
- ar-eg then copy to ar-001

Verify project locale works (and fix any missing or errors)

- has file `/locales/<locale>/sitemap.xml` that is a sitemap of the subdirectory routes
- has all its content files
- each `/locales/<locale>/` subdirectory contains tracking file `.locale-peer-id`
- each `/locales/<locale>/` subdirectory segment is translated into language and character set (not merely romanized)

If project is missing a locale:

- create the locale and translate the content serially NOT subagents.
- commit and push and publish
- verify browser "https://<project>.github.io/<locale>/" successfully renders the locale.

Verify project locale website "https://<project>.github.io/<locale>/" works and page has translations (and fix any missing or errors):

- hero headline
- hero subheadline
- hero one-paragraph introduction
- hero one-sentence "Translations: " with comma list of translation locale endodyms; example using locale en-001: "Translations: العربية, বাংলা, Cymraeg, Deutsch, English, Español, Français, हिन्दी, Bahasa Indonesia, 日本語, 한국어, Português, Русский, اردو, 中文"

