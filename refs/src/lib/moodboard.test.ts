import { describe, expect, it } from 'vitest';
import { addDesigns, arrange, BOARD, coverCrop, putDesign, refsOn, slideFocus, swapTiles, TEMPLATES, templateFor, withTemplate, wrapWords, type Layout, type Sizes } from './moodboard';

const sizes: Sizes = Object.fromEntries(Array.from({ length: 40 }, (_, i) => [`r${i}`, i % 2 ? { width: 1600, height: 900 } : { width: 736, height: 1300 }]));
const ids = (count: number) => Array.from({ length: count }, (_, i) => `r${i}`);
const boardOf = (count: number): Layout => ({ template: templateFor(count)!, tiles: arrange(ids(count).map((ref) => ({ ref })), sizes, templateFor(count)!) });

describe('the templates', () => {
	it.each(TEMPLATES.map((template) => [template.key, template] as const))('%s keeps every place on the board, apart from the others and clear of the title', (_, { slots }) => {
		const title = { x: 0, y: 0, width: 590, height: 200 };
		const boxes = [title, ...slots];
		for (const [i, a] of boxes.entries()) {
			expect(a.x >= 0 && a.y >= 0 && a.x + a.width <= BOARD.width && a.y + a.height <= BOARD.height).toBe(true);
			for (const b of boxes.slice(i + 1)) expect(a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y).toBe(true);
		}
	});

	it('picks the smallest one that holds every design', () => {
		expect([1, 6, 7, 12, 13, 23].map((count) => templateFor(count))).toEqual(['six', 'six', 'twelve', 'twelve', 'rising', 'rising']);
		expect(templateFor(24)).toBeNull();
	});
});

describe('arranging', () => {
	it('places every design once, wide ones in wide places', () => {
		const { tiles, template } = boardOf(23);
		const { slots } = TEMPLATES.find(({ key }) => key === template)!;
		expect(refsOn(tiles).sort()).toEqual(ids(23).sort());
		const widest = slots.map((slot, i) => [slot.width / slot.height, i]).sort(([a], [b]) => b - a)[0][1];
		const placed = tiles[widest];
		expect(placed && 'ref' in placed && sizes[placed.ref].width).toBe(1600);
	});

	it('shows the top of a tall page and the middle of anything else', () => {
		const [tall, wide] = arrange([{ ref: 'tall' }, { ref: 'wide' }], { tall: { width: 1440, height: 7000 }, wide: { width: 1600, height: 900 } }, 'six').filter(Boolean).sort((a) => ('ref' in a! && a.ref === 'tall' ? -1 : 1));
		expect([tall, wide]).toEqual([{ ref: 'tall', x: 0.5, y: 0 }, { ref: 'wide', x: 0.5, y: 0.5 }]);
	});

	it('keeps colours and crops when the template changes, and refuses one that is too small', () => {
		const start = boardOf(6);
		const cropped = { ...start, tiles: start.tiles.map((tile) => (tile && 'ref' in tile && tile.ref === 'r3' ? { ...tile, y: 0.9 } : tile)) };
		const next = withTemplate({ ...cropped, tiles: [...cropped.tiles.slice(0, 6)] }, 'corner', sizes)!;
		expect(next.tiles).toHaveLength(23);
		expect(next.tiles).toContainEqual({ ref: 'r3', x: 0.5, y: 0.9 });
		expect(withTemplate(boardOf(12), 'six', sizes)).toBeNull();
		const colour = withTemplate({ template: 'six', tiles: [{ colour: '#0c7544' }, null, null, null, null, null] }, 'twelve', sizes)!;
		expect(colour.tiles).toContainEqual({ colour: '#0c7544' });
	});
});

describe('changing', () => {
	it('swaps two places', () => {
		const { tiles } = boardOf(6);
		const swapped = swapTiles(tiles, 0, 5);
		expect([swapped[0], swapped[5]]).toEqual([tiles[5], tiles[0]]);
		expect(swapped.slice(1, 5)).toEqual(tiles.slice(1, 5));
	});

	it('adds to an empty place, moves up to a bigger template when full, and stops at 23', () => {
		const five = addDesigns(boardOf(5), ['r5'], sizes)!;
		expect([five.template, refsOn(five.tiles).length]).toEqual(['six', 6]);
		const seven = addDesigns(five, ['r6'], sizes)!;
		expect([seven.template, refsOn(seven.tiles).length]).toEqual(['twelve', 7]);
		expect(addDesigns(seven, ['r6'], sizes)).toEqual(seven);
		expect(refsOn(addDesigns(seven, ['r7', 'r8', 'r20'], sizes)!.tiles)).toHaveLength(10);
		expect(addDesigns(boardOf(23), ['r30'], sizes)).toBeNull();
	});

	it('puts a design in a chosen place, and moves it when it is on the board already', () => {
		const { tiles } = boardOf(6);
		expect(putDesign(tiles, 2, 'r9', sizes)).toEqual(tiles.with(2, { ref: 'r9', x: 0.5, y: 0.5 }));
		const at = tiles.findIndex((tile) => tile && 'ref' in tile && tile.ref === 'r4');
		expect(putDesign(tiles, at ? 0 : 1, 'r4', sizes)).toEqual(swapTiles(tiles, at, at ? 0 : 1));
	});

	it('slides a picture inside its place, never past its edge', () => {
		const [size, slot] = [{ width: 100, height: 400 }, { width: 100, height: 200 }];
		expect(slideFocus({ x: 0.5, y: 0.5 }, { x: 30, y: -50 }, size, slot)).toEqual({ x: 0.5, y: 0.75 });
		expect(slideFocus({ x: 0.5, y: 0.5 }, { x: 0, y: 900 }, size, slot)).toEqual({ x: 0.5, y: 0 });
	});
});

describe('coverCrop', () => {
	it('cuts the part that fills the place, where the focus says', () => {
		expect(coverCrop({ width: 1000, height: 3000 }, { width: 200, height: 200 }, { x: 0.5, y: 0 })).toEqual({ left: 0, top: 0, width: 1000, height: 1000 });
		expect(coverCrop({ width: 1000, height: 3000 }, { width: 200, height: 200 }, { x: 0.5, y: 1 })).toEqual({ left: 0, top: 2000, width: 1000, height: 1000 });
		expect(coverCrop({ width: 2000, height: 1000 }, { width: 100, height: 100 }, { x: 0.5, y: 0.5 })).toEqual({ left: 500, top: 0, width: 1000, height: 1000 });
	});
});

describe('wrapWords', () => {
	it('starts a new line when the next word does not fit, and breaks a word longer than a line', () => {
		const fits = (line: string) => line.length <= 10;
		expect(wrapWords('direction one - soft fog', fits)).toEqual(['direction', 'one - soft', 'fog']);
		expect(wrapWords('kebhinnekaan ya', fits)).toEqual(['kebhinneka', 'an ya']);
		expect(wrapWords('', fits)).toEqual([]);
	});
});
