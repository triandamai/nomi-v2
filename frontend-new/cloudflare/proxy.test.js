import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { previewAddress, previewProject } from '../ws-proxy/preview-host.js';
import { createCloudflareHandler, isSameOrigin, readCookie } from './proxy.js';

function makeFakeSocket() {
	/** @type {Map<string, Set<(ev: unknown) => void>>} */
	const listeners = new Map();
	return {
		accepted: false,
		closedCode: /** @type {number | undefined} */ (undefined),
		sent: /** @type {unknown[]} */ ([]),
		accept() {
			this.accepted = true;
		},
		send(/** @type {unknown} */ data) {
			this.sent.push(data);
		},
		close(/** @type {number | undefined} */ code) {
			this.closedCode = code;
		},
		addEventListener(/** @type {string} */ type, /** @type {(ev: unknown) => void} */ fn) {
			if (!listeners.has(type)) listeners.set(type, new Set());
			listeners.get(type)?.add(fn);
		},
		emit(/** @type {string} */ type, /** @type {unknown} */ ev = {}) {
			for (const fn of listeners.get(type) ?? []) fn(ev);
		},
	};
}

describe('Cloudflare worker proxy wrapper', () => {
	const fallback = { fetch: vi.fn(async () => new Response('from-sveltekit', { status: 200 })) };
	const env = { API_URL: 'https://api.nomi.test', APP_VERSION: 'v1.2.3' };

	it('parses cookies and checks same-origin', () => {
		expect(readCookie('a=1; access_token=tok%201; b=2', 'access_token')).toBe('tok 1');
		expect(readCookie(null, 'access_token')).toBeUndefined();
		const req = new Request('https://app.nomi.test/attachments', { headers: { origin: 'https://evil.test' } });
		expect(isSameOrigin(req, new URL(req.url))).toBe(false);
	});

	it('streams authenticated uploads and blocks cross-origin or signed-out callers', async () => {
		const calls = /** @type {{ url: string; headers: Headers; body: string }[]} */ ([]);
		const fetcher = vi.fn(async (input, init) => {
			const body = init?.body ? await new Response(init.body).text() : '';
			calls.push({ url: String(input), headers: new Headers(init?.headers), body });
			return new Response(JSON.stringify({ id: 'att-1' }), { status: 201, headers: { 'content-type': 'application/json' } });
		});
		const handler = createCloudflareHandler(fallback, { fetcher });

		const badOrigin = await handler.fetch(
			new Request('https://app.nomi.test/attachments', { method: 'POST', headers: { origin: 'https://other.test', cookie: 'access_token=t1' } }),
			env,
			{},
		);
		expect(badOrigin.status).toBe(403);

		const noCookie = await handler.fetch(new Request('https://app.nomi.test/attachments', { method: 'POST' }), env, {});
		expect(noCookie.status).toBe(401);

		const ok = await handler.fetch(
			new Request('https://app.nomi.test/attachments', {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'access_token=secret-jwt',
					'content-type': 'text/plain',
					'x-file-name': 'note.txt',
				},
				body: 'hello',
			}),
			env,
			{},
		);
		expect(ok.status).toBe(201);
		expect(await ok.json()).toEqual({ id: 'att-1' });
		expect(calls[0].url).toBe('https://api.nomi.test/api/attachments');
		expect(calls[0].headers.get('authorization')).toBe('Bearer secret-jwt');
		expect(calls[0].headers.get('x-client-version')).toBe('1.2.3');
		expect(calls[0].headers.get('x-file-name')).toBe('note.txt');
		expect(calls[0].body).toBe('hello');
	});

	it('forwards published site reports via waitUntil and always answers 204', async () => {
		const projectId = '11111111-2222-3333-4444-555555555555';
		const fetcher = vi.fn(async () => new Response(null, { status: 204 }));
		const pending = /** @type {Promise<unknown>[]} */ ([]);
		const handler = createCloudflareHandler(fallback, { fetcher });

		const res = await handler.fetch(
			new Request(`https://app.nomi.test/hooks/sites/${projectId}`, { method: 'POST', body: '{"type":"visit"}' }),
			env,
			{ waitUntil: (p) => pending.push(p) },
		);
		expect(res.status).toBe(204);
		expect(res.headers.get('access-control-allow-origin')).toBe('*');
		await Promise.all(pending);
		expect(fetcher).toHaveBeenCalledTimes(1);
		expect(String(fetcher.mock.calls[0][0])).toBe(`https://api.nomi.test/api/hooks/sites/${projectId}`);
	});

	it('forwards RFC 8058 one-click unsubscribe without requiring Origin', async () => {
		const token = 'a'.repeat(64);
		const fetcher = vi.fn(async () => new Response(null, { status: 200 }));
		const handler = createCloudflareHandler(fallback, { fetcher });

		const res = await handler.fetch(
			new Request(`https://app.nomi.test/unsubscribe/${token}/one-click`, {
				method: 'POST',
				body: 'List-Unsubscribe=One-Click',
			}),
			env,
			{},
		);
		expect(res.status).toBe(200);
		expect(await res.text()).toBe('Unsubscribed');
		expect(String(fetcher.mock.calls[0][0])).toBe('https://api.nomi.test/api/email/unsubscribe');
	});

	it('proxies WebSocket upgrades, refreshes expired tokens on 401, and pipes frames', async () => {
		const sessionId = '11111111-2222-3333-4444-555555555555';
		const upstreamWs = makeFakeSocket();
		let clientSocket;
		let serverSocket;
		class FakePair {
			constructor() {
				clientSocket = makeFakeSocket();
				serverSocket = makeFakeSocket();
				this[0] = clientSocket;
				this[1] = serverSocket;
			}
		}

		let wsCalls = 0;
		const fetcher = vi.fn(async (input, init) => {
			const target = String(input);
			if (target.endsWith('/api/auth/refresh')) {
				return new Response(JSON.stringify({ access_token: 'fresh-jwt' }), { status: 200 });
			}
			wsCalls++;
			const auth = new Headers(init?.headers).get('authorization');
			if (wsCalls === 1) {
				expect(auth).toBe('Bearer stale-jwt');
				return new Response(null, { status: 401 });
			}
			expect(auth).toBe('Bearer fresh-jwt');
			expect(new Headers(init?.headers).get('x-device-id')).toBe('dev-1');
			expect(new Headers(init?.headers).get('x-tab-id')).toBe('tab-9');
			return /** @type {Response} */ (/** @type {unknown} */ ({ status: 101, webSocket: upstreamWs }));
		});

		const OriginalResponse = globalThis.Response;
		class FakeResponse {
			/**
			 * @param {BodyInit | null | undefined} body
			 * @param {{ status?: number; webSocket?: unknown }} [init]
			 */
			constructor(body, init) {
				this.status = init?.status ?? 200;
				this.ok = this.status >= 200 && this.status < 300;
				this.webSocket = init?.webSocket;
				this.body = body;
			}
			async json() {
				return JSON.parse(String(this.body));
			}
		}
		// @ts-expect-error Node Response rejects status 101; stub for unit testing Cloudflare's 101 Response init.
		globalThis.Response = FakeResponse;
		try {
			const handler = createCloudflareHandler(fallback, { fetcher, WebSocketPair: /** @type {typeof WebSocketPair} */ (/** @type {unknown} */ (FakePair)) });
			const res = await handler.fetch(
				new Request(`https://app.nomi.test/chat/${sessionId}/ws?tab=tab-9`, {
					headers: {
						upgrade: 'websocket',
						origin: 'https://app.nomi.test',
						cookie: 'access_token=stale-jwt; refresh_token=ref-1; device_id=dev-1',
					},
				}),
				env,
				{},
			);
			expect(res.status).toBe(101);
			expect(serverSocket.accepted).toBe(true);
			expect(upstreamWs.accepted).toBe(true);

			serverSocket.emit('message', { data: 'ping' });
			expect(upstreamWs.sent).toEqual(['ping']);
			upstreamWs.emit('message', { data: 'pong' });
			expect(serverSocket.sent).toEqual(['pong']);
		} finally {
			globalThis.Response = OriginalResponse;
		}
	});

	it('drops Vite dev-server exploit probes with a quiet 404 before waking SvelteKit', async () => {
		const sveltekit = { fetch: vi.fn(async () => new Response('ok', { status: 200 })) };
		const handler = createCloudflareHandler(sveltekit);
		for (const path of ['/@id/__vite-browser-external:evil', '/@fs/etc/passwd', '/@vite/client']) {
			const res = await handler.fetch(new Request(`https://app.nomi.test${path}`), env, {});
			expect(res.status).toBe(404);
		}
		expect(sveltekit.fetch).not.toHaveBeenCalled();
	});

	it('proxies assets.nomi.build GET requests to backend /api/public/assets/* with Range header', async () => {
		const fetcher = vi.fn(
			async () =>
				new Response('video-chunk', {
					status: 206,
					headers: {
						'content-type': 'video/mp4',
						'content-range': 'bytes 0-10/100',
						'accept-ranges': 'bytes',
						'cache-control': 'public, max-age=3600',
					},
				}),
		);
		const sveltekit = { fetch: vi.fn(async () => new Response('from-sveltekit')) };
		const handler = createCloudflareHandler(sveltekit, { fetcher });
		const res = await handler.fetch(
			new Request('https://assets.nomi.build/waitlist/hero.mp4', { headers: { range: 'bytes=0-10' } }),
			{ ...env, PUBLIC_ASSETS_HOST: 'assets.nomi.build' },
			{},
		);
		expect(res.status).toBe(206);
		expect(res.headers.get('content-type')).toBe('video/mp4');
		expect(res.headers.get('content-range')).toBe('bytes 0-10/100');
		expect(await res.text()).toBe('video-chunk');
		expect(sveltekit.fetch).not.toHaveBeenCalled();
		const [calledUrl, calledInit] = fetcher.mock.calls[0];
		expect(String(calledUrl)).toBe('https://api.nomi.test/api/public/assets/waitlist/hero.mp4');
		expect(new Headers(calledInit.headers).get('range')).toBe('bytes=0-10');
	});

	it('streams /admin/storage/public/upload with x-file-name and x-asset-folder headers', async () => {
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ path: 'waitlist/demo.mp4' }), { status: 201, headers: { 'content-type': 'application/json' } }));
		const handler = createCloudflareHandler(fallback, { fetcher });
		const res = await handler.fetch(
			new Request('https://app.nomi.test/admin/storage/public/upload', {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'access_token=tok123',
					'content-type': 'video/mp4',
					'x-file-name': 'demo.mp4',
					'x-asset-folder': 'waitlist',
				},
				body: 'mp4-bytes',
			}),
			env,
			{},
		);
		expect(res.status).toBe(201);
		const [calledUrl, calledInit] = fetcher.mock.calls[0];
		expect(String(calledUrl)).toBe('https://api.nomi.test/api/admin/storage/public');
		const headers = new Headers(calledInit.headers);
		expect(headers.get('x-file-name')).toBe('demo.mp4');
		expect(headers.get('x-asset-folder')).toBe('waitlist');
		expect(headers.get('authorization')).toBe('Bearer tok123');
		expect(headers.get('content-length')).toBeNull();
	});

	it('refreshes access_token from refresh_token cookie when uploading to /admin/storage/public/upload', async () => {
		const fetcher = vi.fn(async (url) => {
			if (String(url).endsWith('/api/auth/refresh')) {
				return new Response(JSON.stringify({ access_token: 'fresh-tok' }), {
					status: 200,
					headers: { 'content-type': 'application/json' },
				});
			}
			return new Response(JSON.stringify({ path: 'waitlist/video.mp4' }), {
				status: 201,
				headers: { 'content-type': 'application/json' },
			});
		});
		const handler = createCloudflareHandler(fallback, { fetcher });
		const res = await handler.fetch(
			new Request('https://app.nomi.test/admin/storage/public/upload', {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'refresh_token=ref999',
					'content-type': 'video/mp4',
					'x-file-name': 'video.mp4',
				},
				body: 'video-bytes',
			}),
			env,
			{},
		);
		expect(res.status).toBe(201);
		expect(fetcher).toHaveBeenCalledTimes(2);
		const [uploadUrl, uploadInit] = fetcher.mock.calls[1];
		expect(String(uploadUrl)).toBe('https://api.nomi.test/api/admin/storage/public');
		expect(new Headers(uploadInit.headers).get('authorization')).toBe('Bearer fresh-tok');
	});

	it('proxies same-origin /public/assets/* GET and HEAD requests to backend /api/public/assets/* with Range support', async () => {
		const fetcher = vi.fn(
			async () =>
				new Response('video-chunk', {
					status: 206,
					headers: {
						'content-type': 'video/mp4',
						'content-range': 'bytes 0-10/100',
						'accept-ranges': 'bytes',
						'cache-control': 'public, max-age=3600',
					},
				}),
		);
		const sveltekit = { fetch: vi.fn(async () => new Response('from-sveltekit')) };
		const handler = createCloudflareHandler(sveltekit, { fetcher });
		const res = await handler.fetch(
			new Request('https://nomi.build/public/assets/waitlist/hero.mp4', { headers: { range: 'bytes=0-10' } }),
			env,
			{},
		);
		expect(res.status).toBe(206);
		expect(res.headers.get('content-type')).toBe('video/mp4');
		expect(res.headers.get('content-range')).toBe('bytes 0-10/100');
		expect(await res.text()).toBe('video-chunk');
		expect(sveltekit.fetch).not.toHaveBeenCalled();
		const [calledUrl, calledInit] = fetcher.mock.calls[0];
		expect(String(calledUrl)).toBe('https://api.nomi.test/api/public/assets/waitlist/hero.mp4');
		expect(new Headers(calledInit.headers).get('range')).toBe('bytes=0-10');
	});

	it('streams /admin/storage/public/multipart/part with multipart upload headers', async () => {
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ part_number: 2, etag: '"e2"' }), { status: 200, headers: { 'content-type': 'application/json' } }));
		const handler = createCloudflareHandler(fallback, { fetcher });
		const res = await handler.fetch(
			new Request('https://app.nomi.test/admin/storage/public/multipart/part', {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'access_token=tok123',
					'content-type': 'application/octet-stream',
					'x-upload-id': 'up-123',
					'x-part-number': '2',
					'x-asset-path': 'waitlist%2Fhero.mp4',
				},
				body: 'chunk-bytes',
			}),
			env,
			{},
		);
		expect(res.status).toBe(200);
		const [calledUrl, calledInit] = fetcher.mock.calls[0];
		expect(String(calledUrl)).toBe('https://api.nomi.test/api/admin/storage/public/multipart/part');
		const headers = new Headers(calledInit.headers);
		expect(headers.get('authorization')).toBe('Bearer tok123');
		expect(headers.get('x-upload-id')).toBe('up-123');
		expect(headers.get('x-part-number')).toBe('2');
		expect(headers.get('x-asset-path')).toBe('waitlist%2Fhero.mp4');
	});

	it('streams a part of a project file with its upload headers', async () => {
		const projectId = '11111111-2222-3333-4444-555555555555';
		const fetcher = vi.fn(async () => Response.json({ part_number: 3, etag: 'e3' }));
		const handler = createCloudflareHandler(fallback, { fetcher });
		const res = await handler.fetch(
			new Request(`https://app.nomi.test/projects/${projectId}/media/upload/part`, {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'access_token=tok123',
					'content-type': 'application/octet-stream',
					'x-upload-id': 'up-1',
					'x-part-number': '3',
					'x-media-id': 'm-1',
					'x-file-name': 'promo%20video.mp4',
				},
				body: 'chunk-bytes',
			}),
			env,
			{},
		);
		expect(res.status).toBe(200);
		const [calledUrl, calledInit] = fetcher.mock.calls[0];
		expect(String(calledUrl)).toBe(`https://api.nomi.test/api/projects/${projectId}/media/upload/part`);
		const headers = new Headers(calledInit.headers);
		expect(headers.get('authorization')).toBe('Bearer tok123');
		expect([headers.get('x-upload-id'), headers.get('x-part-number'), headers.get('x-media-id'), headers.get('x-file-name')]).toEqual(['up-1', '3', 'm-1', 'promo%20video.mp4']);
	});

	it('gives a workspace’s preview host to the workspace, socket included, and never to Nomi', async () => {
		const label = '11111111222233334444555555555555';
		const socket = /** @type {Response} */ (/** @type {unknown} */ ({ status: 101, webSocket: makeFakeSocket() }));
		const fetcher = vi.fn(async (_url, init) => (new Headers(init.headers).get('upgrade') ? socket : new Response('vite')));
		const sveltekit = { fetch: vi.fn(async () => new Response('from-sveltekit')) };
		const handler = createCloudflareHandler(sveltekit, { fetcher });
		const host = `https://${label}-preview.nomi.test`;
		const previews = { ...env, PREVIEW_HOST_SUFFIX: '-preview.nomi.test' };
		const cookie = '__Host-nomi-preview=g.1.x';

		const asset = await handler.fetch(new Request(`${host}/@vite/client`, { headers: { cookie } }), previews, {});
		expect(await asset.text(), 'the dev server’s own paths are not probes here').toBe('vite');
		expect(String(fetcher.mock.calls[0][0])).toBe('https://api.nomi.test/api/projects/11111111-2222-3333-4444-555555555555/sandbox/preview/@vite/client');
		const upgraded = await handler.fetch(new Request(`${host}/?token=t`, { headers: { cookie, origin: host, upgrade: 'websocket', 'sec-websocket-protocol': 'vite-hmr' } }), previews, {});
		expect(upgraded).toBe(socket);
		const sent = new Headers(fetcher.mock.calls[1][1].headers);
		expect([sent.get('x-nomi-preview-grant'), sent.get('sec-websocket-protocol')]).toEqual(['g.1.x', 'vite-hmr']);
		expect((await handler.fetch(new Request('https://nothing-preview.nomi.test/'), previews, {})).status).toBe(404);
		expect(sveltekit.fetch).not.toHaveBeenCalled();
	});

	it('streams project media, branding icon, seo banner, and showcase screenshot uploads without waking SvelteKit', async () => {
		const projectId = '11111111-2222-3333-4444-555555555555';
		const calls = /** @type {{ url: string; headers: Headers; body: string }[]} */ ([]);
		const fetcher = vi.fn(async (input, init) => {
			const body = init?.body ? await new Response(init.body).text() : '';
			calls.push({ url: String(input), headers: new Headers(init?.headers), body });
			return new Response(JSON.stringify({ ok: true }), { status: 201, headers: { 'content-type': 'application/json' } });
		});
		const sveltekit = { fetch: vi.fn(async () => new Response('from-sveltekit')) };
		const handler = createCloudflareHandler(sveltekit, { fetcher });

		const mediaRes = await handler.fetch(
			new Request(`https://app.nomi.test/projects/${projectId}/media/upload`, {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: 'access_token=tok-media',
					'content-type': 'image/png',
					'x-file-name': 'hero%20banner.png',
					'x-folder-path': 'photos',
				},
				body: 'png-data',
			}),
			env,
			{},
		);
		expect(mediaRes.status).toBe(201);
		expect(calls[0].url).toBe(`https://api.nomi.test/api/projects/${projectId}/media/upload`);
		expect(calls[0].headers.get('authorization')).toBe('Bearer tok-media');
		expect(calls[0].headers.get('content-type')).toBe('image/png');
		expect(calls[0].headers.get('x-file-name')).toBe('hero%20banner.png');
		expect(calls[0].headers.get('x-folder-path')).toBe('photos');
		expect(calls[0].body).toBe('png-data');

		for (const suffix of ['branding/icon', 'seo/banner', 'showcase/screenshots']) {
			const res = await handler.fetch(
				new Request(`https://app.nomi.test/projects/${projectId}/${suffix}`, {
					method: 'POST',
					headers: {
						origin: 'https://app.nomi.test',
						cookie: 'access_token=tok-media',
						'content-type': 'image/webp',
					},
					body: `bytes-${suffix}`,
				}),
				env,
				{},
			);
			expect(res.status).toBe(201);
		}
		expect(calls.slice(1).map((c) => c.url)).toEqual([
			`https://api.nomi.test/api/projects/${projectId}/branding/icon`,
			`https://api.nomi.test/api/projects/${projectId}/seo/banner`,
			`https://api.nomi.test/api/projects/${projectId}/showcase/screenshots`,
		]);
		expect(sveltekit.fetch).not.toHaveBeenCalled();
	});

	it('refreshes an expired access_token JWT before forwarding uploads and returns Set-Cookie', async () => {
		const part = (/** @type {object} */ obj) => Buffer.from(JSON.stringify(obj)).toString('base64url');
		const expiredJwt = `${part({ alg: 'HS256' })}.${part({ exp: Math.floor(Date.now() / 1000) - 30 })}.sig`;
		const projectId = '11111111-2222-3333-4444-555555555555';
		const fetcher = vi.fn(async (url) => {
			if (String(url).endsWith('/api/auth/refresh')) {
				return new Response(JSON.stringify({ access_token: 'fresh-jwt' }), {
					status: 200,
					headers: { 'content-type': 'application/json' },
				});
			}
			return new Response(JSON.stringify({ id: 'm1' }), {
				status: 201,
				headers: { 'content-type': 'application/json' },
			});
		});
		const handler = createCloudflareHandler(fallback, { fetcher });
		const res = await handler.fetch(
			new Request(`https://app.nomi.test/projects/${projectId}/media/upload`, {
				method: 'POST',
				headers: {
					origin: 'https://app.nomi.test',
					cookie: `access_token=${expiredJwt}; refresh_token=ref999`,
					'content-type': 'image/png',
					'x-file-name': 'photo.png',
				},
				body: 'photo-bytes',
			}),
			env,
			{},
		);
		expect(res.status).toBe(201);
		expect(fetcher).toHaveBeenCalledTimes(2);
		expect(String(fetcher.mock.calls[0][0])).toBe('https://api.nomi.test/api/auth/refresh');
		expect(String(fetcher.mock.calls[1][0])).toBe(`https://api.nomi.test/api/projects/${projectId}/media/upload`);
		expect(new Headers(fetcher.mock.calls[1][1].headers).get('authorization')).toBe('Bearer fresh-jwt');
		const setCookie = res.headers.get('set-cookie') ?? '';
		expect(setCookie).toContain('access_token=fresh-jwt');
		expect(setCookie).toContain('HttpOnly');
		expect(setCookie).toContain('SameSite=Lax');
		expect(setCookie).toContain('Secure');
	});

	it('proxies public site media GET with Range and HEAD unauthenticated without waking SvelteKit', async () => {
		const projectId = '11111111-2222-3333-4444-555555555555';
		const mediaId = '22222222-3333-4444-5555-666666666666';
		const fetcher = vi.fn(async (_url, init) => {
			if (init?.method === 'HEAD') {
				return new Response(null, {
					status: 200,
					headers: {
						'content-type': 'video/mp4',
						'content-length': '16',
						'accept-ranges': 'bytes',
						'cache-control': 'public, max-age=31536000, immutable',
					},
				});
			}
			return new Response('0123', {
				status: 206,
				headers: {
					'content-type': 'video/mp4',
					'content-range': 'bytes 0-3/16',
					'accept-ranges': 'bytes',
					'content-length': '4',
					'access-control-allow-origin': '*',
					'cross-origin-resource-policy': 'cross-origin',
				},
			});
		});
		const sveltekit = { fetch: vi.fn(async () => new Response('from-sveltekit')) };
		const handler = createCloudflareHandler(sveltekit, { fetcher });

		const getRes = await handler.fetch(
			new Request(`https://app.nomi.test/hooks/sites/${projectId}/media/${mediaId}/hero%20banner.mp4`, {
				headers: { range: 'bytes=0-3' },
			}),
			env,
			{},
		);
		expect(getRes.status).toBe(206);
		expect(getRes.headers.get('content-type')).toBe('video/mp4');
		expect(getRes.headers.get('content-range')).toBe('bytes 0-3/16');
		expect(getRes.headers.get('accept-ranges')).toBe('bytes');
		expect(getRes.headers.get('content-length')).toBe('4');
		expect(getRes.headers.get('access-control-allow-origin')).toBe('*');
		expect(getRes.headers.get('cross-origin-resource-policy')).toBe('cross-origin');
		expect(await getRes.text()).toBe('0123');
		expect(String(fetcher.mock.calls[0][0])).toBe(`https://api.nomi.test/api/hooks/sites/${projectId}/media/${mediaId}/hero%20banner.mp4`);
		expect(new Headers(fetcher.mock.calls[0][1].headers).get('range')).toBe('bytes=0-3');

		const headRes = await handler.fetch(
			new Request(`https://app.nomi.test/hooks/sites/${projectId}/media/${mediaId}/hero%20banner.mp4`, {
				method: 'HEAD',
			}),
			env,
			{},
		);
		expect(headRes.status).toBe(200);
		expect(await headRes.text()).toBe('');
		expect(headRes.headers.get('content-length')).toBe('16');
		expect(headRes.headers.get('accept-ranges')).toBe('bytes');
		expect(headRes.headers.get('access-control-allow-origin')).toBe('*');
		expect(headRes.headers.get('cross-origin-resource-policy')).toBe('cross-origin');
		expect(fetcher.mock.calls[1][1].method).toBe('HEAD');
		expect(sveltekit.fetch).not.toHaveBeenCalled();
	});

	it('delegates normal requests to SvelteKit', async () => {
		const handler = createCloudflareHandler(fallback);
		const res = await handler.fetch(new Request('https://app.nomi.test/chat'), env, {});
		expect(res.status).toBe(200);
		expect(await res.text()).toBe('from-sveltekit');
	});
});

