import { describe, expect, it } from 'vitest';
import type { RenderedMessage } from '$lib/adapters/api';
import { versionBefore, wentBackLine, wentBackOf, type WentBack } from './undo';

const went: WentBack = { by: 'u1', name: 'Rani', version: 13, restoredFrom: 10, before: 12 };

describe('undo', () => {
	it('goes back to before this change, not to it', () => {
		expect(versionBefore(12, 12, null)).toBe(11);
		expect(versionBefore(9, 12, null)).toBe(8);
	});

	it('has nothing to go back to for the first version or a message that changed nothing', () => {
		expect(versionBefore(1, 4, null)).toBeNull();
		expect(versionBefore(undefined, 4, null)).toBeNull();
	});

	it('leaves out changes that are already undone', () => {
		expect(versionBefore(11, 13, went)).toBeNull();
		expect(versionBefore(12, 13, went)).toBeNull();
		expect(versionBefore(10, 13, went)).toBe(9);
	});

	it('offers them again once the app has moved on', () => {
		expect(versionBefore(12, 14, went)).toBe(11);
	});

	it('reads the line the chat gets', () => {
		const message = { content: 'Rani took the app back to version 10', content_blocks: [{ kind: 'went_back', user_id: 'u1', name: 'Rani', version: 13, restored_from: 10, before: 12, made_for: null, database: [] }] } as unknown as RenderedMessage;
		expect(wentBackOf(message)).toEqual(went);
		expect(wentBackOf({ content: 'halo', content_blocks: null } as RenderedMessage)).toBeNull();
		expect(wentBackLine(went, 'u1')).toBe('You took the app back to version 10');
		expect(wentBackLine(went, 'u2')).toBe('Rani took the app back to version 10');
	});
});
