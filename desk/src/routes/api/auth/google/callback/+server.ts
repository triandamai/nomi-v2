import { redirect } from '@sveltejs/kit';
import { exchangeGoogleCode, GoogleDriveError } from '$lib/server/google-drive';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url, cookies, locals }) => {
	const rawCookie = cookies.get('nomi_google_oauth');
	cookies.delete('nomi_google_oauth', { path: '/' });

	let expectedState = '';
	let next = '/settings';
	try {
		const parsed = JSON.parse(rawCookie || '{}') as { state?: string; next?: string };
		expectedState = parsed.state ?? '';
		if (parsed.next && parsed.next.startsWith('/') && !parsed.next.startsWith('//')) next = parsed.next;
	} catch {}

	const sep = next.includes('?') ? '&' : '?';
	const oauthError = url.searchParams.get('error');
	const code = url.searchParams.get('code');
	const state = url.searchParams.get('state') ?? '';

	if (oauthError) redirect(303, `${next}${sep}google=denied`);
	if (!expectedState || state !== expectedState || !code || !locals.user) {
		redirect(303, `${next}${sep}google=invalid`);
	}

	try {
		const origin = process.env.ORIGIN?.trim() || url.origin;
		await exchangeGoogleCode(origin, code, locals.user.id);
		redirect(303, `${next}${sep}google=connected`);
	} catch (e) {
		if (e instanceof GoogleDriveError) redirect(303, `${next}${sep}google=error`);
		throw e;
	}
};