describe('what a release deploys', () => {
	const { assets, env } = JSON.parse(readFileSync(new URL('../wrangler.jsonc', import.meta.url), 'utf8'));
	const project = '11111111-2222-3333-4444-555555555555';

	it('runs the worker first for dynamic project upload routes', () => {
		for (const pattern of [
			'/projects/*/media/upload',
			'/projects/*/media/upload/part',
			'/projects/*/branding/icon',
			'/projects/*/seo/banner',
			'/projects/*/showcase/screenshots',
		]) {
			expect(assets.run_worker_first).toContain(pattern);
		}
	});

	it.each([
		['production', '11111111222233334444555555555555-preview.nomi.build'],
		['staging', '11111111222233334444555555555555-preview-staging.nomi.build'],
	])('gives each workspace a preview host of its own (%s)', (name, host) => {
		const suffix = env[name].vars.PREVIEW_HOST_SUFFIX;
		expect(new URL(previewAddress(project, 'g.1.x', suffix) ?? 'about:blank').host).toBe(host);
		expect(previewProject(host, suffix)).toBe(project);
	});
});

describe('the web deploy', () => {
	it('leaves source maps out, since ours are over the 15 MiB Cloudflare accepts', () => {
		const config = JSON.parse(readFileSync(new URL('../wrangler.jsonc', import.meta.url), 'utf8'));
		expect(config.upload_source_maps).toBe(false);
	});
});
