import { Readable } from 'node:stream';

// Each workspace's preview has a host of its own, `<project id>PREVIEW_HOST_SUFFIX`: a dev server
// names its files and its live-reload socket from the root of its host, and what a project's code
// does there must not run as Nomi. The address the project page frames carries a grant from the
// backend; opening it swaps the grant for a cookie the app can't read, and every request after
// that goes to the backend, which checks it. Shared by server.js and the Cloudflare Worker.

const GRANT_COOKIE = '__Host-nomi-preview';
const GRANT_HEADER = 'x-nomi-preview-grant';
const STATE_HEADER = 'x-nomi-preview-state';
const OPEN_PATH = '/__nomi/open';
const GRANT = /^[A-Za-z0-9._-]{1,256}$/;
const GRANT_SECONDS = 12 * 60 * 60;
const SUFFIX = /^[-.][a-z0-9-]+(\.[a-z0-9-]+)*(:\d+)?$/;
const LABEL = /^[0-9a-f]{32}$/;
/** What belongs to one connection, which `fetch` sets itself or refuses. */
const CONNECTION_HEADERS = ['host', 'connection', 'keep-alive', 'transfer-encoding', 'content-length', 'expect', 'te', 'trailer', 'proxy-connection'];

/** @param {string | undefined} suffix */
function cleanSuffix(suffix) {
	const clean = suffix?.trim().toLowerCase() ?? '';
	return SUFFIX.test(clean) ? clean : null;
}

/**
 * The project a host belongs to: undefined for a host that isn't a preview's, null for a preview
 * host that names no project.
 * @param {string | undefined | null} host
 * @param {string | undefined} suffix
 * @returns {string | null | undefined}
 */
export function previewProject(host, suffix) {
	const end = cleanSuffix(suffix);
	const name = host?.toLowerCase();
	if (!end || !name?.endsWith(end)) return undefined;
	const label = name.slice(0, -end.length);
	return LABEL.test(label) ? label.replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, '$1-$2-$3-$4-$5') : null;
}

/**
 * The address that opens a project's preview; null when no preview host is set up.
 * @param {string} projectId
 * @param {string} grant
 * @param {string | undefined} suffix
 * @returns {string | null}
 */
export function previewAddress(projectId, grant, suffix) {
	const end = cleanSuffix(suffix);
	if (!end) return null;
	const scheme = /\.localhost(:\d+)?$/.test(end) ? 'http' : 'https';
	return `${scheme}://${projectId.replaceAll('-', '').toLowerCase()}${end}${OPEN_PATH}?grant=${encodeURIComponent(grant)}`;
}

/** @type {Record<string, { en: [string, string], id: [string, string] }>} */
const COPY = {
	waking: {
		en: ['Waking up your app', 'This usually takes a few seconds.'],
		id: ['Membangunkan aplikasimu', 'Biasanya hanya beberapa detik.'],
	},
	failed: {
		en: ['The preview isn’t available right now', 'Go back to the project and start the preview again.'],
		id: ['Pratinjau sedang tidak tersedia', 'Kembali ke proyek, lalu mulai lagi pratinjaunya.'],
	},
	expired: {
		en: ['This preview link has ended', 'Open the preview again from the project.'],
		id: ['Tautan pratinjau ini sudah berakhir', 'Buka lagi pratinjaunya dari proyek.'],
	},
	closed: {
		en: ['You can’t open this preview', 'Ask the project’s owner to give you access.'],
		id: ['Kamu tidak bisa membuka pratinjau ini', 'Minta akses ke pemilik proyek.'],
	},
	unanswered: {
		en: ['Your app didn’t answer', 'It may still be starting. If this stays, check the project’s console.'],
		id: ['Aplikasimu tidak menjawab', 'Mungkin masih dimulai. Kalau tetap begini, cek konsol proyek.'],
	},
};

/**
 * Why Nomi, rather than the app, answered: a page for someone looking, a line for anything else.
 * @param {Request} request
 * @param {string} state
 * @param {number} status
 */
