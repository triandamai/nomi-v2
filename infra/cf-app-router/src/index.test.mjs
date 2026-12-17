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
});
