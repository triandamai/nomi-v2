import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import router, { extractSubdomainSlug, normalizeHost } from './index.mjs';

function makeKv(initial = {}) {
	const store = new Map(Object.entries(initial));
	const reads = [];
	return {
		reads,
		async get(key, options) {
			reads.push({ key, options });
			if (!store.has(key)) return null;
			const raw = store.get(key);
			const wantJson = options === 'json' || (typeof options === 'object' && options?.type === 'json');
			if (wantJson) {
				return typeof raw === 'string' ? JSON.parse(raw) : raw;
			}
			return typeof raw === 'string' ? raw : JSON.stringify(raw);
		},
	};
}

function makeDispatcher(handlers = {}) {
	const calls = [];
	return {
		calls,
		get(slug) {
			if (!(slug in handlers)) {
				throw new Error(`Worker script '${slug}' does not exist in dispatch namespace`);
			}
			return {
				async fetch(request) {
					calls.push({ slug, url: request.url, forwardedHost: request.headers.get('x-forwarded-host') });
					return handlers[slug](request);
				},
			};
		},
	};
}

describe('cf-app-router helpers', () => {
	it('normalizes hostnames with uppercase, trailing dots, and ports', () => {
		assert.equal(normalizeHost('My-App.NomiApp.WB.id.:443'), 'my-app.nomiapp.wb.id');
		assert.equal(normalizeHost('shop.example.com'), 'shop.example.com');
	});

	it('extracts valid single-label slugs under the configured base domain', () => {
		assert.equal(extractSubdomainSlug('todo-3f9a2c.nomiapp.wb.id', 'nomiapp.wb.id'), 'todo-3f9a2c');
		assert.equal(extractSubdomainSlug('a.nomiapp.wb.id', 'nomiapp.wb.id'), 'a');
		assert.equal(extractSubdomainSlug('nomiapp.wb.id', 'nomiapp.wb.id'), null);
		assert.equal(extractSubdomainSlug('nested.sub.nomiapp.wb.id', 'nomiapp.wb.id'), null);
		assert.equal(extractSubdomainSlug('-bad.nomiapp.wb.id', 'nomiapp.wb.id'), null);
		assert.equal(extractSubdomainSlug('shop.example.com', 'nomiapp.wb.id'), null);
	});
});

