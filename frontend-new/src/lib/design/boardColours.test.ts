import { describe, expect, it } from 'vitest';
import { boardSwatches, fillHex } from './boardColours';

const variables = [
	{ name: 'd1-bg', cssValue: 'rgb(250, 247, 242)' },
	{ name: 'd1-surface', cssValue: '#FFFFFF' },
	{ name: 'd1-ink', cssValue: '#1C1917' },
	{ name: 'd1-accent', cssValue: '#B45309' },
	{ name: 'd1-accent-soft', cssValue: '#F5E6D3' },
	{ name: 'd1-cta', cssValue: '#b45309' },
];
const names = variables.map(({ name }) => name);

describe("the design's own colours", () => {
	it('names each by what it is for, once, with white only when the design has none', () => {
		expect(boardSwatches(names, variables)).toEqual([
			{ value: '$d1-accent', hex: '#b45309', label: 'Main colour' },
			{ value: '$d1-bg', hex: '#faf7f2', label: 'Background' },
			{ value: '$d1-ink', hex: '#1c1917', label: 'Text' },
			{ value: '$d1-surface', hex: '#ffffff', label: 'Cards' },
			{ value: '$d1-accent-soft', hex: '#f5e6d3', label: 'accent soft' },
			{ value: '#000000', hex: '#000000', label: 'Black' },
		]);
	});

	it('keeps the same order however the design lists them', () => {
		expect(boardSwatches([...names].reverse(), variables)).toEqual(boardSwatches(names, variables));
	});

	it('reads a colour written by name or by value', () => {
		expect(fillHex('$d1-accent', variables)).toBe('#b45309');
		expect(fillHex('#2F6F4E', variables)).toBe('#2f6f4e');
		expect([fillHex('$gone', variables), fillHex(null, variables)]).toEqual([null, null]);
	});
});
