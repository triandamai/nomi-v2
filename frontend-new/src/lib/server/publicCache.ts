import { apiUrl } from './api';

type CacheEntry<T> = {
	value: T;
	expiresAt: number;
	staleUntil: number;
};

type EdgeCache = {
	match(request: Request): Promise<Response | undefined>;
	put(request: Request, response: Response): Promise<void>;
	delete(request: Request): Promise<boolean>;
};

const cache = new Map<string, CacheEntry<unknown>>();
const inflight = new Map<string, Promise<unknown>>();

const isTestEnv = () => typeof process !== 'undefined' && Boolean(process.env?.VITEST);

function edgeCache(): EdgeCache | null {
	const store = (globalThis as { caches?: { default?: EdgeCache } }).caches?.default;
	return store && typeof store.match === 'function' ? store : null;
}

function edgeCacheRequest(cacheKey: string): Request {
	return new Request(`https://public-cache.nomi.internal/${encodeURIComponent(cacheKey)}`);
}

async function readEdgeCache<T>(cacheKey: string): Promise<CacheEntry<T> | null> {
	const store = edgeCache();
	if (!store) return null;
	try {
		const hit = await store.match(edgeCacheRequest(cacheKey));
		if (!hit) return null;
		return (await hit.json()) as CacheEntry<T>;
	} catch {
		return null;
	}
}

function writeEdgeCache<T>(cacheKey: string, entry: CacheEntry<T>, maxAgeSeconds: number, waitUntil?: (p: Promise<unknown>) => void): void {
	const store = edgeCache();
	if (!store || maxAgeSeconds <= 0) return;
	const res = new Response(JSON.stringify(entry), {
		headers: {
			'content-type': 'application/json',
			'cache-control': `public, max-age=${Math.max(1, Math.floor(maxAgeSeconds))}`,
		},
	});
	const put = store.put(edgeCacheRequest(cacheKey), res).catch(() => {});
	if (waitUntil) waitUntil(put);
}

export function isLocalApiUrl(baseUrl: string): boolean {
	try {
		const host = new URL(baseUrl).hostname.toLowerCase();
		return host === 'localhost' || host === '127.0.0.1' || host === '::1' || host === '[::1]' || host === '0.0.0.0';
	} catch {
		return true;
	}
}

export function withTimeout(init: RequestInit | undefined, timeoutMs: number): RequestInit {
	if (init?.signal || timeoutMs <= 0 || typeof AbortSignal?.timeout !== 'function') return init ?? {};
	return { ...init, signal: AbortSignal.timeout(timeoutMs) };
}

export function clearPublicCache(): void {
	cache.clear();
	inflight.clear();
}

export function invalidatePublicCache(key: string): void {
	const cacheKey = `${apiUrl('')}:${key}`;
	cache.delete(cacheKey);
	inflight.delete(cacheKey);
	const store = edgeCache();
	if (store) void store.delete(edgeCacheRequest(cacheKey)).catch(() => {});
}

export type PublicCacheOptions<T> = {
	key: string;
	ttlMs: number;
	staleMs?: number;
	fallbackTtlMs?: number;
	fallback: T;
	forceCache?: boolean;
	waitUntil?: (promise: Promise<unknown>) => void;
};

export async function cachedPublic<T>(options: PublicCacheOptions<T>, loader: () => Promise<{ ok: true; value: T } | { ok: false }>): Promise<T> {
	const base = apiUrl('');
	const useCache = options.forceCache === true || (!isTestEnv() && !isLocalApiUrl(base));
	const cacheKey = `${base}:${options.key}`;
	const now = Date.now();

	if (useCache) {
		const hit = (cache.get(cacheKey) as CacheEntry<T> | undefined) ?? (await readEdgeCache<T>(cacheKey)) ?? undefined;
		if (hit) {
			cache.set(cacheKey, hit);
			if (now < hit.expiresAt) return hit.value;
			if (now < hit.staleUntil) {
				if (!inflight.has(cacheKey)) {
					const bg = refreshEntry(cacheKey, options, loader).catch(() => {});
					if (options.waitUntil) options.waitUntil(bg);
				}
				return hit.value;
			}
		}
		const pending = inflight.get(cacheKey) as Promise<T> | undefined;
		if (pending) return pending;
	}

	return refreshEntry(cacheKey, options, loader, useCache);
}

async function refreshEntry<T>(
	cacheKey: string,
	options: PublicCacheOptions<T>,
	loader: () => Promise<{ ok: true; value: T } | { ok: false }>,
	useCache = true,
): Promise<T> {
	const promise = (async () => {
		try {
			const result = await loader();
			const now = Date.now();
			if (result.ok) {
				if (useCache) {
					const staleMs = options.staleMs ?? options.ttlMs * 10;
					const entry: CacheEntry<T> = { value: result.value, expiresAt: now + options.ttlMs, staleUntil: now + options.ttlMs + staleMs };
					cache.set(cacheKey, entry);
					writeEdgeCache(cacheKey, entry, (options.ttlMs + staleMs) / 1000, options.waitUntil);
				}
				return result.value;
			}
			const fallbackTtl = options.fallbackTtlMs ?? 15_000;
			if (useCache && fallbackTtl > 0) {
				const entry: CacheEntry<T> = { value: options.fallback, expiresAt: now + fallbackTtl, staleUntil: now + fallbackTtl };
				cache.set(cacheKey, entry);
				writeEdgeCache(cacheKey, entry, fallbackTtl / 1000);
			}
			return options.fallback;
		} catch {
			const fallbackTtl = options.fallbackTtlMs ?? 15_000;
			if (useCache && fallbackTtl > 0) {
				const now = Date.now();
				const entry: CacheEntry<T> = { value: options.fallback, expiresAt: now + fallbackTtl, staleUntil: now + fallbackTtl };
				cache.set(cacheKey, entry);
				writeEdgeCache(cacheKey, entry, fallbackTtl / 1000);
			}
			return options.fallback;
		} finally {
			inflight.delete(cacheKey);
		}
	})();

	if (useCache) inflight.set(cacheKey, promise);
	return promise;
}
