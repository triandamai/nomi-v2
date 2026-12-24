import { describe, expect, it } from 'vitest';
import { sectionOf, startsWithSideChat } from './section';

describe('sectionOf', () => {
	it('names the menu item a page belongs to', () => {
		expect(['/', '/chats', '/chat/new', '/chat/c1', '/schedule', '/projects', '/projects/p1', '/inbox', '/settings/plan'].map(sectionOf)).toEqual([
			'home', 'chats', 'chats', 'chats', 'schedule', 'projects', 'projects', 'inbox', 'settings',
		]);
		expect(sectionOf('/chatter')).toBe('none');
	});
});

describe('startsWithSideChat', () => {
	it('is open on Home and Chats, closed everywhere else', () => {
		expect((['home', 'chats', 'schedule', 'projects', 'inbox', 'settings', 'none'] as const).filter(startsWithSideChat)).toEqual(['home', 'chats']);
	});
});
