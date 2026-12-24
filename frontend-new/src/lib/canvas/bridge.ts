export type Spot = { path: string; line: number; column: number };
export type Place = (Spot & { usedAt?: Spot[] }) | { page: string; nodes: number[] } | { path: string; find: { tag: string; classes: string; text: string } };

export const KINDS = ['button', 'link', 'heading', 'text', 'image', 'video', 'icon', 'field', 'list', 'item', 'nav', 'header', 'footer', 'form', 'table', 'card', 'part'] as const;
export type Kind = (typeof KINDS)[number];

export type Picked = {
	key: string;
	at: Place | null;
	nth: number;
	repeats: number;
	tag: string;
	kind: Kind;
	name: string;
	text: string | null;
	classes: string;
	href: string | null;
	src: string | null;
	alt: string | null;
	looks: Record<string, string>;
	outer: boolean;
	order: { index: number; count: number } | null;
	byKey: boolean;
	selector: string;
	page: string;
};

export type Layer = { key: string; kind: Kind; name: string; depth: number; count: number; hidden: boolean };

type Raw = Record<string, unknown>;

const record = (value: unknown): Raw | null => (value && typeof value === 'object' && !Array.isArray(value) ? (value as Raw) : null);
const words = (value: unknown, most: number): string => (typeof value === 'string' ? value.slice(0, most) : '');
const wordsOrNone = (value: unknown, most: number): string | null => (typeof value === 'string' ? value.slice(0, most) : null);
const count = (value: unknown, least: number): number => (typeof value === 'number' && Number.isFinite(value) ? Math.max(least, Math.floor(value)) : least);
const kind = (value: unknown): Kind => KINDS.find((one) => one === value) ?? 'part';
const of = (raw: unknown, type: string): Raw | null => {
	const message = record(raw);
	return message?.type === type ? message : null;
};

function readSpot(value: unknown): Spot | null {
	const raw = record(value);
	const path = words(raw?.path, 300);
	return raw && path && typeof raw.line === 'number' ? { path, line: count(raw.line, 1), column: count(raw.column, 0) } : null;
}

export function readPlace(value: unknown): Place | null {
	const raw = record(value);
	if (!raw) return null;
	if (Array.isArray(raw.nodes)) return { page: words(raw.page, 300) || '/', nodes: raw.nodes.slice(0, 60).map((node) => count(node, 0)) };
	const find = record(raw.find);
	if (find) return { path: words(raw.path, 300), find: { tag: words(find.tag, 40), classes: words(find.classes, 600), text: words(find.text, 500) } };
	const spot = readSpot(raw);
	const usedAt = Array.isArray(raw.usedAt) ? raw.usedAt.slice(0, 6).map(readSpot).filter((one) => one !== null) : [];
	return spot && { ...spot, ...(usedAt.length > 0 && { usedAt }) };
}

export function readPicked(raw: unknown): Picked | null {
	const message = of(raw, 'nomi:element-selected');
	const key = words(message?.key, 20);
	if (!message || !key) return null;
	const order = record(message.order);
	const looks = Object.entries(record(message.looks) ?? {}).slice(0, 20).map(([name, value]) => [name, words(value, 120)]);
	return {
		key,
		at: readPlace(message.at),
		nth: count(message.nth, 0),
		repeats: count(message.repeats, 1),
		tag: words(message.tag, 40) || 'div',
		kind: kind(message.kind),
		name: words(message.name, 60),
		text: wordsOrNone(message.text, 2000),
		classes: words(message.classes, 2000),
		href: wordsOrNone(message.href, 1000),
		src: wordsOrNone(message.src, 1000),
		alt: wordsOrNone(message.alt, 300),
		looks: Object.fromEntries(looks),
		outer: message.outer === true,
		order: order && typeof order.index === 'number' ? { index: count(order.index, 0), count: count(order.count, 1) } : null,
		byKey: message.byKey === true,
		selector: words(message.selector, 400),
		page: words(message.path, 300) || '/',
	};
}

export function readTyped(raw: unknown): { key: string; from: string; to: string } | null {
	const message = of(raw, 'nomi:text-typed');
	const key = words(message?.key, 20);
	const to = words(message?.to, 500);
	return message && key && to ? { key, from: words(message.from, 2000), to } : null;
}

export function readLayers(raw: unknown): { layers: Layer[]; colours: string[] } | null {
	const message = of(raw, 'nomi:layers');
	if (!message || !Array.isArray(message.layers)) return null;
	const layers = message.layers.slice(0, 400).flatMap((value) => {
		const row = record(value);
		const key = words(row?.key, 20);
		return row && key ? [{ key, kind: kind(row.kind), name: words(row.name, 60), depth: Math.min(12, count(row.depth, 0)), count: count(row.count, 1), hidden: row.hidden === true }] : [];
	});
	const colours = Array.isArray(message.colours) ? message.colours.slice(0, 8).map((colour) => words(colour, 60)).filter(Boolean) : [];
	return { layers, colours };
}

export type Where = Record<string, Place | null>;
const readWheres = (raw: Raw | null): Where => Object.fromEntries(Object.entries(raw ?? {}).slice(0, 400).map(([key, place]) => [key, readPlace(place)]));

export function readWhere(raw: unknown): { ask: string; spots: Where; past: Where } | null {
	const message = of(raw, 'nomi:where');
	const spots = record(message?.spots);
	return message && spots ? { ask: words(message.ask, 40), spots: readWheres(spots), past: readWheres(record(message.past)) } : null;
}

export function readDragged(raw: unknown): { key: string; steps: number } | null {
	const message = of(raw, 'nomi:dragged');
	const key = words(message?.key, 20);
	return key && Number.isInteger(message?.steps) && message?.steps !== 0 ? { key, steps: Math.max(-50, Math.min(50, message?.steps as number)) } : null;
}

export function readKey(raw: unknown): { key: string; shift: boolean; command: boolean } | null {
	const message = of(raw, 'nomi:canvas-key');
	return message ? { key: words(message.key, 20), shift: message.shift === true, command: message.command === true } : null;
}

export function readAsked(raw: unknown): string | null {
	return words(of(raw, 'nomi:text-asked')?.key, 20) || null;
}

export const isReady = (raw: unknown): boolean => of(raw, 'nomi:canvas-ready') !== null;
export const isCleared = (raw: unknown): boolean => of(raw, 'nomi:element-cleared') !== null;
