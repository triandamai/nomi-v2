import { describe, expect, it } from 'vitest';
import { applyDrawing, newestElement, stillBeingDrawn, withLiveArtboards, type DesignDrawingEvent } from './liveDrawing';

const nav = { id: 'd1-nav', type: 'frame', children: [] };
const headline = { id: 'd1-headline', type: 'text', content: 'Kopi pagi, siap diambil' };
const price = { id: 'd1-price', type: 'text', content: 'Rp 18.000' };

function drew(step: number, parts: DesignDrawingEvent['parts'], over: Partial<DesignDrawingEvent> = {}): DesignDrawingEvent {
	return { kind: 'DesignDrawing', version: 3, direction_id: 'editorial', screen_id: 'design-1', step, parts, ...over };
}

const opened = drew(1, [{ path: [], node: { id: 'design-1', type: 'frame', children: [] } }], { variables: { 'd1-ink': { type: 'color', value: '#111827' } } });

describe('applyDrawing', () => {
	it('puts each part where it belongs', () => {
		let live = applyDrawing(null, opened);
		live = applyDrawing(live, drew(2, [{ path: [0], node: nav }, { path: [1], node: headline }]));
		live = applyDrawing(live, drew(3, [{ path: [0, 0], node: price }]));
		expect(live.artboards['design-1'].frame.children).toEqual([{ ...nav, children: [price] }, headline]);
		expect(live.artboards['design-1'].variables).toEqual({ 'd1-ink': { type: 'color', value: '#111827' } });
	});

	it('leaves the previous drawing untouched', () => {
		const before = applyDrawing(null, opened);
		applyDrawing(before, drew(2, [{ path: [0], node: nav }]));
		expect(before.artboards['design-1'].frame.children).toEqual([]);
	});

	it('waits for the whole artboard after a missed step', () => {
		let live = applyDrawing(null, opened);
		live = applyDrawing(live, drew(3, [{ path: [1], node: headline }]));
		expect(live.artboards['design-1'].frame.children).toEqual([]);
		live = applyDrawing(live, drew(4, [{ path: [2], node: price }]));
		expect(live.artboards['design-1'].frame.children).toEqual([]);
		live = applyDrawing(live, drew(10, [{ path: [], node: { id: 'design-1', type: 'frame', children: [nav, headline] } }]));
		expect(live.artboards['design-1'].frame.children).toHaveLength(2);
	});

	it('shows nothing for a device that joined midway until the whole artboard comes', () => {
		expect(applyDrawing(null, drew(5, [{ path: [4], node: headline }])).artboards).toEqual({});
	});

	it('starts clean for a newer version and ignores an older one', () => {
		const first = applyDrawing(null, opened);
		const second = applyDrawing(first, drew(1, [{ path: [], node: { id: 'design-2', type: 'frame' } }], { version: 4, screen_id: 'design-2', direction_id: 'swiss' }));
		expect(Object.keys(second.artboards)).toEqual(['design-2']);
		expect(applyDrawing(second, drew(2, [{ path: [0], node: nav }]))).toBe(second);
	});

	it('points at the newest element, and stays with one design for a while', () => {
		const swiss = { screen_id: 'design-2', direction_id: 'swiss' };
		let live = applyDrawing(null, opened);
		live = applyDrawing(live, drew(2, [{ path: [0], node: { ...nav, children: [price] } }]));
		expect(live.pen?.screenId).toBe('design-1');
		expect(newestElement(live, null)).toEqual(price);
		live = applyDrawing(live, drew(1, [{ path: [], node: { id: 'design-2', type: 'frame', children: [] } }], swiss));
		expect(live.pen?.screenId).toBe('design-1');
	});

	it('moves on to the next design even when the one it was on is finished', () => {
		const swiss = { screen_id: 'design-2', direction_id: 'swiss' };
		let live = applyDrawing(applyDrawing(null, opened), drew(1, [{ path: [], node: { id: 'design-2', type: 'frame', children: [] } }], swiss));
		for (let step = 2; step < 30; step += 1) live = applyDrawing(live, drew(step, [{ path: [step - 2], node: price }], swiss));
		expect(live.pen?.screenId).toBe('design-2');
		expect(newestElement(live, null)).toEqual(price);
	});
});

describe('newestElement', () => {
	const swiss = { screen_id: 'design-2', direction_id: 'swiss' };
	const both = applyDrawing(
		applyDrawing(applyDrawing(null, opened), drew(1, [{ path: [], node: { id: 'design-2', type: 'frame', children: [price] } }], swiss)),
		drew(2, [{ path: [0], node: headline }]),
	);

	it('follows the pen, or the design on screen when only one is shown', () => {
		expect(newestElement(both, null)).toEqual(headline);
		expect(newestElement(both, 'design-2')).toEqual(price);
		expect(newestElement(both, 'design-3')).toBeNull();
	});

	it('leaves a finished design for one that is still being drawn', () => {
		const left = stillBeingDrawn(both, ['swiss']);
		expect(newestElement(left, null)).toEqual(price);
		expect(newestElement(left, 'design-1')).toBeNull();
		expect(newestElement(stillBeingDrawn(both, []), null)).toBeNull();
	});
});

describe('withLiveArtboards', () => {
	const saved = JSON.stringify({
		version: '1.0',
		variables: { 'd2-ink': { type: 'color', value: '#000000' } },
		children: [
			{ id: 'design-1', type: 'frame', x: 0, children: [{ id: 'design-1-name', type: 'text' }] },
			{ id: 'design-2', type: 'frame', x: 1360, children: [{ id: 'd2-done', type: 'text' }] },
		],
	});
	const live = applyDrawing(applyDrawing(null, opened), drew(2, [{ path: [0], node: headline }]));

	it('shows what is drawn so far in place of the empty artboard', () => {
		const doc = JSON.parse(withLiveArtboards(saved, live, 3, ['editorial'])!);
		expect(doc.children[0].children).toEqual([headline]);
		expect(doc.children[1].children[0].id).toBe('d2-done');
		expect(Object.keys(doc.variables)).toEqual(['d2-ink', 'd1-ink']);
	});

	it('shows the saved design once it is finished, or when the version is another one', () => {
		expect(withLiveArtboards(saved, live, 3, [])).toBe(saved);
		expect(withLiveArtboards(saved, live, 2, ['editorial'])).toBe(saved);
		expect(withLiveArtboards(null, live, 3, ['editorial'])).toBeNull();
		expect(withLiveArtboards(saved, null, 3, ['editorial'])).toBe(saved);
		expect(withLiveArtboards('not json', live, 3, ['editorial'])).toBe('not json');
	});
});
