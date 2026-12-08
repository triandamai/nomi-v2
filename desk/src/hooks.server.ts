import { error, redirect, type Handle } from '@sveltejs/kit';
import { agentBearer, isAgentApiPath, userForAgentToken } from '$lib/server/agent-auth';
import { hasBrainBearerToken, isBrainReadRequest } from '$lib/server/brain-auth';
import { isCrossSiteForm } from '$lib/server/csrf';
import { ensureReady } from '$lib/server/db';
import { ensureRotation, sessionUser } from '$lib/server/repo';
import { SESSION_COOKIE } from '$lib/server/session';

const PUBLIC = [/^\/login\/?$/, /^\/setup\/?$/, /^\/invite\/[^/]+\/?$/, /^\/health\/?$/, /^\/favicon\.svg$/, /^\/api\/webhooks\/github\/?$/, /^\/\.well-known\/openid-configuration$/, /^\/oidc\/(authorize|token|userinfo|jwks)\/?$/];

let lastRotation = 0;

function callFrameOrigin(): string | null {
	try {
		return process.env.MEET_URL ? new URL(process.env.MEET_URL).origin : null;
	} catch {
		return null;
	}
}

export const handle: Handle = async ({ event, resolve }) => {
	const path = event.url.pathname;
	if (isCrossSiteForm(event.request, event.url)) error(403, { message: 'Cross-site form submissions are blocked.' });

	await ensureReady();

	const agentToken = isAgentApiPath(path) ? agentBearer(event.request) : null;
	if (agentToken) {
		const agent = await userForAgentToken(agentToken);
		if (!agent) error(401, { message: 'This Nomi Portal agent token is unknown or revoked. Create a new one in Settings → Agents & MCP.' });
		event.locals.user = agent.user;
		event.locals.agentTokenId = agent.tokenId;
		event.locals.agentTokenName = agent.tokenName;
	} else {
		const token = event.cookies.get(SESSION_COOKIE);
		event.locals.user = token ? await sessionUser(token) : null;
	}
	const brainTokenAllowed = isBrainReadRequest(path, event.request.method) && hasBrainBearerToken(event.request);

	if (!event.locals.user && !brainTokenAllowed && !PUBLIC.some((p) => p.test(path))) {
		if (path.startsWith('/api/')) error(401, { message: 'Sign in again to keep editing.' });
		redirect(303, '/login' + (path !== '/' ? `?next=${encodeURIComponent(path)}` : ''));
	}

	// An account still on the default password chooses its own before anything else.
	if (event.locals.user?.mustReset && !/^\/(set-password|logout)\/?$/.test(path)) {
		if (path.startsWith('/api/')) error(403, { message: 'Choose your own password first.' });
		redirect(303, '/set-password' + (path !== '/' ? `?next=${encodeURIComponent(path)}` : ''));
	}

	// JSON writes come only from this site (forms are already checked by SvelteKit).
	if (path.startsWith('/api/') && !path.startsWith('/api/webhooks/') && !agentToken && event.request.method !== 'GET') {
		const origin = event.request.headers.get('origin');
		if (origin && origin !== event.url.origin) error(403, { message: 'Cross-site request blocked.' });
	}

	// Keep the @nomibuild rotation filled ahead, at most once an hour.
	if (event.locals.user && Date.now() - lastRotation > 3600_000) {
		lastRotation = Date.now();
		ensureRotation().catch((e) => console.error('rotation', e));
	}

	const response = await resolve(event);
	const meetOrigin = callFrameOrigin();
	if (meetOrigin && /^\/oidc\/authorize\/?$/.test(path)) response.headers.set('Content-Security-Policy', `frame-ancestors 'self' ${meetOrigin}`);
	else response.headers.set('X-Frame-Options', 'DENY');
	response.headers.set('X-Content-Type-Options', 'nosniff');
	response.headers.set('Referrer-Policy', 'same-origin');
	if (/^\/(brain|wiki|api\/brain|api\/wiki)(\/|$)/.test(path)) {
		response.headers.set('X-Robots-Tag', 'noindex, nofollow');
	}
	return response;
};
