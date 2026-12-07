import { randomBytes } from 'node:crypto';
import { redirect } from '@sveltejs/kit';
import { buildGoogleAuthUrl, isGoogleDriveConfigured } from '$lib/server/google-drive';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url, cookies }) => {
	const next = url.searchParams.get('next') || '/settings';
	const safeNext = next.startsWith('/') && !next.startsWith('//') ? next : '/settings';
	if (!isGoogleDriveConfigured()) {
		redirect(303, `${safeNext}${safeNext.includes('?') ? '&' : '?'}google=unconfigured`);
	}
	const state = randomBytes(24).toString('base64url');
	const payload = JSON.stringify({ state, next: safeNext });
	cookies.set('nomi_google_oauth', payload, {
		path: '/',
		httpOnly: true,
		sameSite: 'lax',
		secure: url.protocol === 'https:',
		maxAge: 600,
	});
	const origin = process.env.ORIGIN?.trim() || url.origin;
	redirect(302, buildGoogleAuthUrl(origin, state));
};