function explain(request, state, status) {
	const language = /^\s*id\b/i.test(request.headers.get('accept-language') ?? '') ? 'id' : 'en';
	const [title, detail] = (COPY[state] ?? COPY.failed)[language];
	const headers = new Headers({ 'cache-control': 'no-store', 'content-type': 'text/plain; charset=utf-8', 'x-content-type-options': 'nosniff' });
	if (state === 'waking') headers.set('retry-after', '3');
	if (request.method !== 'GET' || !request.headers.get('accept')?.includes('text/html')) return new Response(`${title}. ${detail}`, { status, headers });
	headers.set('content-type', 'text/html; charset=utf-8');
	headers.set('content-security-policy', "default-src 'none'; style-src 'unsafe-inline'");
	const refresh = state === 'waking' ? '<meta http-equiv="refresh" content="3">' : '';
	const html = `<!doctype html><html lang="${language}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width">${refresh}<title>${title}</title><style>:root{color-scheme:light dark}body{margin:0;min-height:100vh;display:grid;place-content:center;padding:24px;box-sizing:border-box;text-align:center;font:14px/20px system-ui,sans-serif}h1{margin:0 0 4px;font-size:18px;line-height:24px;font-weight:500;text-wrap:balance}p{margin:0;opacity:.65;text-wrap:balance}</style></head><body><main role="status"><h1>${title}</h1><p>${detail}</p></main></body></html>`;
	return new Response(html, { status, headers });
}

/**
 * Splits the grant from the cookies that are the app's own.
 * @param {string | null | undefined} header
 */
function splitCookies(header) {
	/** @type {string | undefined} */
	let grant;
	const own = [];
	for (const pair of (header ?? '').split(';').map((part) => part.trim()).filter(Boolean)) {
		if (pair.startsWith(`${GRANT_COOKIE}=`)) grant = pair.slice(GRANT_COOKIE.length + 1);
		else own.push(pair);
	}
	return { grant: grant && GRANT.test(grant) ? grant : undefined, cookies: own.join('; ') };
}

/**
 * The backend rewrites `Origin` to the app's own, so a request another site made is stopped here:
 * the app could no longer tell.
 * @param {string | null | undefined} origin
 * @param {string} host
 */
function fromElsewhere(origin, host) {
	if (!origin) return false;
	try {
		return new URL(origin).host !== host.toLowerCase();
	} catch {
		return true;
	}
}

/** @param {string} projectId @param {string} pathAndQuery */
const backendPath = (projectId, pathAndQuery) => `/api/projects/${projectId}/sandbox/preview${pathAndQuery}`;

/**
 * Answers one request on a project's preview host. A WebSocket's 101 is handed back as it came,
 * which is how a Worker relays it.
 * @param {Request} request
 * @param {string} projectId
 * @param {{ apiUrl: string, fetcher?: typeof fetch }} options
 * @returns {Promise<Response>}
 */
export async function servePreview(request, projectId, { apiUrl, fetcher = fetch }) {
	const url = new URL(request.url);
	if (url.pathname === OPEN_PATH || url.pathname.startsWith(`${OPEN_PATH}/`)) {
		const grant = url.searchParams.get('grant') ?? '';
		if (!GRANT.test(grant)) return explain(request, 'expired', 401);
		url.searchParams.delete('grant');
		const page = url.pathname.slice(OPEN_PATH.length).replace(/^\/+/, '');
		return new Response(null, {
			status: 303,
			headers: {
				location: `/${page}${url.search}`,
				'set-cookie': `${GRANT_COOKIE}=${grant}; Path=/; Max-Age=${GRANT_SECONDS}; HttpOnly; Secure; SameSite=None; Partitioned`,
				'cache-control': 'no-store',
				'referrer-policy': 'no-referrer',
			},
		});
	}
	const socket = request.headers.get('upgrade')?.toLowerCase() === 'websocket';
	const reads = request.method === 'GET' || request.method === 'HEAD';
	if ((socket || !reads) && fromElsewhere(request.headers.get('origin'), url.host)) return new Response(null, { status: 403 });

	const headers = new Headers(request.headers);
	for (const name of CONNECTION_HEADERS) headers.delete(name);
	if (!socket) headers.delete('upgrade');
	const { grant, cookies } = splitCookies(headers.get('cookie'));
	if (cookies) headers.set('cookie', cookies);
	else headers.delete('cookie');
	headers.delete(GRANT_HEADER);
	if (grant) headers.set(GRANT_HEADER, grant);

	let answer;
	try {
		answer = await fetcher(new URL(backendPath(projectId, url.pathname + url.search), apiUrl), {
			method: request.method,
			headers,
			body: reads ? undefined : request.body,
			redirect: 'manual',
			// @ts-expect-error duplex is required for streaming bodies in undici/Node
			duplex: 'half',
		});
	} catch (error) {
		console.error('workspace preview: backend unreachable', error instanceof Error ? error.message : error);
		return explain(request, 'failed', 502);
	}
	if (answer.status === 101) return answer;
	const state = answer.headers.get(STATE_HEADER);
	if (state) {
		await answer.body?.cancel();
		return explain(request, state, answer.status);
	}
	return new Response(answer.body, { status: answer.status, statusText: answer.statusText, headers: new Headers(answer.headers) });
}

