export const BOARD = { width: 1920, height: 1080 };
export const LONGEST_BOARD_TITLE = 80;
export const FIRST_TITLE = 'new direction';
export const TITLE = { left: 24, top: 24, width: 560, size: 44 };
export const CORNER = 8;

type Size = { width: number; height: number };
export type Slot = Size & { x: number; y: number };
export type Focus = { x: number; y: number };
export type DesignTile = Focus & { ref: string };
export type ColourTile = { colour: string };
export type Tile = DesignTile | ColourTile;
export type TemplateKey = 'six' | 'twelve' | 'rising' | 'corner';
export type Layout = { template: TemplateKey; tiles: (Tile | null)[] };
export type Sizes = Record<string, Size>;

const TALL = 1.6;

const slotsOf = (boxes: [x: number, y: number, width: number, height: number][]): Slot[] => boxes.map(([x, y, width, height]) => ({ x, y, width, height }));

export const TEMPLATES: { key: TemplateKey; label: string; slots: Slot[] }[] = [
	{
		key: 'six',
		label: '6 designs',
		slots: slotsOf([
			[24, 616, 460, 440],
			[492, 400, 460, 656],
			[960, 24, 460, 360],
			[960, 392, 460, 664],
			[1428, 24, 468, 588],
			[1428, 620, 468, 436],
		]),
	},
	{
		key: 'twelve',
		label: '12 designs',
		slots: slotsOf([
			[24, 640, 300, 416],
			[332, 400, 300, 324],
			[332, 732, 300, 324],
			[640, 400, 300, 240],
			[640, 648, 300, 408],
			[948, 24, 300, 508],
			[948, 540, 300, 516],
			[1256, 24, 316, 360],
			[1256, 392, 316, 664],
			[1580, 24, 316, 220],
			[1580, 252, 316, 448],
			[1580, 708, 316, 348],
		]),
	},
	{
		key: 'rising',
		label: '23 designs, rising',
		slots: slotsOf([
			[24, 532, 267, 262],
			[24, 802, 267, 254],
			[299, 401, 268, 249],
			[299, 658, 268, 202],
			[299, 868, 268, 188],
			[575, 389, 161, 330],
			[575, 727, 161, 329],
			[613, 24, 86, 357],
			[707, 24, 260, 163],
			[707, 195, 260, 186],
			[744, 389, 305, 258],
			[744, 655, 305, 205],
			[744, 868, 305, 188],
			[975, 24, 202, 357],
			[1057, 389, 457, 258],
			[1057, 655, 246, 119],
			[1057, 782, 246, 274],
			[1185, 24, 329, 357],
			[1311, 655, 348, 209],
			[1311, 872, 348, 184],
			[1522, 24, 374, 224],
			[1522, 256, 374, 391],
			[1667, 655, 229, 401],
		]),
	},
	{
		key: 'corner',
		label: '23 designs, open corner',
		slots: slotsOf([
			[24, 320, 267, 359],
			[24, 687, 267, 369],
			[299, 320, 268, 330],
			[299, 658, 268, 200],
			[299, 866, 268, 190],
			[575, 320, 161, 399],
			[575, 727, 161, 329],
			[744, 24, 305, 357],
			[744, 389, 305, 258],
			[744, 655, 305, 205],
			[744, 868, 305, 188],
			[1057, 24, 195, 357],
			[1057, 389, 195, 258],
			[1057, 655, 195, 119],
			[1057, 782, 246, 274],
			[1260, 24, 254, 443],
			[1260, 475, 165, 299],
			[1311, 782, 172, 274],
			[1433, 475, 224, 225],
			[1491, 708, 405, 348],
			[1522, 24, 374, 194],
			[1522, 226, 374, 241],
			[1665, 475, 231, 225],
		]),
	},
];

const BY_SIZE: TemplateKey[] = ['six', 'twelve', 'rising'];

export const isTemplate = (key: unknown): key is TemplateKey => TEMPLATES.some((template) => template.key === key);
export const slotsIn = (key: TemplateKey): Slot[] => TEMPLATES.find((template) => template.key === key)!.slots;
export const templateFor = (count: number): TemplateKey | null => BY_SIZE.find((key) => slotsIn(key).length >= count) ?? null;
export const isDesign = (tile: Tile | null): tile is DesignTile => tile !== null && 'ref' in tile;
export const refsOn = (tiles: (Tile | null)[]): string[] => tiles.filter(isDesign).map(({ ref }) => ref);

