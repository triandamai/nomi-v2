export const SCREENS = ['all', 'phone', 'large'] as const;
export type Screens = (typeof SCREENS)[number];

export const STYLE_IDS = ['color', 'background', 'size', 'weight', 'align', 'radius', 'padding', 'gap', 'border', 'show'] as const;
export type StyleId = (typeof STYLE_IDS)[number];

export type Shape = { control: boolean; row: boolean };
export type Css = Record<string, string>;
export type Choice = { id: string; classes: (shape: Shape) => string[]; css: (shape: Shape, palette?: Css) => Css };

const HEX = /^#[0-9a-f]{6}$/;
const TOKEN = /^[a-z][a-z0-9-]{0,40}$/;
const PLAIN_COLOURS: Record<string, string> = { white: '#ffffff', black: '#000000', transparent: 'transparent' };

const SIZES: [string, number, number][] = [
	['xs', 12, 16],
	['sm', 14, 20],
	['base', 16, 24],
	['lg', 18, 28],
	['xl', 20, 28],
	['2xl', 24, 32],
	['3xl', 30, 36],
	['4xl', 36, 40],
	['5xl', 48, 48],
	['6xl', 60, 60],
	['7xl', 72, 72],
];
const WEIGHTS: [string, number][] = [
	['normal', 400],
	['medium', 500],
	['semibold', 600],
	['bold', 700],
];
const RADII: [string, number][] = [
	['none', 0],
	['sm', 4],
	['md', 6],
	['lg', 8],
	['xl', 12],
	['2xl', 16],
	['full', 9999],
];
const SPACES = [0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20];
const BORDERS: [string, number][] = [
	['none', 0],
	['thin', 1],
	['thick', 2],
];

const px = (value: number) => `${value}px`;
const rem = (steps: number) => `${steps * 4}px`;
const half = (steps: number) => SPACES.reduce((best, one) => (Math.abs(one - steps / 2) < Math.abs(best - steps / 2) ? one : best), 0);

function paint(prefix: 'text' | 'bg', property: 'color' | 'background-color', value: string): Choice | null {
	const name = HEX.test(value) ? `[${value}]` : TOKEN.test(value) ? value : null;
	if (!name) return null;
	const shownIn = (palette?: Css) => (HEX.test(value) ? value : (PLAIN_COLOURS[value] ?? palette?.[value] ?? `var(--color-${value}, var(--${value}))`));
	return {
		id: value,
		classes: ({ control }) => (prefix === 'bg' && control && value !== 'transparent' ? [`bg-${name}`, `hover:bg-${name}/90`] : [`${prefix}-${name}`]),
		css: (_shape, palette) => ({ [property]: shownIn(palette), ...(prefix === 'bg' && { 'background-image': 'none' }) }),
	};
}

const CHOICES: Record<Exclude<StyleId, 'color' | 'background'>, Choice[]> = {
	size: SIZES.map(([id, size, line]) => ({ id, classes: () => [`text-${id}`], css: () => ({ 'font-size': px(size), 'line-height': px(line) }) })),
	weight: WEIGHTS.map(([id, weight]) => ({ id, classes: () => [`font-${id}`], css: () => ({ 'font-weight': String(weight) }) })),
	align: ['left', 'center', 'right'].map((id) => ({ id, classes: () => [`text-${id}`], css: () => ({ 'text-align': id }) })),
	radius: RADII.map(([id, size]) => ({ id, classes: () => [`rounded-${id}`], css: () => ({ 'border-radius': id === 'none' || id === 'full' ? px(size) : `var(--radius-${id}, ${px(size)})` }) })),
	padding: SPACES.map((steps) => ({
		id: String(steps),
		classes: ({ control }) => (control ? [`px-${steps}`, `py-${half(steps)}`, 'h-auto'] : [`p-${steps}`]),
		css: ({ control }): Css => (control ? { 'padding-inline': rem(steps), 'padding-block': rem(half(steps)), height: 'auto' } : { padding: rem(steps) }),
	})),
	gap: SPACES.map((steps) => ({ id: String(steps), classes: ({ row }) => [row ? `gap-${steps}` : `space-y-${steps}`], css: ({ row }): Css => (row ? { gap: rem(steps) } : { '--nomi-between': rem(steps) }) })),
	border: BORDERS.map(([id, size]) => ({ id, classes: () => [size === 1 ? 'border' : `border-${size}`], css: () => ({ 'border-width': px(size), 'border-style': size ? 'solid' : 'none' }) })),
	show: [
		{ id: 'yes', classes: () => [], css: () => ({}) },
		{ id: 'no', classes: () => ['hidden'], css: () => ({ display: 'none' }) },
	],
};

export const isStyle = (value: unknown): value is StyleId => STYLE_IDS.some((id) => id === value);
export const isScreens = (value: unknown): value is Screens => SCREENS.some((one) => one === value);

export function choiceOf(id: StyleId, value: string): Choice | null {
	if (id === 'color') return paint('text', 'color', value);
	if (id === 'background') return paint('bg', 'background-color', value);
	return CHOICES[id].find((choice) => choice.id === value) ?? null;
}

export const choicesOf = (id: Exclude<StyleId, 'color' | 'background'>): string[] => CHOICES[id].map((choice) => choice.id);

export const sizeInPx = (id: string): number => SIZES.find(([one]) => one === id)?.[1] ?? 16;
export const cornerInPx = (id: string): number => RADII.find(([one]) => one === id)?.[1] ?? 0;
export const spaceInPx = (id: string): number => Number(id) * 4;

const nearest = (all: [string, number][], value: number): string => all.reduce((best, one) => (Math.abs(one[1] - value) < Math.abs(best[1] - value) ? one : best))[0];
const number = (value: string | undefined): number => Number.parseFloat(value ?? '') || 0;

export function currentOf(id: Exclude<StyleId, 'color' | 'background' | 'show'>, looks: Record<string, string>): string {
	switch (id) {
		case 'size':
			return nearest(SIZES.map(([name, size]) => [name, size]), number(looks['font-size']) || 16);
		case 'weight':
			return nearest(WEIGHTS, number(looks['font-weight']) || 400);
		case 'align': {
			const align = looks['text-align'];
			return align === 'center' ? 'center' : align === 'right' || align === 'end' ? 'right' : 'left';
		}
		case 'radius':
			return number(looks['border-radius']) >= 24 || looks['border-radius'] === '50%' ? 'full' : nearest(RADII.slice(0, -1), number(looks['border-radius']));
		case 'padding':
			return nearest(SPACES.map((steps) => [String(steps), steps * 4]), number(looks['padding-left']));
		case 'gap':
			return nearest(SPACES.map((steps) => [String(steps), steps * 4]), number(looks['row-gap']));
		case 'border':
			return nearest(BORDERS, number(looks['border-top-width']));
	}
}

export const shapeOf = (tag: string, looks: Record<string, string>): Shape => ({ control: /^(button|a)$/i.test(tag) && /flex|block/.test(looks.display ?? '') ? true : /^button$/i.test(tag), row: /flex|grid/.test(looks.display ?? '') });
