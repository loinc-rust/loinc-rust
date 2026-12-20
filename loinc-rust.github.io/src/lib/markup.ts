// A tiny inline-markup renderer for translated strings. Translations keep
// links, emphasis, and code inside the sentence, where each language puts
// them, rather than splitting sentences into fragments around them.
//
//   **strong**   `code`   [text](url)   {name} (replaced from `vars`)
//
// Everything else is escaped, so a translation cannot inject HTML. The same
// strings are Markdown as they stand, which is how scripts/locales.ts writes
// them into each locale's index.md.

function escape(text: string): string {
	return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** Fill {name} placeholders from `vars`, leaving unknown ones as they are. */
export function fill(text: string, vars: Record<string, string> = {}): string {
	return text.replace(/\{(\w+)\}/g, (match, name: string) => vars[name] ?? match);
}

/** Render a string's inline markup to HTML. Code is marked left-to-right, so it reads correctly inside right-to-left text. */
export function inline(text: string, vars: Record<string, string> = {}): string {
	return fill(text, vars)
		.split(/(`[^`]+`)/)
		.map((part) =>
			part.length > 1 && part.startsWith('`') && part.endsWith('`')
				? `<code dir="ltr">${escape(part.slice(1, -1))}</code>`
				: escape(part)
						.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, '<a href="$2">$1</a>')
						.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
		)
		.join('');
}

/** Strip inline markup to plain text (for machine-readable metadata such as JSON-LD). */
export function plain(text: string, vars: Record<string, string> = {}): string {
	return fill(text, vars)
		.replace(/\[([^\]]+)\]\([^)\s]+\)/g, '$1')
		.replace(/`([^`]+)`/g, '$1')
		.replace(/\*\*([^*]+)\*\*/g, '$1');
}
