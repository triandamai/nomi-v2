import { clampChroma, converter, formatHex, wcagContrast } from 'culori';

export const ROLES = ['primary', 'background', 'foreground', 'secondary', 'card', 'border'] as const;
export type Role = (typeof ROLES)[number];
export type Colour = { name: string; light: string; dark: string | null };
export type Fonts = { body: string | null; heading: string | null };
export type Theme = {
	path: string;
	wrap: { light: string[]; dark: string[] | null };
	colours: Colour[];
	names: Partial<Record<Role | 'on-primary' | 'on-card', string>>;
	classes: string[];
	channels: string[];
	radius: { name: string; value: string } | null;
	fonts: { body: { name: string; value: string } | null; heading: { name: string; value: string } | null };
};
export type ThemeSet = { colours?: Record<string, { light: string; dark: string | null }>; radius?: string; body?: string; heading?: string };

export const CORNERS = [
	{ id: 'none', value: '0rem' },
	{ id: 'sm', value: '0.25rem' },
	{ id: 'md', value: '0.5rem' },
	{ id: 'lg', value: '0.75rem' },
	{ id: 'xl', value: '1rem' },
] as const;

export const FONTS = ['Inter', 'Plus Jakarta Sans', 'DM Sans', 'Poppins', 'Nunito', 'Space Grotesk', 'Lora', 'Playfair Display'] as const;
const SERIF: ReadonlySet<string> = new Set(['Lora', 'Playfair Display']);

export const isFont = (value: unknown): value is string => FONTS.some((font) => font === value);
export const fontStack = (font: string): string => `'${font}', ${SERIF.has(font) ? 'ui-serif, Georgia, serif' : 'ui-sans-serif, system-ui, sans-serif'}`;
export const fontImport = (font: string): string => `@import url('https://fonts.googleapis.com/css2?family=${font.replaceAll(' ', '+')}:wght@400;500;600;700&display=swap');`;
export const fontIn = (value: string | undefined): string | null => FONTS.find((font) => value?.includes(font)) ?? null;

export const READABLE = 4.5;
const oklch = converter('oklch');
const limit = (value: number, least: number, most: number) => Math.min(most, Math.max(least, value));

function shade(l: number, c: number, h: number | undefined): string {
	return formatHex(clampChroma({ mode: 'oklch', l: limit(l, 0.08, 1), c: Math.max(0, c), h }, 'oklch')) ?? '#000000';
}

export function darkOf(next: string, before: Colour): string | null {
	const [light, wasLight, wasDark] = [oklch(next), oklch(before.light), before.dark ? oklch(before.dark) : undefined];
	if (!light || !wasLight || !wasDark) return null;
	const chroma = wasLight.c > 0.02 ? light.c * Math.min(1.2, wasDark.c / wasLight.c) : Math.min(light.c, 0.06);
	return shade(light.l + (wasDark.l - wasLight.l), chroma, light.h);
}

export const contrast = (one: string, two: string): number => wcagContrast(one, two) ?? 21;
export const isReadable = (text: string, behind: string): boolean => contrast(text, behind) >= READABLE;

export function readableOn(behind: string, wanted: string): string {
	const colour = oklch(wanted);
	const isLight = (oklch(behind)?.l ?? 1) > 0.6;
	for (let step = 1; colour && step <= 20; step++) {
		const next = shade(limit(colour.l + (isLight ? -0.04 : 0.04) * step, 0.08, 1), colour.c, colour.h);
		if (isReadable(next, behind)) return next;
	}
	const [light, dark] = ['#ffffff', '#111111'];
	return contrast(light, behind) > contrast(dark, behind) ? light : dark;
}

export type Pair = { text: string; behind: string; side: 'light' | 'dark'; better: string };

export function hardToRead({ colours, names }: Pick<Theme, 'colours' | 'names'>): Pair[] {
	const of = (name: string | undefined) => colours.find((colour) => colour.name === name);
	const pairs = [
		[names.foreground, names.background],
		[names['on-primary'], names.primary],
		[names['on-card'] ?? names.foreground, names.card],
	];
	return pairs.flatMap(([text, behind]) => {
		const [front, back] = [of(text), of(behind)];
		if (!front || !back) return [];
		return (['light', 'dark'] as const).flatMap((side) => {
			const [one, two] = [front[side], back[side]];
			return one && two && !isReadable(one, two) ? [{ text: front.name, behind: back.name, side, better: readableOn(two, one) }] : [];
		});
	});
}

