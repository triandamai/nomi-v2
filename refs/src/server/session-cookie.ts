import type { Cookies } from '@sveltejs/kit';
import { endSession, startSession } from './accounts';

export const SESSION_COOKIE = 'refs_session';

export async function openSession(cookies: Cookies, personId: number, days?: number): Promise<void> {
	const { token, expiresAt } = await startSession(personId, days);
	cookies.set(SESSION_COOKIE, token, { path: '/', httpOnly: true, sameSite: 'lax', expires: expiresAt });
}

export async function closeSession(cookies: Cookies): Promise<void> {
	const token = cookies.get(SESSION_COOKIE);
	if (token) await endSession(token);
	cookies.delete(SESSION_COOKIE, { path: '/' });
}