describe('cf-app-router fetch handler', () => {
	it('answers health probe requests directly', async () => {
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: makeKv(),
			DISPATCHER: makeDispatcher(),
		};
		const res = await router.fetch(new Request('https://nomiapp.wb.id/__nomi_router_health'), env);
		assert.equal(res.status, 200);
		const body = await res.json();
		assert.deepEqual(body, { status: 'ok', base_domain: 'nomiapp.wb.id' });
		assert.equal(res.headers.get('x-nomi-router-previews'), '1');
	});

	it('dispatches <slug>.<base_domain> requests to the matching User Worker', async () => {
		const dispatcher = makeDispatcher({
			'kopi-1a2b3c': async (req) => new Response(`hello from ${new URL(req.url).pathname}`, { status: 200 }),
		});
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: makeKv(),
			DISPATCHER: dispatcher,
		};
		const res = await router.fetch(new Request('https://kopi-1a2b3c.nomiapp.wb.id/menu?hot=1'), env);
		assert.equal(res.status, 200);
		assert.equal(await res.text(), 'hello from /menu');
		assert.equal(dispatcher.calls.length, 1);
		assert.equal(dispatcher.calls[0].slug, 'kopi-1a2b3c');
		assert.equal(dispatcher.calls[0].forwardedHost, 'kopi-1a2b3c.nomiapp.wb.id');
	});

	it('dispatches verified custom domains via KV domain:<hostname> lookup with 60s cacheTtl', async () => {
		const dispatcher = makeDispatcher({
			'kopi-1a2b3c': async () => new Response('custom domain live', { status: 200 }),
		});
		const kv = makeKv({
			'domain:order.warungkopi.co.id': { slug: 'kopi-1a2b3c' },
		});
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: kv,
			DISPATCHER: dispatcher,
		};
		const res = await router.fetch(new Request('https://order.warungkopi.co.id/checkout'), env);
		assert.equal(res.status, 200);
		assert.equal(await res.text(), 'custom domain live');
		assert.equal(dispatcher.calls[0].slug, 'kopi-1a2b3c');
		assert.equal(dispatcher.calls[0].forwardedHost, 'order.warungkopi.co.id');
		assert.deepEqual(kv.reads, [
			{ key: 'domain:order.warungkopi.co.id', options: { type: 'json', cacheTtl: 60 } },
			{ key: 'app:kopi-1a2b3c', options: { type: 'json', cacheTtl: 60 } },
		]);
	});

	it('blocks apps marked offline in KV with 503 and no-store cache control', async () => {
		const dispatcher = makeDispatcher({
			'kopi-1a2b3c': async () => new Response('should not run', { status: 200 }),
		});
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: makeKv({
				'app:kopi-1a2b3c': { offline: true },
				'domain:order.warungkopi.co.id': { slug: 'kopi-1a2b3c' },
			}),
			DISPATCHER: dispatcher,
		};

		const subRes = await router.fetch(new Request('https://kopi-1a2b3c.nomiapp.wb.id/'), env);
		assert.equal(subRes.status, 503);
		assert.equal(subRes.headers.get('cache-control'), 'no-store');

		const customRes = await router.fetch(new Request('https://order.warungkopi.co.id/'), env);
		assert.equal(customRes.status, 503);
		assert.equal(dispatcher.calls.length, 0);
	});

	it('returns 404 for unknown custom domains, apex domain, and missing worker scripts', async () => {
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: makeKv(),
			DISPATCHER: makeDispatcher(),
		};

		const apexRes = await router.fetch(new Request('https://nomiapp.wb.id/'), env);
		assert.equal(apexRes.status, 404);

		const unknownDomainRes = await router.fetch(new Request('https://unknown.example.com/'), env);
		assert.equal(unknownDomainRes.status, 404);

		const missingWorkerRes = await router.fetch(new Request('https://ghost-app.nomiapp.wb.id/'), env);
		assert.equal(missingWorkerRes.status, 404);
	});

	it('returns 502 when a dispatched User Worker throws an unhandled runtime error', async () => {
		const dispatcher = makeDispatcher({
			'broken-app': async () => {
				throw new Error('Unhandled TypeError in user worker');
			},
		});
		const env = {
			APPS_BASE_DOMAIN: 'nomiapp.wb.id',
			APP_ROUTES: makeKv(),
			DISPATCHER: dispatcher,
		};
		const res = await router.fetch(new Request('https://broken-app.nomiapp.wb.id/'), env);
		assert.equal(res.status, 502);
	});

	describe('shared development links', () => {
		const token = '05f4761f5a2d4458768b69e1c8d80e4e';
		async function open(host, { routes, env = {}, headers = {} } = {}) {
			const seen = [];
			const real = globalThis.fetch;
			globalThis.fetch = async (request) => {
				seen.push(request);
				return new Response('from Nomi');
			};
			try {
				const all = {
					APPS_BASE_DOMAIN: 'nomiapp.web.id',
					NOMI_API_ORIGIN: 'https://api.nomi.test',
					NOMI_STAGING_API_ORIGIN: 'https://api-staging.nomi.test',
					APP_ROUTES: makeKv(routes ?? { previews: { key: 'live-key' }, 'previews-staging': { key: 'staging-key' } }),
					...env,
				};
				return { res: await router.fetch(new Request(`https://${host}/menu?meja=4`, { headers }), all), seen };
			} finally {
				globalThis.fetch = real;
			}
		}

		it('opens dev-<token> at Nomi, saying which address it was', async () => {
			const { res, seen } = await open(`dev-${token}.nomiapp.web.id`, { headers: { 'cf-connecting-ip': '203.0.113.7', 'x-forwarded-for': '10.0.0.1', 'x-nomi-router': 'guess' } });
			assert.equal(await res.text(), 'from Nomi');
			assert.equal(seen[0].url, 'https://api.nomi.test/menu?meja=4');
			assert.equal(seen[0].redirect, 'manual');
			assert.equal(seen[0].headers.get('x-forwarded-host'), `dev-${token}.nomiapp.web.id`);
			assert.equal(seen[0].headers.get('x-nomi-router'), 'live-key');
			assert.equal(seen[0].headers.get('x-nomi-opened'), `dev-${token}.nomiapp.web.id`);
			assert.equal(seen[0].headers.get('x-forwarded-for'), '203.0.113.7');
		});

		it('says the address in a header of its own, which a proxy on the way leaves alone', async () => {
			const { seen } = await open(`dev-${token}.nomiapp.web.id`, { headers: { 'x-nomi-opened': 'guess.example' } });
			assert.equal(seen[0].headers.get('x-nomi-opened'), `dev-${token}.nomiapp.web.id`);
		});

		it('sends staging links to staging', async () => {
			const { seen } = await open(`dev-${token}-staging.nomiapp.web.id`);
			assert.equal(seen[0].url, 'https://api-staging.nomi.test/menu?meja=4');
			assert.equal(seen[0].headers.get('x-nomi-router'), 'staging-key');
		});

		it('says so when Nomi has not shared anything yet', async () => {
			const { res, seen } = await open(`dev-${token}.nomiapp.web.id`, { routes: {} });
			assert.equal(res.status, 404);
			assert.equal(seen.length, 0);
		});

		it('leaves an app called dev-something alone and never gives it the key', async () => {
			const { seen } = await open('dev-tools-1a2b3c.nomiapp.web.id', { routes: { previews: { key: 'live-key' }, 'app:dev-tools-1a2b3c': { origin: 'https://tools.a.run.app' } }, headers: { 'x-nomi-router': 'guess' } });
			assert.equal(new URL(seen[0].url).host, 'tools.a.run.app');
			assert.equal(seen[0].headers.get('x-nomi-router'), null);
		});

		it('without Workers for Platforms, passes other apps on to where the domain points', async () => {
			const { res, seen } = await open('kopi-1a2b3c.nomiapp.web.id', { routes: {} });
			assert.equal(await res.text(), 'from Nomi');
			assert.equal(seen[0].url, 'https://kopi-1a2b3c.nomiapp.web.id/menu?meja=4');
		});
	});

	describe('apps hosted outside Cloudflare', () => {
		const origin = 'https://kopi-abc-et.a.run.app';
		async function through(url, init, initial, answer = () => new Response('from the origin')) {
			const seen = [];
			const real = globalThis.fetch;
			globalThis.fetch = async (request) => {
				seen.push(request);
				return answer(request);
			};
			try {
				const env = { APPS_BASE_DOMAIN: 'nomiapp.wb.id', APP_ROUTES: makeKv(initial), DISPATCHER: makeDispatcher() };
				return { res: await router.fetch(new Request(url, init), env), seen };
			} finally {
				globalThis.fetch = real;
			}
		}

		it('sends the request to the origin with the address the visitor used', async () => {
			const { res, seen } = await through(
				'https://kopi.nomiapp.wb.id/pesan?meja=4',
				{ method: 'POST', body: 'kopi susu', headers: { cookie: 'a=1', 'x-forwarded-host': 'evil.example' } },
				{ 'app:kopi': { origin } }
			);
			assert.equal(await res.text(), 'from the origin');
			assert.equal(seen[0].url, `${origin}/pesan?meja=4`);
			assert.equal(seen[0].method, 'POST');
			assert.equal(await seen[0].text(), 'kopi susu');
			assert.equal(seen[0].redirect, 'manual');
			assert.equal(seen[0].headers.get('cookie'), 'a=1');
			assert.equal(seen[0].headers.get('x-forwarded-host'), 'kopi.nomiapp.wb.id');
			assert.equal(seen[0].headers.get('x-forwarded-proto'), 'https');
		});

		it('never lets a path choose another host', async () => {
			const { seen } = await through('https://kopi.nomiapp.wb.id//evil.example/x', {}, { 'app:kopi': { origin } });
			assert.equal(new URL(seen[0].url).host, 'kopi-abc-et.a.run.app');
		});

		it('serves custom domains, and stops when the app is offline', async () => {
			const routes = { 'domain:shop.example.com': { slug: 'kopi' }, 'app:kopi': { origin } };
			const { seen } = await through('https://shop.example.com/', {}, routes);
			assert.equal(seen[0].headers.get('x-forwarded-host'), 'shop.example.com');
			const { res, seen: none } = await through('https://shop.example.com/', {}, { ...routes, 'app:kopi': { origin, offline: true } });
			assert.equal(res.status, 503);
			assert.equal(none.length, 0);
		});

		it('says the app is unavailable when the origin is not https or does not answer', async () => {
			const { res, seen } = await through('https://kopi.nomiapp.wb.id/', {}, { 'app:kopi': { origin: 'http://10.0.0.1' } });
			assert.equal(res.status, 502);
			assert.equal(seen.length, 0);
			const failed = await through('https://kopi.nomiapp.wb.id/', {}, { 'app:kopi': { origin } }, () => {
				throw new Error('connection refused');
			});
			assert.equal(failed.res.status, 502);
		});
	});
});