/**
 * @typedef {Object} PreviewOptions
 * @property {string} [apiUrl]
 * @property {string} [previewHostSuffix] Defaults to PREVIEW_HOST_SUFFIX.
 */

/**
 * The project a Node request's host previews; see {@link previewProject}.
 * @param {import('node:http').IncomingMessage} req
 * @param {PreviewOptions} options
 */
export const requestedProject = (req, options) => previewProject(req.headers.host, options.previewHostSuffix ?? process.env.PREVIEW_HOST_SUFFIX);

/**
 * What a preview socket sends upstream; null when another site opened it.
 * @param {import('node:http').IncomingMessage} req
 * @param {string} projectId
 */
export function previewSocket(req, projectId) {
	if (fromElsewhere(req.headers.origin, req.headers.host ?? '')) return null;
	const { grant, cookies } = splitCookies(req.headers.cookie);
	/** @type {Record<string, string>} */
	const headers = {};
	if (req.headers.origin) headers.origin = req.headers.origin;
	if (cookies) headers.cookie = cookies;
	if (grant) headers[GRANT_HEADER] = grant;
	const protocols = (req.headers['sec-websocket-protocol'] ?? '').split(',').map((name) => name.trim()).filter(Boolean);
	const { pathname, search } = new URL(req.url ?? '/', 'http://preview');
	return { path: backendPath(projectId, pathname + search), headers, protocols };
}

/**
 * Serves a request to a preview host on Node; returns false for every other host.
 * @param {import('node:http').IncomingMessage} req
 * @param {import('node:http').ServerResponse} res
 * @param {PreviewOptions} [options]
 */
export function handlePreviewHost(req, res, options = {}) {
	const project = requestedProject(req, options);
	if (project === undefined) return false;
	if (project === null) {
		res.writeHead(404).end();
		return true;
	}
	void relayHttp(req, res, project, options.apiUrl ?? process.env.API_URL ?? 'http://localhost:8080').catch(() => res.destroy());
	return true;
}

/**
 * @param {import('node:http').IncomingMessage} req
 * @param {import('node:http').ServerResponse} res
 * @param {string} project
 * @param {string} apiUrl
 */
async function relayHttp(req, res, project, apiUrl) {
	const headers = new Headers();
	for (let i = 0; i < req.rawHeaders.length; i += 2) headers.append(req.rawHeaders[i], req.rawHeaders[i + 1]);
	// Node's fetch would unpack a compressed answer and leave its headers saying it still is.
	headers.set('accept-encoding', 'identity');
	const reads = req.method === 'GET' || req.method === 'HEAD';
	const gone = new AbortController();
	res.on('close', () => gone.abort());
	const request = new Request(`http://${req.headers.host}${req.url}`, {
		method: req.method,
		headers,
		body: reads ? undefined : /** @type {ReadableStream} */ (Readable.toWeb(req)),
		// @ts-expect-error duplex is required for streaming bodies in undici/Node
		duplex: 'half',
	});
	const answer = await servePreview(request, project, { apiUrl, fetcher: (url, init) => fetch(url, { ...init, signal: gone.signal }) });
	/** @type {Record<string, string | string[]>} */
	const out = {};
	for (const [name, value] of answer.headers) if (!CONNECTION_HEADERS.includes(name) && name !== 'set-cookie') out[name] = value;
	const cookies = answer.headers.getSetCookie();
	if (cookies.length) out['set-cookie'] = cookies;
	res.writeHead(answer.status, out);
	if (answer.body) Readable.fromWeb(/** @type {import('node:stream/web').ReadableStream} */ (answer.body)).on('error', () => res.destroy()).pipe(res);
	else res.end();
}
