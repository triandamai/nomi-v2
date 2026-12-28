import { createServer } from 'node:http';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { WebSocket, WebSocketServer } from 'ws';
import { handlePreviewHost, previewAddress, previewProject, previewSocket, servePreview } from './preview-host.js';
import { attachWsProxy } from './ws-proxy.js';

const PROJECT = '11111111-2222-3333-4444-555555555555';
const LABEL = PROJECT.replaceAll('-', '');
const SUFFIX = '-preview.nomi.test';
const ORIGIN = `https://${LABEL}${SUFFIX}`;
const COOKIE = '__Host-nomi-preview';
const GRANT = 'abc.123.def';

/** @param {string} path @param {RequestInit} [init] */
const ask = (path, init) => new Request(`${ORIGIN}${path}`, init);

/** @param {(url: string, init: RequestInit) => Response | Promise<Response>} answer */
function backend(answer) {
	const fetcher = vi.fn(async (/** @type {URL} */ url, /** @type {RequestInit} */ init) => answer(String(url), init));
	return { fetcher, options: { apiUrl: 'https://api.nomi.test', fetcher: /** @type {typeof fetch} */ (/** @type {unknown} */ (fetcher)) } };
}

describe('a workspace’s own preview address', () => {
	it('names one project, and tells Nomi’s hosts from a made-up preview host', () => {
		expect(previewProject(`${LABEL}${SUFFIX}`, SUFFIX)).toBe(PROJECT);
		expect(previewProject(`${LABEL.toUpperCase()}${SUFFIX}`, SUFFIX)).toBe(PROJECT);
		expect(previewProject(`${LABEL}-preview.localhost:3000`, '-preview.localhost:3000')).toBe(PROJECT);
		expect(previewProject('app.nomi.test', SUFFIX)).toBeUndefined();
		expect(previewProject(`${LABEL}${SUFFIX}.evil.test`, SUFFIX)).toBeUndefined();
		expect(previewProject(`${LABEL}${SUFFIX}`, undefined)).toBeUndefined();
		expect(previewProject(`${LABEL}${SUFFIX}`, 'nomi.test')).toBeUndefined();
		expect(previewProject(`nothing${SUFFIX}`, SUFFIX)).toBeNull();
	});

	it('opens over https, or http on this computer only', () => {
		expect(previewAddress(PROJECT, GRANT, SUFFIX)).toBe(`${ORIGIN}/__nomi/open?grant=${GRANT}`);
		expect(previewAddress(PROJECT, GRANT, '-preview.localhost:3000')).toBe(`http://${LABEL}-preview.localhost:3000/__nomi/open?grant=${GRANT}`);
		expect(previewAddress(PROJECT, GRANT, '')).toBeNull();
		expect(previewAddress(PROJECT, GRANT, 'nomi.test')).toBeNull();
	});

	it('swaps the grant in the address for a cookie the app can’t read, and leaves no trace of it', async () => {
		const { fetcher, options } = backend(() => new Response());
		const opened = await servePreview(ask(`/__nomi/open?grant=${GRANT}`), PROJECT, options);
		expect(opened.status).toBe(303);
		expect(opened.headers.get('location')).toBe('/');
		expect(opened.headers.get('referrer-policy')).toBe('no-referrer');
		expect(opened.headers.get('cache-control')).toBe('no-store');
		const cookie = opened.headers.get('set-cookie') ?? '';
		expect(cookie.startsWith(`${COOKIE}=${GRANT}; `)).toBe(true);
		for (const attribute of ['Path=/', 'HttpOnly', 'Secure', 'SameSite=None', 'Partitioned']) expect(cookie).toContain(attribute);
		const forged = await servePreview(ask(`/__nomi/open?grant=${encodeURIComponent('a; Domain=nomi.test')}`), PROJECT, options);
		expect(forged.headers.get('set-cookie')).toBeNull();
		expect(forged.status).toBe(401);
		expect(fetcher).not.toHaveBeenCalled();
	});

	it('opens the page the address names, without the grant and never on another site', async () => {
		const { options } = backend(() => new Response());
		const to = async (path) => (await servePreview(ask(path), PROJECT, options)).headers.get('location');
		expect(await to(`/__nomi/open/menu/kopi?grant=${GRANT}&kategori=es`)).toBe('/menu/kopi?kategori=es');
		expect(await to(`/__nomi/open/?grant=${GRANT}`)).toBe('/');
		expect(await to(`/__nomi/open//evil.example/a?grant=${GRANT}`)).toBe('/evil.example/a');
		expect(await to(`/__nomi/opened?grant=${GRANT}`)).toBeNull();
	});

	it('sends each request on as it came, with the grant apart from the app’s own cookies', async () => {
		const { fetcher, options } = backend(async (_url, init) => {
			expect(await new Response(init.body).text()).toBe('{"a":1}');
			const headers = new Headers({ 'content-type': 'application/json', 'x-app': 'yes' });
			headers.append('set-cookie', 'a=1; Path=/');
			headers.append('set-cookie', 'b=2; Path=/');
			return new Response('made', { status: 201, headers });
		});
		const answer = await servePreview(
			ask('/src/a%20b.ts?t=1&x=%2F', { method: 'POST', body: '{"a":1}', headers: { cookie: `s=1; ${COOKIE}=${GRANT}; t=2`, origin: ORIGIN, 'content-type': 'application/json', 'x-nomi-preview-grant': 'mine' } }),
			PROJECT,
			options,
		);
		expect([answer.status, await answer.text(), answer.headers.get('x-app')]).toEqual([201, 'made', 'yes']);
		expect(answer.headers.getSetCookie()).toEqual(['a=1; Path=/', 'b=2; Path=/']);
		const [url, init] = fetcher.mock.calls[0];
		expect(String(url)).toBe(`https://api.nomi.test/api/projects/${PROJECT}/sandbox/preview/src/a%20b.ts?t=1&x=%2F`);
		expect(init).toMatchObject({ method: 'POST', redirect: 'manual' });
		const sent = new Headers(init.headers);
		expect(sent.get('x-nomi-preview-grant')).toBe(GRANT);
		expect(sent.get('cookie')).toBe('s=1; t=2');
		expect(sent.get('content-type')).toBe('application/json');
	});

	it('refuses other sites’ writes and sockets, which the app would take for its own', async () => {
		const { fetcher, options } = backend(() => new Response('read'));
		const cookie = `${COOKIE}=${GRANT}`;
		for (const origin of ['https://evil.test', 'null']) {
			expect((await servePreview(ask('/', { method: 'POST', headers: { cookie, origin } }), PROJECT, options)).status).toBe(403);
			expect((await servePreview(ask('/', { headers: { cookie, origin, upgrade: 'websocket' } }), PROJECT, options)).status).toBe(403);
		}
		expect(fetcher).not.toHaveBeenCalled();
		expect((await servePreview(ask('/', { headers: { cookie, origin: 'https://evil.test' } }), PROJECT, options)).status).toBe(200);
	});

	it('says in plain words why Nomi answered, and never a code', async () => {
		const { options } = backend(() => new Response('raw reason', { status: 503, headers: { 'x-nomi-preview-state': state, 'retry-after': '3' } }));
		let state = 'waking';
		const page = async (language = 'en') => {
			const response = await servePreview(ask('/', { headers: { accept: 'text/html', 'accept-language': language } }), PROJECT, options);
			return { response, html: await response.text() };
		};
		const waking = await page();
		expect(waking.response.status).toBe(503);
		expect(waking.response.headers.get('content-type')).toBe('text/html; charset=utf-8');
		expect(waking.response.headers.get('cache-control')).toBe('no-store');
		expect(waking.response.headers.get('x-nomi-preview-state')).toBeNull();
		expect(waking.html).toContain('http-equiv="refresh"');
		expect(waking.html).toContain('Waking up your app');
		expect((await page('id-ID,id;q=0.9')).html).toContain('lang="id"');
		const titles = new Set();
		for (state of ['failed', 'expired', 'closed', 'unanswered']) {
			const { html } = await page();
			expect(html).not.toContain('http-equiv="refresh"');
			expect(html.slice(html.indexOf('<body>'))).not.toMatch(/raw reason|\b[45]\d\d\b/);
			titles.add(html.match(/<h1>(.*?)<\/h1>/)?.[1]);
		}
		expect(titles.size).toBe(4);
		const asset = await servePreview(ask('/src/main.ts'), PROJECT, options);
		expect([asset.status, asset.headers.get('content-type')]).toEqual([503, 'text/plain; charset=utf-8']);
	});

	it('leaves the app’s own error pages alone, and explains when Nomi can’t be reached', async () => {
		const own = await servePreview(ask('/x', { headers: { accept: 'text/html' } }), PROJECT, backend(() => new Response('app 404', { status: 404 })).options);
		expect([own.status, await own.text()]).toEqual([404, 'app 404']);
		const down = await servePreview(ask('/', { headers: { accept: 'text/html' } }), PROJECT, backend(() => Promise.reject(new Error('ECONNREFUSED 10.0.0.1'))).options);
		expect(down.status).toBe(502);
		expect(await down.text()).not.toMatch(/ECONNREFUSED|10\.0\.0\.1/);
	});
});

