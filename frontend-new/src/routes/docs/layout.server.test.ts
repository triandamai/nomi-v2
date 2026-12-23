import { expect, test, vi } from 'vitest';
import { load } from './+layout.server';

const themeFor = async (saved: string | undefined) => {
	const event = {
		url: new URL('http://localhost/docs'),
		fetch: vi.fn(async () => Response.json([])),
		cookies: { get: () => saved },
		locals: {},
	};
	const data = await load(event as unknown as Parameters<typeof load>[0]);
	return (data as { theme: string }).theme;
};

test('the documentation follows the theme someone picked, and the device when they picked none', async () => {
	expect(await themeFor('dark')).toBe('dark');
	expect(await themeFor('light')).toBe('light');
	expect(await themeFor('system')).toBe('system');
	expect(await themeFor(undefined)).toBe('system');
});
