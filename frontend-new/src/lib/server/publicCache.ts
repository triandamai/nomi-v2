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

async function writeEdgeCache<T>(cacheKey: string, entry: CacheEntry<T>, maxAgeSeconds: number): Promise<void> {
	const store = edgeCache();
	if (!store || maxAgeSeconds <= 0) return;
	const res = new Response(JSON.stringify(entry), {
		headers: {
			'content-type': 'application/json',
			'cache-control': `public, max-age=${Math.max(1, Math.floor(maxAgeSeconds))}`,
		},
	});
	try {
		await store.put(edgeCacheRequest(cacheKey), res);
	} catch {
		// Edge cache writes are best-effort.
	}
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
}

export function invalidatePublicCache(key: string): void {
	const cacheKey = `${apiUrl('')}:${key}`;
	cache.delete(cacheKey);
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
};

/**
 * Two-tier (in-isolate L1 Map + Cloudflare POP L2 caches.default) TTL + stale-if-error
 * cache for public, non-user-specific API reads. Never shares in-flight Promises across
 * requests so Cloudflare Workers never throws cross-request promise resolution errors.
 */
export async function cachedPublic<T>(options: PublicCacheOptions<T>, loader: () => Promise<{ ok: true; value: T } | { ok: false }>): Promise<T> {
	const base = apiUrl('');
	const useCache = options.forceCache === true || (!isTestEnv() && !isLocalApiUrl(base));
	const cacheKey = `${base}:${options.key}`;
	const now = Date.now();
	let staleHit: CacheEntry<T> | undefined;

	if (useCache) {
		const hit = (cache.get(cacheKey) as CacheEntry<T> | undefined) ?? (await readEdgeCache<T>(cacheKey)) ?? undefined;
		if (hit) {
			cache.set(cacheKey, hit);
			if (now < hit.expiresAt) return hit.value;
			if (now < hit.staleUntil) staleHit = hit;
		}
	}

	return refreshEntry(cacheKey, options, loader, useCache, staleHit);
}

async function refreshEntry<T>(
	cacheKey: string,
	options: PublicCacheOptions<T>,
	loader: () => Promise<{ ok: true; value: T } | { ok: false }>,
	useCache = true,
	staleHit?: CacheEntry<T>,
): Promise<T> {
	try {
		const result = await loader();
		const now = Date.now();
		if (result.ok) {
			if (useCache) {
				const staleMs = options.staleMs ?? options.ttlMs * 10;
				const entry: CacheEntry<T> = { value: result.value, expiresAt: now + options.ttlMs, staleUntil: now + options.ttlMs + staleMs };
				cache.set(cacheKey, entry);
				await writeEdgeCache(cacheKey, entry, (options.ttlMs + staleMs) / 1000);
			}
			return result.value;
		}
	} catch {
		// Fall through to stale-if-error or fallback below.
	}

	const now = Date.now();
	const fallbackTtl = options.fallbackTtlMs ?? 15_000;
	const value = staleHit ? staleHit.value : options.fallback;
	if (useCache && fallbackTtl > 0) {
		const staleUntil = staleHit ? Math.max(staleHit.staleUntil, now + fallbackTtl) : now + fallbackTtl;
		const entry: CacheEntry<T> = { value, expiresAt: now + fallbackTtl, staleUntil };
		cache.set(cacheKey, entry);
		await writeEdgeCache(cacheKey, entry, (staleUntil - now) / 1000);
	}
	return value;
}
