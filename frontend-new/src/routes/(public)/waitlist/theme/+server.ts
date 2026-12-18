import { json } from '@sveltejs/kit';
import { setThemeCookie } from '$lib/server/theme';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, cookies }) => {
	let body: unknown;
	try {
		body = await request.json();
	} catch {
		return json({ error: 'invalid_json' }, { status: 400 });
	}
	const theme = typeof body === 'object' && body !== null ? (body as { theme?: unknown }).theme : undefined;
	if (theme !== 'light' && theme !== 'dark') {
		return json({ error: 'invalid_theme' }, { status: 400 });
	}
	setThemeCookie(cookies, theme);
	return json({ theme }, { headers: { 'cache-control': 'no-store' } });
};
