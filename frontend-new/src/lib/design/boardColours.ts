import { roleWord } from '$lib/canvas/panel/words';
import { hexOf, type Role } from '$lib/canvas/theme';
import { m } from '$lib/paraglide/messages';

type Variable = { name: string; cssValue: string };
export type Swatch = { value: string; hex: string; label: string };

export const WHITE = '#ffffff';
const BLACK = '#000000';
const MOST_SWATCHES = 10;
const ORDER: Role[] = ['primary', 'background', 'foreground', 'card', 'secondary', 'border'];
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
	const each = names
		.map((name) => {
			const plain = name.replace(/^(d\d+|color)-/, '');
			return { name, plain, role: ROLE_OF.find(([words]) => words.test(plain))?.[1] };
		})
		.sort((a, b) => a.plain.localeCompare(b.plain));
	const main = ORDER.flatMap((role) => each.find((one) => one.role === role) ?? []);
	const own: Swatch[] = [];
	for (const one of [...main, ...each.filter((other) => !main.includes(other))]) {
		const hex = fillHex(`$${one.name}`, variables);
		if (!hex || own.some((other) => other.hex === hex)) continue;
		own.push({ value: `$${one.name}`, hex, label: one.role && main.includes(one) ? roleWord(one.role) : one.plain.replaceAll('-', ' ') });
	}
	const shown = own.slice(0, MOST_SWATCHES);
	const plain = [
		{ value: WHITE, hex: WHITE, label: m.canvas_white() },
		{ value: BLACK, hex: BLACK, label: m.canvas_black() },
	];
	return [...shown, ...plain.filter((one) => !shown.some((other) => other.hex === one.hex))];
}
