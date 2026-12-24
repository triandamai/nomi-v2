export type Section = 'home' | 'chats' | 'schedule' | 'projects' | 'inbox' | 'settings' | 'none';

const SECTIONS: [pattern: RegExp, section: Section][] = [
	[/^\/$/, 'home'],
	[/^\/chats?(\/|$)/, 'chats'],
	[/^\/schedule(\/|$)/, 'schedule'],
	[/^\/projects(\/|$)/, 'projects'],
	[/^\/inbox(\/|$)/, 'inbox'],
	[/^\/settings(\/|$)/, 'settings'],
];

export function sectionOf(pathname: string): Section {
	return SECTIONS.find(([pattern]) => pattern.test(pathname))?.[1] ?? 'none';
}

export const startsWithSideChat = (section: Section): boolean => section === 'home' || section === 'chats';
