// Check the translation catalogues and write each locale's files, per
// spec/locales-for-global-sharing-with-svelte/index.md.
//
//   node scripts/locales.ts           write locales/<locale>/{index.md, README.md, .locale-peer-id}
//   node scripts/locales.ts --check   fail if a catalogue is incomplete or stale, or a file is out of date
//
// index.md is the locale's own README: the home page's text as Markdown,
// generated from src/lib/content.ts so it cannot drift from the site.
import { existsSync, lstatSync, mkdirSync, readFileSync, readlinkSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { CLI_EXAMPLE, CLI_INSTALL, content, INSTALL, LOCALE_PEER_ID, QUICK_START, REPO_URL, type Content } from '../src/lib/content.ts';
import { CATALOGUES, LOCALES, type Locale } from '../src/lib/locales.ts';
import { fill } from '../src/lib/markup.ts';

const check = process.argv.includes('--check');
const root = join(dirname(fileURLToPath(import.meta.url)), '..', 'locales');
const problems: string[] = [];

/** Every English source string the site uses. */
const used = new Set<string>();
for (const locale of LOCALES) content(locale, (text) => (used.add(text), text));

for (const locale of LOCALES) {
	const catalogue = CATALOGUES[locale];
	if (!catalogue) continue;
	// en-gb lists only the strings whose spelling differs; every other catalogue lists them all.
	if (locale !== 'en-gb') {
		for (const text of used) if (!(text in catalogue)) problems.push(`${locale}: missing translation: ${JSON.stringify(text)}`);
	}
	for (const text of Object.keys(catalogue)) {
		if (!used.has(text)) problems.push(`${locale}: unused (stale) entry: ${JSON.stringify(text)}`);
	}
}

function table(header: string[], rows: string[][]): string {
	const line = (cells: string[]) => `| ${cells.map((cell) => cell.replace(/\|/g, '\\|')).join(' | ')} |`;
	return [line(header), line(header.map(() => '---')), ...rows.map(line)].join('\n');
}

function markdown(c: Content): string {
	const translations = fill(c.hero.translations, {
		list: c.hero.worldLocales.map(({ code, name }) => `[${name}](../${code}/)`).join(c.hero.separator)
	});
	return [
		`# ${c.hero.headline}`,
		c.hero.subheadline,
		c.hero.intro,
		translations,
		...(c.draftNotice ? [`> ${fill(c.draftNotice, { english: '../en-001/' })}`] : []),
		`## ${c.license.heading}`,
		c.license.body,
		`## ${c.axes.heading}`,
		c.axes.intro,
		table(c.axes.columns, c.axes.rows),
		`## ${c.crates.heading}`,
		table(
			c.crates.columns,
			c.crates.rows.map(({ name, purpose }) => [`[\`${name}\`](https://crates.io/crates/${name})`, purpose])
		),
		`## ${c.quickStart.heading}`,
		'```sh\n' + INSTALL + '\n```',
		'```rust\n' + QUICK_START + '\n```',
		c.quickStart.cards.map((card) => `- [${card.heading}](${card.href}): ${card.body}`).join('\n'),
		`## ${c.cli.heading}`,
		c.cli.intro,
		'```sh\n' + CLI_INSTALL + '\n```',
		'```sh\n' + CLI_EXAMPLE + '\n```',
		'---',
		`[loinc-rust](${REPO_URL}) · ${c.footer.credits}`,
		c.footer.trademark
	].join('\n\n') + '\n';
}

function expectFile(path: string, text: string): void {
	if (check) {
		if (!existsSync(path) || readFileSync(path, 'utf8') !== text) problems.push(`out of date: ${path} (run: node scripts/locales.ts)`);
	} else {
		writeFileSync(path, text);
	}
}

function expectSymlink(path: string, target: string): void {
	const ok = existsSync(path) && lstatSync(path).isSymbolicLink() && readlinkSync(path) === target;
	if (ok) return;
	if (check) problems.push(`not a symlink to ${target}: ${path}`);
	else {
		if (existsSync(path)) unlinkSync(path);
		symlinkSync(target, path);
	}
}

for (const locale of LOCALES as readonly Locale[]) {
	const dir = join(root, locale);
	if (!check) mkdirSync(dir, { recursive: true });
	expectFile(join(dir, 'index.md'), markdown(content(locale)));
	expectFile(join(dir, '.locale-peer-id'), LOCALE_PEER_ID + '\n');
	expectSymlink(join(dir, 'README.md'), 'index.md');
}

if (problems.length) {
	console.error(problems.join('\n'));
	process.exit(1);
}
console.log(`${check ? 'checked' : 'wrote'} ${LOCALES.length} locales, ${used.size} strings`);