export function withSet(theme: Theme, set: ThemeSet): Theme {
	return {
		...theme,
		colours: theme.colours.map((colour) => ({ ...colour, ...set.colours?.[colour.name] })),
		radius: theme.radius && set.radius ? { ...theme.radius, value: set.radius } : theme.radius,
		fonts: {
			body: theme.fonts.body && set.body ? { ...theme.fonts.body, value: fontStack(set.body) } : theme.fonts.body,
			heading: theme.fonts.heading && set.heading ? { ...theme.fonts.heading, value: fontStack(set.heading) } : theme.fonts.heading,
		},
	};
}

const HEX = /^#[0-9a-f]{6}$/;
const HSL_CHANNELS = /^-?[\d.]+(deg)?\s+[\d.]+%\s+[\d.]+%$/;
const rounded = (value: number, places: number) => String(Number(value.toFixed(places)));

export const isHslChannels = (value: string): boolean => HSL_CHANNELS.test(value.trim());

export function hexOf(value: string): string | null {
	const colour = value.trim();
	return formatHex(isHslChannels(colour) ? `hsl(${colour})` : colour) ?? null;
}

export function writtenLike(before: string, hex: string): string {
	if (isHslChannels(before)) {
		const { h = 0, s, l } = converter('hsl')(hex) ?? { s: 0, l: 0 };
		return `${rounded(h, 1)} ${rounded(s * 100, 1)}% ${rounded(l * 100, 1)}%`;
	}
	if (/^oklch\(/i.test(before.trim())) {
		const { l = 0, c = 0, h = 0 } = oklch(hex) ?? {};
		return `oklch(${rounded(l * 100, 1)}% ${rounded(c, 3)} ${rounded(h, 1)})`;
	}
	return hex;
}

export function readThemeSet(value: unknown): ThemeSet | null {
	if (!value || typeof value !== 'object') return null;
	const { colours, radius, body, heading } = value as Record<string, unknown>;
	const pairs = Object.entries((colours && typeof colours === 'object' ? colours : {}) as Record<string, { light?: unknown; dark?: unknown } | null>);
	const isHex = (one: unknown): one is string => typeof one === 'string' && HEX.test(one);
	if (pairs.length > 40 || !pairs.every(([name, pair]) => /^[a-z][\w-]{0,60}$/i.test(name) && isHex(pair?.light) && (pair?.dark === null || isHex(pair?.dark)))) return null;
	if (radius !== undefined && !CORNERS.some((corner) => corner.value === radius)) return null;
	if ((body !== undefined && !isFont(body)) || (heading !== undefined && !isFont(heading))) return null;
	if (pairs.length === 0 && radius === undefined && body === undefined && heading === undefined) return null;
	return {
		...(pairs.length > 0 && { colours: Object.fromEntries(pairs) as ThemeSet['colours'] }),
		...(radius !== undefined && { radius: radius as string }),
		...(body !== undefined && { body: body as string }),
		...(heading !== undefined && { heading: heading as string }),
	};
}

const block = (wrap: string[], lines: string[]): string => (lines.length === 0 ? '' : `${wrap.join('{')}{${lines.join('')}}${'}'.repeat(wrap.length - 1)}`);

const CHANNELS = '0 0% 0%';

export function themeCss(theme: Theme, set: ThemeSet): string {
	const written = (name: string, hex: string) => (theme.channels.includes(name) ? writtenLike(CHANNELS, hex) : hex);
	const say = (name: string, value: string) => `--${name}:${value} !important;`;
	const colours = Object.entries(set.colours ?? {});
	const light = colours.map(([name, pair]) => say(name, written(name, pair.light)));
	const dark = colours.flatMap(([name, pair]) => (pair.dark ? [say(name, written(name, pair.dark))] : []));
	if (theme.radius && set.radius) light.push(say(theme.radius.name, set.radius));
	const fonts = [
		[theme.fonts.body, set.body],
		[theme.fonts.heading, set.heading],
	] as const;
	for (const [font, value] of fonts) if (font && value) light.push(say(font.name, fontStack(value)));
	const imports = [...new Set([set.body, set.heading])].flatMap((font) => (font ? [fontImport(font)] : []));
	return [...imports, block(theme.wrap.light, light), theme.wrap.dark ? block(theme.wrap.dark, dark) : ''].join('');
}
