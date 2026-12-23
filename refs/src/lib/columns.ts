export const COLUMNS_COOKIE = 'refs_columns';
export const COLUMNS_CHANGED = 'refs:columns';
export const ROWS_PER_COLUMN_WIDTH = 24;
export const GAP_SHARE = 0.045;

const CHOICES = { wide: [3, 4, 5, 6], phone: [1, 2] } as const;
const TALLEST = 2;
const FLATTEST = 1 / 2.4;
const NOTE = 1 / 1.6;

export type Screen = keyof typeof CHOICES;
export type Columns = Record<Screen, number>;

export const DEFAULT_COLUMNS: Columns = { wide: 4, phone: 2 };

const isChoice = (screen: Screen, count: number) => (CHOICES[screen] as readonly number[]).includes(count);

export function readColumns(saved: string | undefined): Columns {
	const [wide, phone, ...rest] = (saved ?? '').split('.').map(Number);
	return !rest.length && isChoice('wide', wide) && isChoice('phone', phone) ? { wide, phone } : DEFAULT_COLUMNS;
}

export const writeColumns = ({ wide, phone }: Columns): string => `${wide}.${phone}`;

export function nextColumns(screen: Screen, count: number): number {
	const choices: readonly number[] = CHOICES[screen];
	return choices[(choices.indexOf(count) + 1) % choices.length];
}

export function rowSpan(width: number | null, height: number | null): number {
	const tallness = width && height ? Math.min(TALLEST, Math.max(FLATTEST, height / width)) : NOTE;
	return Math.round(ROWS_PER_COLUMN_WIDTH * (tallness + GAP_SHARE));
}
