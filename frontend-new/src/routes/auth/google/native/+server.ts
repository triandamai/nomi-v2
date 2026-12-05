import { redirect } from '@sveltejs/kit';
import { callAuth } from '$lib/server/authFlow';
import { GOOGLE_NATIVE_RETURN, markGoogleNative } from '$lib/server/googleNative';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ cookies, fetch, url }) => {
	const response = await callAuth(fetch, '/api/auth/google/start', { invite_code: null, origin: url.origin });
	if (!response?.ok) redirect(303, `${GOOGLE_NATIVE_RETURN}?error=unavailable`);
	const { url: googleUrl } = (await response.json()) as { url: string };
	markGoogleNative(cookies);
	redirect(303, googleUrl);
};
