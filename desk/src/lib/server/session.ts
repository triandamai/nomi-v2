import type { Cookies } from '@sveltejs/kit';
import { dev } from '$app/environment';
import { createSession } from './repo';

export const SESSION_COOKIE = 'desk_session';
export const emailDomain = () => (process.env.DESK_EMAIL_DOMAIN || 'nomi.build').toLowerCase();

export async function startSession(cookies: Cookies, userId: number) {
	const { token, expires } = await createSession(userId);
	cookies.set(SESSION_COOKIE, token, { path: '/', httpOnly: true, sameSite: 'lax', secure: !dev, expires });
}

/** Five tries per address and per network address in 15 minutes. */
const attempts = new Map<string, number[]>();
export function tooManyAttempts(...keys: string[]): boolean {
	const now = Date.now();
	return keys.some((k) => (attempts.get(k) ?? []).filter((t) => now - t < 15 * 60_000).length >= 5);
}
export function recordFailure(...keys: string[]) {
	const now = Date.now();
	for (const k of keys) attempts.set(k, [...(attempts.get(k) ?? []).filter((t) => now - t < 15 * 60_000), now]);
	if (attempts.size > 5000) attempts.clear();
}
export const clearFailures = (...keys: string[]) => keys.forEach((k) => attempts.delete(k));

/** Only same-site paths are followed after sign-in. */
export const safeNext = (n: string | null) => (n && n.startsWith('/') && !n.startsWith('//') && !n.startsWith('/\\') ? n : '/');
