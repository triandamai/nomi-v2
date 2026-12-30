// Cloudflare Worker proxy wrapper for frontend-new.
// Provides edge-native equivalents of server.js's raw HTTP and WebSocket proxies:
// WebSocket relay, streaming uploads, published site reports, RFC 8058 one-click unsubscribe, and
// the workspace preview hosts.

import { previewProject, servePreview } from '../ws-proxy/preview-host.js';

const WS_ROUTES = [
	{
		pattern: /^\/chat\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/ws$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/sessions/${match[1]}/ws`,
	},
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/ws$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/ws`,
	},
	{
		pattern: /^\/activity\/ws$/,
		upstreamPath: () => '/api/me/activity/ws',
	},
	{
		pattern: /^\/admin\/agents\/ws$/,
		upstreamPath: () => '/api/admin/agents/ws',
	},
];

/** @type {Record<string, string>} */
const UPLOAD_ROUTES = {
	'/attachments': '/api/attachments',
	'/profile/avatar': '/api/profile/avatar',
	'/admin/storage/public/upload': '/api/admin/storage/public',
	'/admin/storage/public/multipart/part': '/api/admin/storage/public/multipart/part',
};

const UPLOAD_PATTERNS = [
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/media\/upload$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/media/upload`,
	},
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/media\/upload\/part$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/media/upload/part`,
	},
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/branding\/icon$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/branding/icon`,
	},
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/seo\/banner$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/seo/banner`,
	},
	{
		pattern: /^\/projects\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/showcase\/screenshots$/,
		upstreamPath: (/** @type {RegExpMatchArray} */ match) => `/api/projects/${match[1]}/showcase/screenshots`,
	},
];

