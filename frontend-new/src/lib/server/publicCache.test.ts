import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { cachedPublic, clearPublicCache, invalidatePublicCache, isLocalApiUrl, withTimeout } = await import('./publicCache');

afterEach(() => {
	clearPublicCache();
	vi.useRealTimers();
});

describe('publicCache', () => {
	it('returns fresh cached values without calling the loader again', async () => {
		const loader = vi.fn(async () => ({ ok: true as const, value: { beta: 'open' } }));
		const first = await cachedPublic({ key: 'status', ttlMs: 30_000, fallback: { beta: 'closed' }, forceCache: true }, loader);
		const second = await cachedPublic({ key: 'status', ttlMs: 30_000, fallback: { beta: 'closed' }, forceCache: true }, loader);
		expect(first).toEqual({ beta: 'open' });
		expect(second).toEqual({ beta: 'open' });
		expect(loader).toHaveBeenCalledTimes(1);
	});

	it('invalidates a cached key immediately when requested', async () => {
		let calls = 0;
		const loader = vi.fn(async () => ({ ok: true as const, value: ++calls }));
		const opts = { key: 'maintenance', ttlMs: 30_000, fallback: 0, forceCache: true };

		expect(await cachedPublic(opts, loader)).toBe(1);
		await invalidatePublicCache('maintenance');
		expect(await cachedPublic(opts, loader)).toBe(2);
		expect(loader).toHaveBeenCalledTimes(2);
	});

	it('detects loopback API URLs so local dev and E2E skip edge caching', () => {
		expect(isLocalApiUrl('http://localhost:8080')).toBe(true);
		expect(isLocalApiUrl('http://127.0.0.1:4175')).toBe(true);
		expect(isLocalApiUrl('http://[::1]:8080')).toBe(true);
		expect(isLocalApiUrl('https://api-staging.nomi.build')).toBe(false);
		expect(isLocalApiUrl('https://api.nomi.build')).toBe(false);
	});

	it('refreshes stale values on the current request and falls back to stale on error', async () => {
		vi.useFakeTimers();
		let calls = 0;
		const loader = vi.fn(async () => {
			calls += 1;
			if (calls === 2) return { ok: false as const };
			return { ok: true as const, value: calls };
		});
		const opts = { key: 'counter', ttlMs: 1_000, staleMs: 10_000, fallbackTtlMs: 1_000, fallback: 0, forceCache: true };

		expect(await cachedPublic(opts, loader)).toBe(1);
		vi.advanceTimersByTime(1_500);
		expect(await cachedPublic(opts, loader)).toBe(1);
		vi.advanceTimersByTime(1_500);
		expect(await cachedPublic(opts, loader)).toBe(3);
		expect(loader).toHaveBeenCalledTimes(3);
	});

	it('does not share in-flight promises across concurrent requests', async () => {
		const resolvers: Array<() => void> = [];
		const loader = vi.fn(
			() =>
				new Promise<{ ok: true; value: number }>((resolve) => {
					const idx = resolvers.length + 1;
					resolvers.push(() => resolve({ ok: true, value: idx }));
				}),
		);
		const opts = { key: 'concurrent', ttlMs: 30_000, fallback: 0, forceCache: true };

		const reqA = cachedPublic(opts, loader);
		const reqB = cachedPublic(opts, loader);
		await Promise.resolve();
		expect(loader).toHaveBeenCalledTimes(2);
		resolvers[0]();
		resolvers[1]();
		expect(await reqA).toBe(1);
		expect(await reqB).toBe(2);
	});

	it('returns fallback and briefly caches it when the loader fails', async () => {
		const loader = vi.fn(async () => ({ ok: false as const }));
		const opts = { key: 'failing', ttlMs: 30_000, fallbackTtlMs: 5_000, fallback: 'safe', forceCache: true };

		expect(await cachedPublic(opts, loader)).toBe('safe');
		expect(await cachedPublic(opts, loader)).toBe('safe');
		expect(loader).toHaveBeenCalledTimes(1);
	});

	it('reads shared entries from Cloudflare POP caches.default on a cold isolate', async () => {
		const store = new Map<string, Response>();
		const fakeCaches = {
			default: {
				match: async (req: Request) => store.get(req.url)?.clone(),
				put: async (req: Request, res: Response) => {
					store.set(req.url, res.clone());
				},
				delete: async (req: Request) => store.delete(req.url),
			},
		};
		vi.stubGlobal('caches', fakeCaches);
		try {
			const loader = vi.fn(async () => ({ ok: true as const, value: true }));
			const opts = { key: 'google-available', ttlMs: 60_000, fallback: true, forceCache: true };
			expect(await cachedPublic(opts, loader)).toBe(true);
			clearPublicCache();
			expect(await cachedPublic(opts, loader)).toBe(true);
			expect(loader).toHaveBeenCalledTimes(1);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('sees cross-isolate invalidation of Cloudflare POP caches.default without waiting for TTL', async () => {
		const store = new Map<string, Response>();
		const fakeCaches = {
			default: {
				match: async (req: Request) => store.get(req.url)?.clone(),
				put: async (req: Request, res: Response) => {
					store.set(req.url, res.clone());
				},
				delete: async (req: Request) => store.delete(req.url),
			},
		};
		vi.stubGlobal('caches', fakeCaches);
		try {
			let mode: 'open' | 'closed' = 'open';
			const loader = vi.fn(async () => ({ ok: true as const, value: { beta: mode } }));
			const opts = { key: 'platform-status', ttlMs: 30_000, fallback: { beta: 'open' as const }, forceCache: true };

			expect(await cachedPublic(opts, loader)).toEqual({ beta: 'open' });
			mode = 'closed';
			// Simulate another isolate deleting the shared POP cache entry while this isolate's memory stays warm.
			store.clear();
			expect(await cachedPublic(opts, loader)).toEqual({ beta: 'closed' });
			expect(loader).toHaveBeenCalledTimes(2);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('bypasses fresh TTL when fresh is true while keeping stale-if-error fallback', async () => {
		let mode: 'open' | 'closed' = 'open';
		let fail = false;
		const loader = vi.fn(async () => (fail ? { ok: false as const } : { ok: true as const, value: { beta: mode } }));
		const opts = { key: 'platform-status', ttlMs: 30_000, fallback: { beta: 'open' as const }, forceCache: true };

		expect(await cachedPublic(opts, loader)).toEqual({ beta: 'open' });
		mode = 'closed';
		expect(await cachedPublic({ ...opts, fresh: true }, loader)).toEqual({ beta: 'closed' });
		expect(await cachedPublic(opts, loader)).toEqual({ beta: 'closed' });

		fail = true;
		expect(await cachedPublic({ ...opts, fresh: true }, loader)).toEqual({ beta: 'closed' });
		expect(loader).toHaveBeenCalledTimes(3);
	});

	it('attaches a timeout signal without overwriting an existing signal', () => {
		const controller = new AbortController();
		expect(withTimeout(undefined, 1_500).signal).toBeDefined();
		expect(withTimeout({ signal: controller.signal }, 1_500).signal).toBe(controller.signal);
	});
});
