import { describe, expect, it } from 'vitest';
import { isWriting, toolFor } from './modes';

describe('one key for each tool', () => {
	it('knows the keys, and Escape puts the tool away', () => {
		expect(['e', 'S', 'd', 'C', 'Escape', 'x'].map((key) => toolFor({ key }))).toEqual(['edit', 'select', 'draw', 'comment', 'browse', null]);
	});

	it('never takes a key from someone who is writing', () => {
		expect(toolFor({ key: 'e', target: { tagName: 'TEXTAREA' } })).toBeNull();
		expect(toolFor({ key: 'c', metaKey: true })).toBeNull();
		expect(isWriting({ tagName: 'DIV', isContentEditable: true })).toBe(true);
		expect(isWriting({ tagName: 'BUTTON' })).toBe(false);
	});
});
