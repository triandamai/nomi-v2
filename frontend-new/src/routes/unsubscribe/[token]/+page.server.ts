import { env } from '$env/dynamic/public';
import { appHref, domainsFrom, landingHome, waitlistHome } from '$lib/domains';
import { apiFetch } from '$lib/server/api';
import { getPlatformStatus } from '$lib/server/platform';
import type { Actions, PageServerLoad } from './$types';

// Legal / Unsubscribe (Confirm P3p1FZ, Done R0icyS, Link doesn't work KAgqI; phone LUVal, m6j4d,
// c6MgLT): the link in a news-and-offers email's footer. Opening it asks first (mail scanners open
// links), and the button posts the token: no sign-in, the token is the proof. A mail app's own
// one-click button posts to ./one-click, which server.js answers (ws-proxy/unsubscribe-proxy.js).

const TOKEN = /^[0-9a-f]{64}$/;

export type Outcome = 'done' | 'invalid' | 'failed';

export const load: PageServerLoad = async ({ params, url, fetch }) => {
	const domains = domainsFrom(env);
	const status = await getPlatformStatus(fetch);
	return {
		valid: TOKEN.test(params.token),
		home: landingHome(url.hostname, domains),
		signIn: appHref('/sign-in', url, domains),
		register: appHref('/register', url, domains),
		waitlist: waitlistHome(url.hostname, domains, status.beta),
		waitlistActive: status.beta === 'closed',
		/** Where news and offers are switched back on (Settings › General › Notifications). */
		notifications: appHref('/settings/general', url, domains),
	};
};

export const actions: Actions = {
	default: async (event): Promise<{ outcome: Outcome }> => {
		const { token } = event.params;
		if (!TOKEN.test(token)) return { outcome: 'invalid' };
		try {
			const response = await apiFetch(event, '/api/email/unsubscribe', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ token }) }, { signedOut: 'return' });
			if (response.ok) return { outcome: 'done' };
			return { outcome: response.status === 404 ? 'invalid' : 'failed' };
		} catch {
			return { outcome: 'failed' };
		}
	},
};