const PASSED_UPLOAD_HEADERS = ['content-type', 'x-file-name', 'x-folder-path', 'x-asset-folder', 'x-attachment-kind', 'x-transcript', 'x-upload-id', 'x-part-number', 'x-asset-path', 'x-media-id'];
const PUBLIC_ASSET_PATH_PREFIX = '/public/assets/';
const REPORT_PATH = /^\/hooks\/sites\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})$/;
const SITE_MEDIA_PATH = /^\/hooks\/sites\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/media\/([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\/([^/]+)$/;
const ONE_CLICK_PATH = /^\/unsubscribe\/([0-9a-f]{64})\/one-click$/;
const VITE_PROBE_PATH = /^\/@(?:id|fs|vite)\//;
const TAB_ID = /^[A-Za-z0-9-]{1,32}$/;
const MAX_REPORT_BYTES = 2048;

/**
 * @param {string | null} cookieHeader
 * @param {string} name
 */
export function readCookie(cookieHeader, name) {
	if (!cookieHeader) return undefined;
	for (const pair of cookieHeader.split(';')) {
		const eq = pair.indexOf('=');
		if (eq === -1) continue;
		if (pair.slice(0, eq).trim() !== name) continue;
		const value = pair.slice(eq + 1).trim();
		try {
			return decodeURIComponent(value);
		} catch {
			return value;
		}
	}
	return undefined;
}

/**
 * @param {Request} request
 * @param {URL} url
 */
export function isSameOrigin(request, url) {
	const origin = request.headers.get('origin');
	if (!origin) return true;
	try {
		return new URL(origin).host === url.host;
	} catch {
		return false;
	}
}

/** @param {Record<string, unknown>} env */
function resolveApiUrl(env) {
	return typeof env?.API_URL === 'string' && env.API_URL.trim() ? env.API_URL.trim() : 'http://localhost:8080';
}

/** @param {Record<string, unknown>} env */
function resolveClientVersion(env) {
	const raw = typeof env?.APP_VERSION === 'string' ? env.APP_VERSION.trim() : '';
	return raw ? raw.replace(/^v(?=\d)/, '') : 'unknown';
}

/** @param {string} pathname */
function matchWsRoute(pathname) {
	for (const route of WS_ROUTES) {
		const match = pathname.match(route.pattern);
		if (match) return route.upstreamPath(match);
	}
	return undefined;
}

/**
 * @param {string | undefined} refreshToken
 * @param {string} apiUrl
 * @param {string} clientVersion
 * @param {typeof fetch} fetcher
 */
async function refreshAccessToken(refreshToken, apiUrl, clientVersion, fetcher) {
	if (!refreshToken) return null;
	try {
		const res = await fetcher(new URL('/api/auth/refresh', apiUrl), {
			method: 'POST',
			headers: { 'content-type': 'application/json', 'x-client-version': clientVersion },
			body: JSON.stringify({ refresh_token: refreshToken }),
		});
		if (!res.ok) return null;
		const body = /** @type {{ access_token?: unknown }} */ (await res.json());
		return typeof body.access_token === 'string' ? body.access_token : null;
	} catch {
		return null;
	}
}

/**
 * @param {number} code
 * @param {typeof WebSocketPair} PairCtor
 */
function rejectWsWithCode(code, PairCtor) {
	const pair = new PairCtor();
	const [client, server] = Object.values(pair);
	server.accept();
	server.close(code);
	return new Response(null, /** @type {ResponseInit} */ ({ status: 101, webSocket: client }));
}

/**
 * @param {Request} request
 * @param {URL} url
 * @param {string} upstreamPath
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 * @param {typeof WebSocketPair} PairCtor
 */
async function handleWebSocketProxy(request, url, upstreamPath, env, fetcher, PairCtor) {
	if (!isSameOrigin(request, url)) return new Response(null, { status: 403 });

	const apiUrl = resolveApiUrl(env);
	const clientVersion = resolveClientVersion(env);
	const cookie = request.headers.get('cookie');
	let accessToken = readCookie(cookie, 'access_token');
	const refreshToken = readCookie(cookie, 'refresh_token');
	const deviceId = readCookie(cookie, 'device_id');
	const tabParam = url.searchParams.get('tab');
	const tabId = tabParam && TAB_ID.test(tabParam) ? tabParam : undefined;

	const openUpstream = async () => {
		const headers = new Headers({
			upgrade: 'websocket',
			'x-client-version': clientVersion,
		});
		if (accessToken) headers.set('authorization', `Bearer ${accessToken}`);
		if (deviceId) headers.set('x-device-id', deviceId);
		if (tabId) headers.set('x-tab-id', tabId);
		return fetcher(new URL(upstreamPath, apiUrl), { headers });
	};

	let upstreamRes;
	try {
		upstreamRes = await openUpstream();
		if (upstreamRes.status === 401 && refreshToken) {
			const fresh = await refreshAccessToken(refreshToken, apiUrl, clientVersion, fetcher);
			if (fresh) {
				accessToken = fresh;
				upstreamRes = await openUpstream();
			}
		}
	} catch {
		return rejectWsWithCode(1011, PairCtor);
	}

	const upstreamWs = /** @type {{ webSocket?: WebSocket }} */ (/** @type {unknown} */ (upstreamRes)).webSocket;
	if (upstreamRes.status !== 101 || !upstreamWs) {
		const code = upstreamRes.status === 401 ? 4401 : upstreamRes.status === 404 ? 4404 : 1011;
		return rejectWsWithCode(code, PairCtor);
	}

	const pair = new PairCtor();
	const [client, server] = Object.values(pair);
	server.accept();
	upstreamWs.accept();

	let closed = false;
	const closeBoth = (/** @type {number | undefined} */ code) => {
		if (closed) return;
		closed = true;
		try {
			server.close(code);
		} catch {
			// already closed
		}
		try {
			upstreamWs.close(code);
		} catch {
			// already closed
		}
	};

	server.addEventListener('message', (event) => {
		try {
			upstreamWs.send(event.data);
		} catch {
			closeBoth(1011);
		}
	});
	upstreamWs.addEventListener('message', (event) => {
		try {
			server.send(event.data);
		} catch {
			closeBoth(1011);
		}
	});
	server.addEventListener('close', (event) => closeBoth(event.code));
	upstreamWs.addEventListener('close', (event) => closeBoth(event.code));
	server.addEventListener('error', () => closeBoth(1011));
	upstreamWs.addEventListener('error', () => closeBoth(1011));

	return new Response(null, /** @type {ResponseInit} */ ({ status: 101, webSocket: client }));
}

/** @param {string} pathname */
function matchUploadRoute(pathname) {
	if (Object.hasOwn(UPLOAD_ROUTES, pathname)) return UPLOAD_ROUTES[pathname];
	for (const route of UPLOAD_PATTERNS) {
		const match = pathname.match(route.pattern);
		if (match) return route.upstreamPath(match);
	}
	return undefined;
}

/**
 * @param {string} token
 * @param {number} [nowMs]
 */
function jwtNeedsRefresh(token, nowMs = Date.now()) {
	const parts = token.split('.');
	if (parts.length !== 3 || !parts[1]) return false;
	try {
		const base64 = parts[1].replace(/-/g, '+').replace(/_/g, '/');
		const padded = base64 + '='.repeat((4 - (base64.length % 4)) % 4);
		const payload = /** @type {{ exp?: unknown }} */ (JSON.parse(atob(padded)));
		return typeof payload?.exp === 'number' && payload.exp * 1000 - nowMs < 60_000;
	} catch {
		return false;
	}
}

/**
 * @param {Request} request
 * @param {URL} url
 * @param {string} backendPath
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 */
async function handleUploadProxy(request, url, backendPath, env, fetcher) {
	if (!isSameOrigin(request, url)) return new Response(null, { status: 403 });
	const cookie = request.headers.get('cookie');
	const apiUrl = resolveApiUrl(env);
	const clientVersion = resolveClientVersion(env);
	let accessToken = readCookie(cookie, 'access_token');
	const refreshToken = readCookie(cookie, 'refresh_token');
	/** @type {string | undefined} */
	let refreshedToken;
	if ((!accessToken || jwtNeedsRefresh(accessToken)) && refreshToken) {
		refreshedToken = (await refreshAccessToken(refreshToken, apiUrl, clientVersion, fetcher)) ?? undefined;
		if (refreshedToken) accessToken = refreshedToken;
	}
	if (!accessToken) return new Response(null, { status: 401 });

	const headers = new Headers({
		authorization: `Bearer ${accessToken}`,
		'x-client-version': clientVersion,
	});
	for (const name of PASSED_UPLOAD_HEADERS) {
		const value = request.headers.get(name);
		if (value !== null) headers.set(name, value);
	}

	try {
		const upstream = await fetcher(new URL(backendPath, apiUrl), {
			method: 'POST',
			headers,
			body: request.body,
			// @ts-expect-error duplex is required for streaming bodies in undici/Node tests
			duplex: 'half',
		});
		const outHeaders = new Headers({ 'content-type': upstream.headers.get('content-type') ?? 'application/json' });
		if (refreshedToken) {
			const secure = url.protocol === 'https:' ? '; Secure' : '';
			outHeaders.set('set-cookie', `access_token=${encodeURIComponent(refreshedToken)}; Path=/; Max-Age=2592000; HttpOnly; SameSite=Lax${secure}`);
		}
		return new Response(upstream.body, {
			status: upstream.status,
			headers: outHeaders,
		});
	} catch {
		return new Response(null, { status: 502 });
	}
}

/**
 * @param {Request} request
 * @param {string} projectId
 * @param {Record<string, unknown>} env
 * @param {{ waitUntil?: (p: Promise<unknown>) => void } | undefined} ctx
 * @param {typeof fetch} fetcher
 */
async function handleSiteReportProxy(request, projectId, env, ctx, fetcher) {
	const ok = new Response(null, { status: 204, headers: { 'access-control-allow-origin': '*' } });
	let bytes;
	try {
		bytes = new Uint8Array(await request.arrayBuffer());
	} catch {
		return ok;
	}
	if (bytes.byteLength === 0 || bytes.byteLength > MAX_REPORT_BYTES) return ok;

	const forward = fetcher(new URL(`/api/hooks/sites/${projectId}`, resolveApiUrl(env)), {
		method: 'POST',
		headers: { 'content-length': String(bytes.byteLength) },
		body: bytes,
	}).catch(() => {});

	if (ctx?.waitUntil) ctx.waitUntil(forward);
	else await forward;
	return ok;
}

/**
 * @param {string} token
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 */
async function handleOneClickUnsubscribeProxy(token, env, fetcher) {
	try {
		const upstream = await fetcher(new URL('/api/email/unsubscribe', resolveApiUrl(env)), {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ token }),
		});
		const status = upstream.status < 300 ? 200 : upstream.status === 404 ? 404 : 502;
		return new Response(status === 200 ? 'Unsubscribed' : '', {
			status,
			headers: { 'content-type': 'text/plain; charset=utf-8' },
		});
	} catch {
		return new Response('', { status: 502, headers: { 'content-type': 'text/plain; charset=utf-8' } });
	}
}