describe('the Node server’s preview hosts', () => {
	/** @type {(() => void)[]} */
	let cleanups = [];
	afterEach(() => {
		for (const clean of cleanups) clean();
		cleanups = [];
	});
	/** @param {import('node:http').Server} server */
	const listen = async (server) => {
		await new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(undefined)));
		cleanups.push(() => {
			server.closeAllConnections();
			server.close();
		});
		return /** @type {import('node:net').AddressInfo} */ (server.address()).port;
	};
	/** @param {string} apiUrl */
	const nomi = async (apiUrl) => {
		const options = { apiUrl, previewHostSuffix: SUFFIX };
		const server = createServer((req, res) => {
			if (!handlePreviewHost(req, res, options)) res.end('nomi');
		});
		attachWsProxy(server, options);
		return listen(server);
	};
	/** @param {number} port @param {string} host @param {Record<string, string>} [headers] @param {string} [body] */
	const call = (port, host, headers = {}, body) =>
		new Promise((resolve, reject) => {
			import('node:http').then(({ request }) => {
				const sent = request({ port, host: '127.0.0.1', path: '/a?b=1', method: body ? 'POST' : 'GET', headers: { host, ...headers } }, (res) => {
					let text = '';
					res.on('data', (chunk) => (text += chunk));
					res.on('end', () => resolve({ status: res.statusCode, text, headers: res.headers }));
				});
				sent.on('error', reject);
				sent.end(body);
			});
		});

	it('serves the workspace there and Nomi everywhere else', async () => {
		/** @type {unknown[]} */
		const seen = [];
		const api = await listen(
			createServer((req, res) => {
				let body = '';
				req.on('data', (chunk) => (body += chunk));
				req.on('end', () => {
					seen.push([req.method, req.url, req.headers['x-nomi-preview-grant'], body]);
					res.writeHead(200, { 'content-type': 'text/x-app', 'set-cookie': ['a=1', 'b=2'] }).end('app');
				});
			}),
		);
		const port = await nomi(`http://127.0.0.1:${api}`);
		expect(await call(port, 'app.nomi.test')).toMatchObject({ text: 'nomi' });
		expect(await call(port, `nothing${SUFFIX}`)).toMatchObject({ status: 404 });
		expect(await call(port, `${LABEL}${SUFFIX}`, { cookie: `${COOKIE}=${GRANT}` }, 'hello')).toMatchObject({ status: 200, text: 'app', headers: { 'content-type': 'text/x-app', 'set-cookie': ['a=1', 'b=2'] } });
		expect(seen).toEqual([['POST', `/api/projects/${PROJECT}/sandbox/preview/a?b=1`, GRANT, 'hello']]);
	});

	it('keeps a socket’s path inside its own preview', () => {
		const asked = previewSocket(/** @type {import('node:http').IncomingMessage} */ (/** @type {unknown} */ ({ url: '/../../../../me/activity/ws?x=1', headers: { host: `${LABEL}${SUFFIX}` } })), PROJECT);
		expect(asked?.path).toBe(`/api/projects/${PROJECT}/sandbox/preview/me/activity/ws?x=1`);
	});

	it('relays the dev server’s own socket with its protocol', async () => {
		const server = createServer();
		const sockets = new WebSocketServer({ server });
		/** @type {unknown[]} */
		const asked = [];
		sockets.on('connection', (ws, request) => {
			asked.push([request.url, request.headers['x-nomi-preview-grant'], request.headers.cookie]);
			ws.send('connected');
			ws.on('message', (data) => ws.send(`echo ${data}`));
		});
		const port = await nomi(`http://127.0.0.1:${await listen(server)}`);
		const dial = (/** @type {string} */ origin) => new WebSocket(`ws://127.0.0.1:${port}/?token=t`, 'vite-hmr', { headers: { host: `${LABEL}${SUFFIX}`, origin, cookie: `${COOKIE}=${GRANT}; s=1` } });
		const refused = await new Promise((resolve) => {
			const ws = dial('https://evil.test');
			ws.on('error', () => {});
			ws.on('unexpected-response', (_req, res) => resolve(res.statusCode));
		});
		expect(refused).toBe(403);
		const ws = dial(ORIGIN);
		/** @type {string[]} */
		const heard = [];
		await new Promise((resolve, reject) => {
			ws.on('error', reject);
			ws.on('message', (data) => {
				heard.push(String(data));
				if (heard.length === 1) ws.send('hi');
				else resolve(undefined);
			});
		});
		expect(ws.protocol).toBe('vite-hmr');
		expect(heard).toEqual(['connected', 'echo hi']);
		expect(asked).toEqual([['/api/projects/' + PROJECT + '/sandbox/preview/?token=t', GRANT, 's=1']]);
		ws.close();
	});
});
