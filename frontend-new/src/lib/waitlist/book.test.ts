import { describe, expect, it } from 'vitest';
import { bindLeaves, curl, foldAngle, pagesInView, releaseTo, settle, slideAngle, stripe, turnedFor, type Point } from './book';

const pages = ['cover', 'opening', 'statement', 'why', 'answer', 'promises', 'promises-more', 'open', 'launch', 'closing'];

describe('a book of pages', () => {
	it('prints two pages on each leaf of a spread, and one on a phone', () => {
		expect(bindLeaves(pages, true)).toEqual([
			{ front: 'cover', back: 'opening' },
			{ front: 'statement', back: 'why' },
			{ front: 'answer', back: 'promises' },
			{ front: 'promises-more', back: 'open' },
			{ front: 'launch', back: 'closing' },
		]);
		expect(bindLeaves(pages, false)).toHaveLength(10);
		expect(bindLeaves(pages, false)[3]).toEqual({ front: 'why', back: null });
	});

	it('shows the cover, then two pages at a time, then the back board', () => {
		expect(pagesInView(0, true)).toEqual([0]);
		expect(pagesInView(1, true)).toEqual([1, 2]);
		expect(pagesInView(5, true)).toEqual([9, 10]);
		expect(pagesInView(0, false)).toEqual([0]);
		expect(pagesInView(10, false)).toEqual([10]);
	});

	it('keeps the reader on the same page when the book switches between a spread and a single page', () => {
		expect(turnedFor(pagesInView(3, false)[0], true)).toBe(2);
		expect(turnedFor(pagesInView(2, true)[0], false)).toBe(3);
		expect(turnedFor(0, true)).toBe(0);
		expect(turnedFor(10, true)).toBe(5);
		expect(turnedFor(10, false)).toBe(10);
	});
});

describe('turning a page by hand', () => {
	it('brings the corner of a spread page along with the pointer, to the far edge of the book', () => {
		expect(foldAngle(0, 460, 460, 0)).toBe(0);
		expect(foldAngle(0, 460, 460, -460)).toBeCloseTo(90);
		expect(foldAngle(0, 460, 460, -920)).toBeCloseTo(180);
		expect(foldAngle(0, 230, 460, -690)).toBeCloseTo(180);
		expect(foldAngle(0, 460, 460, 120)).toBe(0);
		expect(foldAngle(180, 300, 460, 380)).toBeCloseTo(90);
		expect(foldAngle(180, 300, 460, 0)).toBe(180);
	});

	it('turns a single page over after one page width of swipe', () => {
		expect(slideAngle(0, 360, -180)).toBeCloseTo(90);
		expect(slideAngle(0, 360, -720)).toBe(180);
		expect(slideAngle(0, 360, 40)).toBe(0);
		expect(slideAngle(180, 360, 90)).toBeCloseTo(135);
	});

	it('finishes a turn let go past halfway or flicked, and lets it fall back otherwise', () => {
		expect(releaseTo(0, 100, 0)).toBe(180);
		expect(releaseTo(0, 70, 0)).toBe(0);
		expect(releaseTo(0, 30, 600)).toBe(180);
		expect(releaseTo(0, 40, 260)).toBe(180);
		expect(releaseTo(0, 40, 150)).toBe(0);
		expect(releaseTo(0, 5, 600)).toBe(0);
		expect(releaseTo(0, 120, -600)).toBe(0);
		expect(releaseTo(180, 150, -600)).toBe(0);
		expect(releaseTo(180, 120, 0)).toBe(180);
	});

	it('lands a turned page flat without bouncing past it', () => {
		let state = { angle: 0, velocity: 0, done: false };
		let peak = 0;
		let time = 0;
		while (!state.done && time < 3) {
			state = settle(state.angle, state.velocity, 180, 1 / 60);
			peak = Math.max(peak, state.angle);
			time += 1 / 60;
		}
		expect(state).toEqual({ angle: 180, velocity: 0, done: true });
		expect(peak).toBeLessThanOrEqual(180);
		expect(time).toBeGreaterThan(0.4);
		expect(time).toBeLessThan(1.3);
	});

	it('carries a flick into the landing but never through the far side', () => {
		const next = settle(176, 3000, 180, 1 / 60);
		expect(next.angle).toBeLessThanOrEqual(180);
		expect(next.angle).toBeGreaterThan(176);
		expect(settle(2, -3000, 0, 1 / 60).angle).toBeGreaterThanOrEqual(0);
	});
});

describe('a page bending like paper', () => {
	const width = 400;
	const height = 600;
	const apply = (matrix: readonly number[], [x, y]: Point) => [
		matrix[0] * x + matrix[2] * y + matrix[4],
		matrix[1] * x + matrix[3] * y + matrix[5],
	];
	const area = (points: readonly Point[]) =>
		Math.abs(points.reduce((sum, [x, y], index) => {
			const [nextX, nextY] = points[(index + 1) % points.length];
			return sum + x * nextY - nextX * y;
		}, 0)) / 2;
	const reach = (points: readonly Point[], y: number) => Math.max(...points.filter((point) => Math.abs(point[1] - y) < 1e-6).map(([x]) => x));

	it('leaves a page at rest whole, with nothing folded over', () => {
		const flat = curl(0, width, height, 'bottom');
		expect(area(flat.front)).toBe(width * height);
		expect(area(flat.flap)).toBe(0);
	});

	it('lays a turned page on the left, reading the right way round', () => {
		const turned = curl(180, width, height, 'bottom');
		expect(area(turned.front)).toBeCloseTo(0);
		expect(area(turned.flap)).toBeCloseTo(width * height);
		const [x, y] = apply(turned.matrix, [0, 0]);
		expect(x).toBeCloseTo(-width);
		expect(y).toBeCloseTo(0);
		expect(turned.matrix[0]).toBeCloseTo(1);
	});

	it('lifts the grabbed corner first, so the fold leans toward it', () => {
		const bottom = curl(90, width, height, 'bottom');
		const top = curl(90, width, height, 'top');
		expect(reach(bottom.front, height)).toBeLessThan(reach(bottom.front, 0));
		expect(reach(top.front, 0)).toBeLessThan(reach(top.front, height));
	});

	it('carries the corner to the spine halfway through, raised off the bottom edge', () => {
		const [x, y] = apply(curl(90, width, height, 'bottom').matrix, [0, height]);
		expect(x).toBeCloseTo(0);
		expect(y).toBeCloseTo(height * 0.9);
	});

	it('folds the paper over without stretching or mirroring it', () => {
		const matrix = curl(57, width, height, 'top').matrix;
		expect(matrix[0] * matrix[3] - matrix[1] * matrix[2]).toBeCloseTo(1);
		expect(Math.hypot(matrix[0], matrix[1])).toBeCloseTo(1);
	});

	it('puts a shading stripe right on the fold line', () => {
		const across = stripe(1, 0, 150, width, height);
		expect(across.angle).toBeCloseTo(90);
		expect(across.at).toBeCloseTo(150);
		const down = stripe(0, 1, 200, width, height);
		expect(down.angle).toBeCloseTo(180);
		expect(down.at).toBeCloseTo(200);
		const back = stripe(-1, 0, -150, width, height);
		expect(back.angle).toBeCloseTo(-90);
		expect(back.at).toBeCloseTo(250);
	});
});
