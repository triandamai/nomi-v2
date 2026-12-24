import { fontImport, FONTS, fontStack, hexOf, isHslChannels, type Role, type Theme, type ThemeSet, writtenLike } from '$lib/canvas/theme';
import type { ReadFile } from './locate';

type Variable = { name: string; value: string; start: number; end: number; within: string[] };

const STYLESHEETS_READ = 12;
const NAMES: Record<Role | 'on-primary' | 'on-card', string[]> = {
	primary: ['primary', 'color-primary', 'brand', 'color-brand', 'accent-color', 'accent', 'color-accent'],
	background: ['background', 'color-background', 'bg', 'color-bg', 'page', 'paper'],
	foreground: ['foreground', 'color-foreground', 'text', 'color-text', 'fg', 'ink'],
	secondary: ['secondary', 'color-secondary'],
	card: ['card', 'color-card', 'surface', 'color-surface'],
	border: ['border', 'color-border', 'line', 'color-line'],
	'on-primary': ['primary-foreground', 'color-primary-foreground', 'on-primary', 'color-on-primary'],
	'on-card': ['card-foreground', 'color-card-foreground'],
};
const BODY_FONTS = ['font-sans', 'font-body', 'font-family', 'font'];
const HEADING_FONTS = ['font-display', 'font-heading', 'font-title', 'font-serif'];
const LIKELY = /(^|\/)(layout|app|globals?|index|styles?|theme|main)\.css$/;

function variablesIn(css: string): Variable[] {
	const found: Variable[] = [];
	const within: string[] = [];
	const parts = /\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[{};]/g;
	let from = 0;
	let declared: { name: string; start: number } | null = null;
	const declare = (until: number) => {
		const text = css.slice(from, until);
		const name = /^\s*(?:\/\*[\s\S]*?\*\/\s*)*--([\w-]+)\s*:\s*/.exec(text);
		if (name) declared = { name: name[1], start: from + name[0].length };
		if (declared) found.push({ ...declared, value: css.slice(declared.start, until).trimEnd(), end: declared.start + css.slice(declared.start, until).trimEnd().length, within: [...within] });
		declared = null;
	};
	for (let part = parts.exec(css); part; part = parts.exec(css)) {
		const [text] = part;
		if (text === '{') {
			within.push(css.slice(from, part.index).replace(/\/\*[\s\S]*?\*\//g, '').replace(/\s+/g, ' ').trim());
			from = parts.lastIndex;
		} else if (text === '}' || text === ';') {
			declare(part.index);
			if (text === '}') within.pop();
			from = parts.lastIndex;
		}
	}
	return found;
}

const isDark = ({ within }: Variable) => within.some((one) => /prefers-color-scheme:\s*dark|\.dark\b|data-(theme|mode)=["']?dark/.test(one));
const isTheme = ({ within }: Variable) => within.some((one) => one.startsWith('@theme'));
const isLight = (one: Variable) => !isDark(one) && one.within.some((rule) => /^(:root|html|:host|body)\b|^:root|^@theme/.test(rule) || rule.split(',').some((selector) => selector.trim() === ':root'));

function colourOf(variable: Variable | undefined, all: Variable[], steps = 0): string | null {
	const points = /^var\(--([\w-]+)\)$/.exec(variable?.value ?? '');
	if (points && steps < 4) return colourOf(all.find((one) => one.name === points[1]), all, steps + 1);
	return variable ? hexOf(variable.value) : null;
}

const wrapOf = ({ within }: Variable): string[] => within.filter((rule) => !rule.startsWith('@layer')).map((rule) => (rule.startsWith('@theme') ? ':root' : rule));

function readTheme(path: string, css: string): Theme | null {
	const all = variablesIn(css);
	const [light, dark] = [all.filter(isLight), all.filter(isDark)];
	const own = light.filter((one) => !one.value.startsWith('var('));
	const colours = own.flatMap((one) => {
		const shown = colourOf(one, light);
		const night = dark.find((other) => other.name === one.name);
		return shown ? [{ name: one.name, light: shown, dark: colourOf(night, dark) }] : [];
	});
	const names = Object.fromEntries(
		Object.entries(NAMES).flatMap(([role, known]) => {
			const name = known.find((one) => colours.some((colour) => colour.name === one));
			return name ? [[role, name]] : [];
		}),
	) as Theme['names'];
	if (!names.primary && !names.background) return null;
	const first = own.find((one) => one.name === (names.primary ?? names.background)) as Variable;
	const night = dark.find((one) => colours.some((colour) => colour.name === one.name && colour.dark));
	const valueOf = (known: string[]) => own.find((one) => known.includes(one.name));
	const named = (one: Variable | undefined) => (one ? { name: one.name, value: one.value } : null);
	return {
		path,
		wrap: { light: wrapOf(first), dark: night ? wrapOf(night) : null },
		colours,
		names,
		classes: all.filter(isTheme).flatMap((one) => (one.name.startsWith('color-') ? [one.name.slice(6)] : [])),
		channels: own.filter((one) => isHslChannels(one.value)).map((one) => one.name),
		radius: named(valueOf(['radius'])),
		fonts: { body: named(valueOf(BODY_FONTS)), heading: named(valueOf(HEADING_FONTS)) },
	};
}

export async function findTheme(paths: string[], read: ReadFile): Promise<Theme | null> {
	const sheets = paths.filter((path) => path.endsWith('.css') && !/(^|\/)(node_modules|\.|dist|build)/.test(path));
	const likely = [...sheets.filter((path) => LIKELY.test(path)), ...sheets.filter((path) => !LIKELY.test(path))].slice(0, STYLESHEETS_READ);
	const themes = await Promise.all(likely.map(async (path) => readTheme(path, (await read(path)) ?? '')));
	const found = themes.filter((theme) => theme !== null).sort((one, two) => Object.keys(two.names).length - Object.keys(one.names).length);
	return found[0] ?? null;
}

const loadsFont = (font: string) => `${fontImport(font)}\n`;

export function changeTheme(css: string, theme: Theme, set: ThemeSet): string | null {
	const all = variablesIn(css);
	const [light, dark] = [all.filter(isLight), all.filter(isDark)];
	const writes: { at: Variable; value: string }[] = [];
	const write = (side: Variable[], name: string, valueOf: (before: string) => string): boolean => {
		const at = side.find((one) => one.name === name);
		if (at) writes.push({ at, value: valueOf(at.value) });
		return at !== undefined;
	};
	for (const [name, pair] of Object.entries(set.colours ?? {})) {
		if (!write(light, name, (before) => writtenLike(before, pair.light))) return null;
		if (pair.dark) write(dark, name, (before) => writtenLike(before, pair.dark as string));
	}
	const fonts = [
		[theme.fonts.body, set.body],
		[theme.fonts.heading, set.heading],
	] as const;
	if (set.radius && !(theme.radius && write(light, theme.radius.name, () => set.radius as string))) return null;
	for (const [font, value] of fonts) if (value && !(font && write(light, font.name, () => fontStack(value)))) return null;

	let next = css;
	for (const { at, value } of writes.sort((one, two) => two.at.start - one.at.start)) next = next.slice(0, at.start) + value + next.slice(at.end);
	for (const [, font] of fonts) if (font && !next.includes(fontImport(font))) next = loadsFont(font) + next;
	for (const font of FONTS) {
		const line = loadsFont(font);
		if (next.includes(line) && !next.replace(line, '').includes(font)) next = next.replace(line, '');
	}
	return next;
}
