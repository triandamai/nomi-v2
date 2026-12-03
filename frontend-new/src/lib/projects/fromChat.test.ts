import { describe, expect, it } from 'vitest';
import { fromChat } from './fromChat';

describe('a project opened from a chat', () => {
	it('knows which chat it came from, and how its address reads without it', () => {
		expect(fromChat(new URL('https://app.test/projects/p1?from=c1&view=design'))).toEqual({ chat: 'c1', href: '/chat/c1', rest: '/projects/p1?view=design' });
		expect(fromChat(new URL('https://app.test/projects/p1'))).toBeNull();
		expect(fromChat(new URL('https://app.test/projects/p1?from=../x'))).toBeNull();
	});
});
