import type { Cookies } from '@sveltejs/kit';
import type { PortalTrip } from './portal-sign-in';

const TRIP_COOKIE = 'refs_portal';
const PATH = '/login/portal';
const TRIP_SECONDS = 600;

export function rememberTrip(cookies: Cookies, trip: PortalTrip): void {
	cookies.set(TRIP_COOKIE, JSON.stringify(trip), { path: PATH, httpOnly: true, sameSite: 'lax', maxAge: TRIP_SECONDS });
}

export function takeTrip(cookies: Cookies): PortalTrip | null {
	const kept = cookies.get(TRIP_COOKIE);
	cookies.delete(TRIP_COOKIE, { path: PATH });
	try {
		const { state, verifier, next } = JSON.parse(kept ?? '');
		return [state, verifier, next].every((part) => typeof part === 'string') ? { state, verifier, next } : null;
	} catch {
		return null;
	}
}
