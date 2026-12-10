import type { Cookies } from '@sveltejs/kit';

export const GOOGLE_NATIVE_COOKIE = 'google_native';
const GOOGLE_NATIVE_MAX_AGE_S = 10 * 60;
export const GOOGLE_NATIVE_RETURN = 'nomi://auth/google';

export function markGoogleNative(cookies: Cookies) {
	cookies.set(GOOGLE_NATIVE_COOKIE, '1', { path: '/', httpOnly: true, sameSite: 'lax', maxAge: GOOGLE_NATIVE_MAX_AGE_S });
}

export function nativeReturn(cookies: Cookies, params: URLSearchParams): string | null {
	if (!cookies.get(GOOGLE_NATIVE_COOKIE)) return null;
	cookies.delete(GOOGLE_NATIVE_COOKIE, { path: '/' });
	const answer = new URLSearchParams();
	for (const key of ['code', 'state', 'error']) {
		const value = params.get(key);
		if (value) answer.set(key, value);
	}
	return `${GOOGLE_NATIVE_RETURN}?${answer}`;
}