/** @param {Record<string, unknown>} env */
function resolveAssetsHost(env) {
	const raw = typeof env?.PUBLIC_ASSETS_HOST === 'string' ? env.PUBLIC_ASSETS_HOST.trim().toLowerCase() : '';
	return raw || 'assets.nomi.build';
}

const PUBLIC_ASSET_REQ_HEADERS = ['range', 'if-none-match', 'if-modified-since'];
const PUBLIC_ASSET_RES_HEADERS = [
	'content-type',
	'content-length',
	'content-range',
	'accept-ranges',
	'cache-control',
	'etag',
	'access-control-allow-origin',
	'cross-origin-resource-policy',
	'x-content-type-options',
	'content-disposition',
];

/**
 * @param {Request} request
 * @param {string} upstreamPath
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 */
async function handlePublicUpstreamProxy(request, upstreamPath, env, fetcher, ensureCrossOrigin = false) {
	if (request.method !== 'GET' && request.method !== 'HEAD') {
		return new Response('Method Not Allowed', { status: 405, headers: { allow: 'GET, HEAD' } });
	}
	const headers = new Headers();
	for (const name of PUBLIC_ASSET_REQ_HEADERS) {
		const value = request.headers.get(name);
		if (value) headers.set(name, value);
	}
	try {
		const upstream = await fetcher(new URL(upstreamPath, resolveApiUrl(env)), {
			method: request.method,
			headers,
		});
		const outHeaders = new Headers();
		for (const name of PUBLIC_ASSET_RES_HEADERS) {
			const value = upstream.headers.get(name);
			if (value) outHeaders.set(name, value);
		}
		if (ensureCrossOrigin && upstream.status < 400) {
			if (!outHeaders.has('access-control-allow-origin')) outHeaders.set('access-control-allow-origin', '*');
			if (!outHeaders.has('cross-origin-resource-policy')) outHeaders.set('cross-origin-resource-policy', 'cross-origin');
		}
		return new Response(request.method === 'HEAD' ? null : upstream.body, {
			status: upstream.status,
			headers: outHeaders,
		});
	} catch {
		return new Response('Bad Gateway', { status: 502, headers: { 'content-type': 'text/plain; charset=utf-8' } });
	}
}

