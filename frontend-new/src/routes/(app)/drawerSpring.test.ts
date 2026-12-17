import { describe, expect, it } from 'vitest';
import {
	applyRubberBand,
	applySheetRubberBand,
	BUTTON_SPRING,
	DRAG_SPRING,
	shouldExpandSheet,
	shouldOpenDrawer,
	stepSpring,
} from './drawerSpring';

describe('drawerSpring', () => {
	it('clamps below min and applies soft rubber-band past max', () => {
		expect(applyRubberBand(-20, 0, 300)).toBe(0);
		expect(applyRubberBand(120, 0, 300)).toBe(120);
		expect(applyRubberBand(400, 0, 300, 0.2)).toBe(320);
		expect(applySheetRubberBand(-50, 0, 400, 0.2)).toBe(-10);
		expect(applySheetRubberBand(450, 0, 400, 0.2)).toBe(410);
	});

	it('decides expand/collapse for vertical bottom sheet from flick velocity and travel', () => {
		expect(shouldExpandSheet(380, 400, -450, false)).toBe(true);
		expect(shouldExpandSheet(20, 400, 450, true)).toBe(false);
		expect(shouldExpandSheet(250, 400, 0, false)).toBe(true);
		expect(shouldExpandSheet(300, 400, 0, false)).toBe(false);
		expect(shouldExpandSheet(160, 400, 0, true)).toBe(false);
		expect(shouldExpandSheet(100, 400, 0, true)).toBe(true);
	});

	it('decides open/close from velocity flicks as well as asymmetric distance thresholds', () => {
		expect(shouldOpenDrawer(40, 300, 500, false)).toBe(true);
		expect(shouldOpenDrawer(260, 300, -480, true)).toBe(false);
		expect(shouldOpenDrawer(115, 300, 0, false)).toBe(true);
		expect(shouldOpenDrawer(95, 300, 0, false)).toBe(false);
		expect(shouldOpenDrawer(180, 300, 0, true)).toBe(false);
		expect(shouldOpenDrawer(200, 300, 0, true)).toBe(true);
	});

	it('converges smoothly to target with release velocity handoff', () => {
		let state = { x: 80, v: 900 };
		let done = false;
		let frames = 0;
		while (!done && frames < 240) {
			const next = stepSpring(state, 300, 1 / 60, DRAG_SPRING);
			state = { x: next.x, v: next.v };
			done = next.done;
			frames += 1;
		}
		expect(done).toBe(true);
		expect(state.x).toBe(300);
		expect(state.v).toBe(0);
		expect(frames).toBeLessThan(90);
	});

	it('button spring closes with zero overshoot', () => {
		let state = { x: 300, v: 0 };
		let minX = 300;
		let done = false;
		let frames = 0;
		while (!done && frames < 240) {
			const next = stepSpring(state, 0, 1 / 60, BUTTON_SPRING);
			state = { x: next.x, v: next.v };
			if (state.x < minX) minX = state.x;
			done = next.done;
			frames += 1;
		}
		expect(done).toBe(true);
		expect(state.x).toBe(0);
		expect(minX).toBeGreaterThanOrEqual(-1.5);
	});
});