export function firstFocus({ width, height }: Size): Focus {
	return { x: 0.5, y: height / width > TALL ? 0 : 0.5 };
}

const misfit = (size: Size, slot: Slot) => Math.abs(Math.log(size.width / size.height / (slot.width / slot.height)));

export function arrange(given: (ColourTile | ({ ref: string } & Partial<Focus>))[], sizes: Sizes, template: TemplateKey): (Tile | null)[] {
	const slots = slotsIn(template);
	const tiles: (Tile | null)[] = slots.map(() => null);
	const largest = slots
		.map((slot, at) => ({ at, area: slot.width * slot.height }))
		.sort((a, b) => b.area - a.area)
		.slice(0, given.length);
	const pairs = given
		.flatMap((tile, from) => largest.map(({ at }) => ({ from, at, cost: 'ref' in tile ? misfit(sizes[tile.ref], slots[at]) : Infinity })))
		.sort((a, b) => a.cost - b.cost || a.from - b.from || a.at - b.at);
	const placed = new Set<number>();
	for (const { from, at } of pairs) {
		if (placed.has(from) || tiles[at]) continue;
		const tile = given[from];
		tiles[at] = 'ref' in tile ? { ...firstFocus(sizes[tile.ref]), ...tile } : tile;
		placed.add(from);
	}
	return tiles;
}

export function withTemplate({ tiles }: Layout, template: TemplateKey, sizes: Sizes): Layout | null {
	const used = tiles.filter((tile) => tile !== null);
	return used.length > slotsIn(template).length ? null : { template, tiles: arrange(used, sizes, template) };
}

export function swapTiles(tiles: (Tile | null)[], a: number, b: number): (Tile | null)[] {
	return tiles.with(a, tiles[b]).with(b, tiles[a]);
}

export function putDesign(tiles: (Tile | null)[], at: number, ref: string, sizes: Sizes): (Tile | null)[] {
	const from = tiles.findIndex((tile) => isDesign(tile) && tile.ref === ref);
	return from < 0 ? tiles.with(at, { ref, ...firstFocus(sizes[ref]) }) : swapTiles(tiles, from, at);
}

export const addDesigns = (layout: Layout, refs: string[], sizes: Sizes): Layout | null =>
	refs.reduce<Layout | null>((filled, ref) => filled && addDesign(filled, ref, sizes), layout);

function addDesign(layout: Layout, ref: string, sizes: Sizes): Layout | null {
	if (refsOn(layout.tiles).includes(ref)) return layout;
	const slots = slotsIn(layout.template);
	const [best] = slots
		.map((slot, at) => ({ at, cost: misfit(sizes[ref], slot) }))
		.filter(({ at }) => !layout.tiles[at])
		.sort((a, b) => a.cost - b.cost);
	if (best) return { ...layout, tiles: layout.tiles.with(best.at, { ref, ...firstFocus(sizes[ref]) }) };
	const bigger = templateFor(slots.length + 1);
	return bigger && withTemplate({ ...layout, tiles: [...layout.tiles, { ref, ...firstFocus(sizes[ref]) }] }, bigger, sizes);
}

export function coverCrop(size: Size, slot: Size, focus: Focus): { left: number; top: number } & Size {
	const scale = Math.min(size.width / slot.width, size.height / slot.height);
	const width = Math.max(1, Math.round(slot.width * scale));
	const height = Math.max(1, Math.round(slot.height * scale));
	return { left: Math.round((size.width - width) * focus.x), top: Math.round((size.height - height) * focus.y), width, height };
}

const slide = (share: number, by: number, room: number) => (room > 0 ? Math.min(1, Math.max(0, share - by / room)) : share);

export function slideFocus(focus: Focus, by: Focus, size: Size, slot: Size): Focus {
	const scale = Math.max(slot.width / size.width, slot.height / size.height);
	return { x: slide(focus.x, by.x, size.width * scale - slot.width), y: slide(focus.y, by.y, size.height * scale - slot.height) };
}

export function wrapWords(words: string, fits: (line: string) => boolean): string[] {
	const lines: string[] = [];
	for (const word of words.split(/\s+/).filter(Boolean)) {
		const joined = lines.length ? `${lines.at(-1)} ${word}` : word;
		if (lines.length && fits(joined)) lines[lines.length - 1] = joined;
		else {
			lines.push('');
			for (const letter of word) {
				if (lines.at(-1) && !fits(lines.at(-1) + letter)) lines.push('');
				lines[lines.length - 1] += letter;
			}
		}
	}
	return lines;
}