/**
 * @param {Request} request
 * @param {string} assetPath
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 */
async function handlePublicAssetProxy(request, assetPath, env, fetcher) {
	if (request.method !== 'GET' && request.method !== 'HEAD') {
		return new Response('Method Not Allowed', { status: 405, headers: { allow: 'GET, HEAD' } });
	}
	const cleanPath = assetPath.replace(/^\/+/, '');
	if (!cleanPath) {
		return new Response('Not Found', { status: 404, headers: { 'content-type': 'text/plain; charset=utf-8' } });
	}
	return handlePublicUpstreamProxy(request, `/api/public/assets/${cleanPath}`, env, fetcher, false);
}

/**
 * @param {Request} request
 * @param {string} projectId
 * @param {string} mediaId
 * @param {string} encodedFile
 * @param {Record<string, unknown>} env
 * @param {typeof fetch} fetcher
 */
async function handleSiteMediaProxy(request, projectId, mediaId, encodedFile, env, fetcher) {
	return handlePublicUpstreamProxy(
		request,
		`/api/hooks/sites/${projectId}/media/${mediaId}/${encodedFile}`,
		env,
		fetcher,
		true,
	);
}

/**
 * Builds the Cloudflare Worker fetch handler around a SvelteKit worker.
 * @param {{ fetch: (request: Request, env: Record<string, unknown>, ctx: unknown) => Promise<Response> | Response }} sveltekitWorker
 * @param {{ fetcher?: typeof fetch, WebSocketPair?: typeof WebSocketPair }} [deps]
 */
