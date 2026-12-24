import { roleWord } from '$lib/canvas/panel/words';
import { hexOf, type Role } from '$lib/canvas/theme';
import { m } from '$lib/paraglide/messages';

type Variable = { name: string; cssValue: string };
export type Swatch = { value: string; hex: string; label: string };

export const WHITE = '#ffffff';
const BLACK = '#000000';
const MOST_SWATCHES = 10;
const ROLE_OF: [RegExp, Role][] = [
	[/accent|primary|brand|cta/, 'primary'],
	[/border|line|stroke|divider/, 'border'],
	[/muted|secondary|subtle/, 'secondary'],
	[/surface|card|panel/, 'card'],
	[/\bbg\b|background|paper|canvas/, 'background'],
	[/\bink\b|text|foreground|\bfg\b/, 'foreground'],
];

export function fillHex(fill: string | null, variables: Variable[]): string | null {
	if (fill === null) return null;
	const written = fill.startsWith('$') ? variables.find(({ name }) => name === fill.slice(1))?.cssValue : fill;
	return written ? hexOf(written) : null;
}

export function boardSwatches(names: string[], variables: Variable[]): Swatch[] {
	const said = new Set<Role>();
	const own: Swatch[] = [];
	for (const name of names) {
		const hex = fillHex(`$${name}`, variables);
		if (!hex || own.some((other) => other.hex === hex)) continue;
		const plain = name.replace(/^(d\d+|color)-/, '');
		const role = ROLE_OF.find(([words]) => words.test(plain))?.[1];
		const isFirst = role !== undefined && !said.has(role);
		if (role) said.add(role);
		own.push({ value: `$${name}`, hex, label: isFirst ? roleWord(role) : plain.replaceAll('-', ' ') });
	}
	const shown = own.slice(0, MOST_SWATCHES);
	const plain = [
		{ value: WHITE, hex: WHITE, label: m.canvas_white() },
		{ value: BLACK, hex: BLACK, label: m.canvas_black() },
	];
	return [...shown, ...plain.filter((one) => !shown.some((other) => other.hex === one.hex))];
}
