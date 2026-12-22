import generated from './generated/crates.json' with { type: 'json' };

export type Crate = {
	name: string;
	path: string;
	purpose: string;
	version: string;
	edition: string;
	rustVersion: string;
	license: string;
	repository: string;
};

// Crates in display order. A crate added to the workspace but not named here
// still appears (at the end), so new crates show up without an edit here.
const ORDER = ['loinc-rust', 'loinc-core'];

const rank = (name: string) => {
	const i = ORDER.indexOf(name);
	return i === -1 ? ORDER.length : i;
};

export const crates: Crate[] = [...(generated as Crate[])].sort(
	(a, b) => rank(a.name) - rank(b.name) || a.name.localeCompare(b.name)
);