export function createCloudflareHandler(sveltekitWorker, deps = {}) {
	const fetcher = deps.fetcher ?? fetch;
	return {
		/**
		 * @param {Request} request
		 * @param {Record<string, unknown>} env
		 * @param {{ waitUntil?: (p: Promise<unknown>) => void }} ctx
		 */
		async fetch(request, env, ctx) {
			const url = new URL(request.url);

			const project = previewProject(url.host, typeof env?.PREVIEW_HOST_SUFFIX === 'string' ? env.PREVIEW_HOST_SUFFIX : undefined);
			if (project !== undefined) {
				return project ? servePreview(request, project, { apiUrl: resolveApiUrl(env), fetcher }) : new Response(null, { status: 404 });
			}

			if (url.hostname.toLowerCase() === resolveAssetsHost(env)) {
				return handlePublicAssetProxy(request, url.pathname, env, fetcher);
			}

			if (url.pathname.startsWith(PUBLIC_ASSET_PATH_PREFIX)) {
				return handlePublicAssetProxy(request, url.pathname.slice(PUBLIC_ASSET_PATH_PREFIX.length), env, fetcher);
			}

			if (VITE_PROBE_PATH.test(url.pathname)) {
				return new Response('Not Found', { status: 404, headers: { 'content-type': 'text/plain; charset=utf-8' } });
			}

			if (request.headers.get('upgrade')?.toLowerCase() === 'websocket') {
				const upstreamPath = matchWsRoute(url.pathname);
				if (upstreamPath) {
					const PairCtor = deps.WebSocketPair ?? globalThis.WebSocketPair;
					return handleWebSocketProxy(request, url, upstreamPath, env, fetcher, PairCtor);
				}
			}

			if (request.method === 'GET' || request.method === 'HEAD') {
				const mediaMatch = url.pathname.match(SITE_MEDIA_PATH);
				if (mediaMatch) {
					return handleSiteMediaProxy(request, mediaMatch[1], mediaMatch[2], mediaMatch[3], env, fetcher);
				}
			}

			if (request.method === 'POST') {
				const uploadTarget = matchUploadRoute(url.pathname);
				if (uploadTarget) return handleUploadProxy(request, url, uploadTarget, env, fetcher);

				const reportMatch = url.pathname.match(REPORT_PATH);
				if (reportMatch) return handleSiteReportProxy(request, reportMatch[1], env, ctx, fetcher);

				const unsubMatch = url.pathname.match(ONE_CLICK_PATH);
				if (unsubMatch) return handleOneClickUnsubscribeProxy(unsubMatch[1], env, fetcher);
			}

			return sveltekitWorker.fetch(request, env, ctx);
		},
	};
}
