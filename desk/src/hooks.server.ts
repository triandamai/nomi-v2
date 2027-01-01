import { error, redirect, type Handle } from '@sveltejs/kit';
import { agentBearer, isAgentApiPath, userForAgentToken } from '$lib/server/agent-auth';
import { hasBrainBearerToken, isBrainReadRequest } from '$lib/server/brain-auth';
import { ensureReady, runWithRequestDb } from '$lib/server/db';
import { ensureRotation, sessionUser } from '$lib/server/repo';
import { SESSION_COOKIE } from '$lib/server/session';

const PUBLIC = [/^\/login\/?$/, /^\/setup\/?$/, /^\/invite\/[^/]+\/?$/, /^\/health\/?$/, /^\/favicon\.svg$/, /^\/api\/webhooks\/github\/?$/, /^\/api\/sora-labs\/auth\/login\/?$/, /^\/api\/sign-in\/check\/?$/];

let lastRotation = 0;

export const handle: Handle = async ({ event, resolve }) => {
	const cfEnv = event.platform?.env;
	const waitUntil = event.platform?.context?.waitUntil?.bind(event.platform.context);
	const cfConn = cfEnv?.HYPERDRIVE?.connectionString ?? cfEnv?.DATABASE_URL ?? (cfEnv ? process.env.DATABASE_URL : undefined);

	const run = async () => {
		await ensureReady();

		const path = event.url.pathname;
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
			const rotation = ensureRotation().catch((e) => console.error('rotation', e));
			if (waitUntil) waitUntil(rotation);
		}

		const response = await resolve(event);
		response.headers.set('X-Frame-Options', 'DENY');
		response.headers.set('X-Content-Type-Options', 'nosniff');
		response.headers.set('Referrer-Policy', 'same-origin');
		if (/^\/(brain|wiki|learn|api\/brain|api\/wiki|api\/learn)(\/|$)/.test(path)) {
			response.headers.set('X-Robots-Tag', 'noindex, nofollow');
		}
		return response;
	};

	if (cfEnv && cfConn) {
		return runWithRequestDb(cfConn, run, waitUntil);
	}
	return run();
};
