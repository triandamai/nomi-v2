import { sequence } from '@sveltejs/kit/hooks';
import { redirect, type Handle, type HandleFetch } from '@sveltejs/kit';
import { building } from '$app/environment';
import { env as publicEnv } from '$env/dynamic/public';
import { paraglideMiddleware } from '$lib/paraglide/server';
import { DEVICE_COOKIE } from '$lib/device';
import { wantsDevice } from '$lib/projects/device';
import { crossDomainRedirect, domainsFrom, onLanding } from '$lib/domains';
import { authenticate, isApiRequest } from '$lib/server/api';
import { isBetaClosedAllowedPath } from '$lib/server/betaGuard';
import { clientHeaders } from '$lib/server/clientHeaders';
import { legacyPath } from '$lib/server/compat';
import { ensureDeviceId } from '$lib/server/device';
import { getAccess, getPlatformStatus } from '$lib/server/platform';
import { isNonIndexableHost } from '$lib/seo/crawl';
import { THEME_COOKIE, parseTheme, withTheme } from '$lib/theme';

const languageAndTheme: Handle = ({ event, resolve }) =>
	paraglideMiddleware(event.request, ({ request, locale }) => {
		event.request = request;
		return resolve(event, {
			preload: ({ type, path }) => type === 'js' || type === 'css' || path.includes('geist-latin-wght'),
			transformPageChunk: ({ html }) =>
				withTheme(html.replace('%paraglide.lang%', locale), parseTheme(event.cookies.get(THEME_COOKIE))),
		});
	});

const domains: Handle = ({ event, resolve }) => {
	const to = building ? null : crossDomainRedirect(event.url, domainsFrom(publicEnv));
	if (to) redirect(308, to);
	return resolve(event);
};

const legacyAddresses: Handle = ({ event, resolve }) => {
	const to = legacyPath(event.url);
	if (to) redirect(307, to);
	return resolve(event);
};

const device: Handle = ({ event, resolve }) => {
	if (!building) ensureDeviceId(event.cookies);
	return resolve(event);
};

const auth: Handle = async ({ event, resolve }) => {
	const landing = !building && onLanding(event.url.hostname, domainsFrom(publicEnv));
	if (!landing && !event.url.pathname.startsWith('/sign-out')) await authenticate(event);
	return resolve(event);
};

const betaClosedLock: Handle = async ({ event, resolve }) => {
	if (building || !event.locals.accessToken || onLanding(event.url.hostname, domainsFrom(publicEnv))) {
		return resolve(event);
	}
	if (isBetaClosedAllowedPath(event.url.pathname)) return resolve(event);
	const status = await getPlatformStatus(event.fetch);
	if (status.beta !== 'closed') return resolve(event);
	const access = await getAccess(event);
	if (access?.blocked) {
		const wantsHtml = event.request.method === 'GET' && ((event.request.headers.get('accept') ?? '').includes('text/html') || event.url.pathname.endsWith('/__data.json'));
		if (wantsHtml) redirect(303, '/beta-closed');
		return new Response(JSON.stringify({ error: 'beta_closed' }), {
			status: 403,
			headers: { 'content-type': 'application/json', 'cache-control': 'no-store' },
		});
	}
	return resolve(event);
};

const noStalePages: Handle = async ({ event, resolve }) => {
	const response = await resolve(event);
	const isHtml = response.headers.get('content-type')?.startsWith('text/html') ?? false;
	if (isHtml) {
		if (!response.headers.has('cache-control')) {
			const privatePage = event.url.pathname === '/beta-closed' || event.url.pathname.startsWith('/waitlist/joined') || event.url.pathname.startsWith('/waitlist/verify');
			response.headers.set('cache-control', privatePage ? 'no-store' : 'no-cache');
		}
		if (!response.headers.has('x-content-type-options')) response.headers.set('x-content-type-options', 'nosniff');
		if (!response.headers.has('referrer-policy')) response.headers.set('referrer-policy', 'strict-origin-when-cross-origin');
		if (!response.headers.has('x-frame-options')) response.headers.set('x-frame-options', 'SAMEORIGIN');
		if (!response.headers.has('permissions-policy')) response.headers.set('permissions-policy', 'camera=(), geolocation=(), payment=()');
	}
	if (!building && isNonIndexableHost(event.url.hostname) && !response.headers.has('x-robots-tag')) {
		response.headers.set('x-robots-tag', 'noindex, nofollow');
	}
	return response;
};

/**
 * A workspace asked to run its project on this device (`?run=device`) runs it in WebContainer,
 * which needs the page cross-origin isolated. Only that page load gets these headers: elsewhere
 * they'd break sign-in popups and the sandbox's own preview frame. `credentialless` still lets
 * the page load other sites' images and fonts (without cookies).
 */
const deviceIsolation: Handle = async ({ event, resolve }) => {
	const response = await resolve(event);
	if (wantsDevice(event.url) && response.headers.get('content-type')?.startsWith('text/html')) {
		response.headers.set('Cross-Origin-Opener-Policy', 'same-origin');
		response.headers.set('Cross-Origin-Embedder-Policy', 'credentialless');
	}
	return response;
};

export const handle = sequence(domains, legacyAddresses, languageAndTheme, device, auth, betaClosedLock, noStalePages, deviceIsolation);

/** Every call to the backend says which version of the frontend made it, and from which browser. */
export const handleFetch: HandleFetch = ({ event, request, fetch }) => {
	if (isApiRequest(request.url)) request = new Request(request, { headers: clientHeaders(request.headers, event.cookies.get(DEVICE_COOKIE)) });
	return fetch(request);
};
