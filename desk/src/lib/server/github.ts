import type { BranchInfo, CommitSummary, Pipeline, PipelineJob, ReleaseAsset, ReleaseCategory } from '$lib/domain/types';

const DEFAULT_API = 'https://api.github.com';
const DEFAULT_REPO = 'triandamai/nomi-v2';
const PAGE_SIZE = 100;
const RECENT_RUNS = 20;
const UNREACHABLE = 'Couldn’t reach GitHub. Check the network and try again.';
const FAILED_CONCLUSIONS = new Set(['failure', 'cancelled', 'timed_out', 'action_required']);
const MAX_CACHE_ENTRIES = 500;
const REFS_TTL_MS = 30_000;
const COMMIT_TTL_MS = 3_600_000;
const CI_TTL_MS = 30_000;
const ASSETS_TTL_MS = 60_000;
const ACTIVE_RUN_TTL_MS = 10_000;
const COMPLETED_RUN_TTL_MS = 300_000;

export class GitHubError extends Error {
	readonly rateLimited: boolean;
	readonly resetAt: number | null;
	constructor(public status: number, message: string, opts?: { rateLimited?: boolean; resetAt?: number | null }) {
		super(message);
		this.rateLimited = opts?.rateLimited ?? false;
		this.resetAt = opts?.resetAt ?? null;
	}
}

export function isRateLimitResponse(res: Response, message?: string): boolean {
	if (res.status !== 403 && res.status !== 429) return false;
	return res.headers.get('x-ratelimit-remaining') === '0' || /rate limit exceeded/i.test(message ?? '');
}

export function parseRateLimitReset(res: Response, nowMs = Date.now()): number | null {
	const resetHeader = res.headers.get('x-ratelimit-reset');
	if (resetHeader) {
		const secs = Number(resetHeader);
		if (Number.isFinite(secs) && secs > 0) return Math.floor(secs * 1000);
	}
	const retryAfter = res.headers.get('retry-after');
	if (retryAfter) {
		const secs = Number(retryAfter);
		if (Number.isFinite(secs) && secs > 0) return nowMs + Math.ceil(secs * 1000);
	}
	return null;
}

export function formatRateLimitMessage(resetAt: number | null, nowMs = Date.now()): string {
	if (resetAt !== null && resetAt > nowMs) {
		const mins = Math.max(1, Math.ceil((resetAt - nowMs) / 60_000));
		const hhmm = new Date(resetAt).toISOString().slice(11, 16);
		return `GitHub API rate limit reached. Try again in ${mins} min (at ${hhmm} UTC).`;
	}
	return 'GitHub API rate limit reached. Wait a few minutes and try again.';
}

export function formatGitHubError(error: GitHubError): string {
	return error.rateLimited ? error.message : `GitHub said: ${error.message}`;
}

type CacheEntry = {
	etag: string | null;
	data: unknown;
	nextUrl: string | null;
	missing: boolean;
	expiresAt: number;
};

export type GitHubCache = {
	entries: Map<string, CacheEntry>;
	inFlight: Map<string, Promise<CacheEntry>>;
	rateLimitResetAt: number | null;
	set(url: string, entry: CacheEntry): void;
	invalidatePrefix(prefix: string): void;
};

export function createGitHubCache(): GitHubCache {
	const entries = new Map<string, CacheEntry>();
	const inFlight = new Map<string, Promise<CacheEntry>>();
	return {
		entries,
		inFlight,
		rateLimitResetAt: null,
		set(url, entry) {
			if (entries.has(url)) entries.delete(url);
			else if (entries.size >= MAX_CACHE_ENTRIES) {
				const oldest = entries.keys().next().value;
				if (oldest !== undefined) entries.delete(oldest);
			}
			entries.set(url, entry);
		},
		invalidatePrefix(prefix) {
			for (const key of entries.keys()) {
				if (key.startsWith(prefix)) entries.delete(key);
			}
		},
	};
}

type Ref = { ref: string; object: { sha: string } };
type CheckRun = { status: string; conclusion: string | null };
type RawJob = { name: string; status: string; conclusion: string | null; started_at: string | null; completed_at: string | null; html_url: string };
type RawRun = { id: number; head_branch: string | null; status: string; conclusion: string | null; html_url: string };

const nextLink = (header: string | null) => header?.match(/<([^>]+)>;\s*rel="next"/)?.[1] ?? null;

export function createGitHub(opts: { token: string; repo: string; fetch?: typeof fetch; api?: string; cache?: GitHubCache; now?: () => number }) {
	const doFetch = opts.fetch ?? fetch;
	const cache = opts.cache;
	const now = opts.now ?? Date.now;
	const base = `${opts.api ?? DEFAULT_API}/repos/${opts.repo}`;
	const headers = {
		authorization: `Bearer ${opts.token}`,
		accept: 'application/vnd.github+json',
		'x-github-api-version': '2022-11-28',
		'user-agent': 'nomi-desk',
	};

	function ensureNotRateLimited(): void {
		if (!cache || cache.rateLimitResetAt === null) return;
		if (now() < cache.rateLimitResetAt) {
			throw new GitHubError(429, formatRateLimitMessage(cache.rateLimitResetAt, now()), { rateLimited: true, resetAt: cache.rateLimitResetAt });
		}
		cache.rateLimitResetAt = null;
	}

	async function send(url: string, method = 'GET', body?: unknown, extraHeaders?: Record<string, string>): Promise<Response> {
		ensureNotRateLimited();
		const merged = extraHeaders ? { ...headers, ...extraHeaders } : headers;
		try {
			return await doFetch(url, {
				method,
				headers: body === undefined ? merged : { ...merged, 'content-type': 'application/json' },
				body: body === undefined ? undefined : JSON.stringify(body),
			});
		} catch {
			throw new GitHubError(0, UNREACHABLE);
		}
	}

	async function failure(res: Response): Promise<GitHubError> {
		const payload = (await res.json().catch(() => null)) as { message?: string; errors?: { message?: string }[] } | null;
		const detail = payload?.errors?.find((e) => e.message)?.message;
		const message = payload?.message ?? `GitHub refused the request (${res.status}).`;
		if (isRateLimitResponse(res, message)) {
			const currentNow = now();
			const resetAt = parseRateLimitReset(res, currentNow);
			if (cache && resetAt !== null && resetAt > currentNow) cache.rateLimitResetAt = resetAt;
			return new GitHubError(res.status, formatRateLimitMessage(resetAt, currentNow), { rateLimited: true, resetAt });
		}
		return new GitHubError(res.status, detail ? `${message}: ${detail}` : message);
	}

	async function cachedGet<T>(
		url: string,
		getOpts: { ttlMs: number; missing?: number[]; trackNextLink?: boolean },
	): Promise<{ data: T | null; nextUrl: string | null; missing: boolean }> {
		const missingStatuses = getOpts.missing ?? [];
		if (!cache) {
			const res = await send(url);
			if (missingStatuses.includes(res.status)) return { data: null, nextUrl: null, missing: true };
			if (!res.ok) throw await failure(res);
			return {
				data: (await res.json()) as T,
				nextUrl: getOpts.trackNextLink ? nextLink(res.headers.get('link')) : null,
				missing: false,
			};
		}

		const cached = cache.entries.get(url);
		if (cached && now() < cached.expiresAt) {
			return { data: cached.data as T | null, nextUrl: cached.nextUrl, missing: cached.missing };
		}
		ensureNotRateLimited();

		const pending = cache.inFlight.get(url);
		if (pending) {
			const entry = await pending;
			return { data: entry.data as T | null, nextUrl: entry.nextUrl, missing: entry.missing };
		}

		const task = (async (): Promise<CacheEntry> => {
			const extra = cached?.etag ? { 'if-none-match': cached.etag } : undefined;
			const res = await send(url, 'GET', undefined, extra);
			if (res.status === 304 && cached) {
				const refreshed: CacheEntry = {
					...cached,
					nextUrl: getOpts.trackNextLink && res.headers.get('link') ? nextLink(res.headers.get('link')) : cached.nextUrl,
					expiresAt: now() + getOpts.ttlMs,
				};
				cache.set(url, refreshed);
				return refreshed;
			}
			if (missingStatuses.includes(res.status)) {
				const entry: CacheEntry = { etag: res.headers.get('etag'), data: null, nextUrl: null, missing: true, expiresAt: now() + getOpts.ttlMs };
				cache.set(url, entry);
				return entry;
			}
			if (!res.ok) throw await failure(res);
			const entry: CacheEntry = {
				etag: res.headers.get('etag'),
				data: await res.json(),
				nextUrl: getOpts.trackNextLink ? nextLink(res.headers.get('link')) : null,
				missing: false,
				expiresAt: now() + getOpts.ttlMs,
			};
			cache.set(url, entry);
			return entry;
		})().finally(() => {
			cache.inFlight.delete(url);
		});

		cache.inFlight.set(url, task);
		const entry = await task;
		return { data: entry.data as T | null, nextUrl: entry.nextUrl, missing: entry.missing };
	}

	async function call<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
		const res = await send(`${base}/${path}`, method, body);
		if (!res.ok) throw await failure(res);
		return (await res.json()) as T;
	}

	async function matchingRefs(prefix: string): Promise<Ref[]> {
		const all: Ref[] = [];
		let url: string | null = `${base}/git/matching-refs/${prefix}?per_page=${PAGE_SIZE}`;
		while (url) {
			const page: { data: Ref[] | null; nextUrl: string | null; missing: boolean } = await cachedGet<Ref[]>(url, {
				ttlMs: REFS_TTL_MS,
				missing: [404],
				trackNextLink: true,
			});
			if (page.missing || !page.data) return all;
			all.push(...page.data);
			url = page.nextUrl;
		}
		return all;
	}

	async function commitSummary(sha: string): Promise<CommitSummary | null> {
		const page = await cachedGet<{ sha: string; commit: { message: string } }>(`${base}/commits/${sha}`, { ttlMs: COMMIT_TTL_MS, missing: [404, 422] });
		return page.data ? { sha: page.data.sha, message: page.data.commit.message.split('\n')[0] } : null;
	}

	return {
		commitSummary,

		async listTags(): Promise<string[]> {
			return (await matchingRefs('tags/')).map((r) => r.ref.replace(/^refs\/tags\//, ''));
		},

		async listBranches(): Promise<{ name: string; sha: string }[]> {
			const groups = await Promise.all([matchingRefs('heads/staging/'), matchingRefs('heads/release/')]);
			return groups.flat().map((r) => ({ name: r.ref.replace(/^refs\/heads\//, ''), sha: r.object.sha }));
		},

		async branchHead(name: string): Promise<CommitSummary | null> {
			const ref = await cachedGet<{ object: { sha: string } }>(`${base}/git/ref/heads/${name}`, { ttlMs: 0, missing: [404, 422] });
			return ref.data ? commitSummary(ref.data.object.sha) : null;
		},

		async ciState(sha: string): Promise<BranchInfo['ci']> {
			const page = await cachedGet<{ check_runs: CheckRun[] }>(`${base}/commits/${sha}/check-runs?per_page=${PAGE_SIZE}`, { ttlMs: CI_TTL_MS });
			const check_runs = page.data?.check_runs ?? [];
			if (check_runs.length === 0) return 'none';
			if (check_runs.some((c) => c.status !== 'completed')) return 'pending';
			if (check_runs.some((c) => c.conclusion && FAILED_CONCLUSIONS.has(c.conclusion))) return 'failure';
			return 'success';
		},

		async createRef(ref: string, sha: string): Promise<void> {
			await call('git/refs', 'POST', { ref, sha });
			cache?.invalidatePrefix(`${base}/git/matching-refs/`);
			cache?.invalidatePrefix(`${base}/git/ref/`);
		},

		async refSha(ref: string): Promise<string | null> {
			const found = await cachedGet<{ object: { sha: string } }>(`${base}/git/ref/${ref.replace(/^refs\//, '')}`, { ttlMs: 0, missing: [404] });
			return found.data?.object.sha ?? null;
		},

		async generateNotes(tag: string, sha: string, previous: string | null): Promise<string> {
			const body: Record<string, string> = { tag_name: tag, target_commitish: sha };
			if (previous) body.previous_tag_name = previous;
			return (await call<{ body: string }>('releases/generate-notes', 'POST', body)).body;
		},

		async upsertRelease(tag: string, notes: string, environment: 'staging' | 'production', category: ReleaseCategory): Promise<{ url: string }> {
			const staging = environment === 'staging';
			const res = await send(`${base}/releases`, 'POST', {
				tag_name: tag,
				name: tag,
				body: notes,
				prerelease: staging,
				make_latest: staging || category !== 'platform' ? 'false' : 'true',
			});
			if (res.ok) {
				cache?.invalidatePrefix(`${base}/releases/tags/${tag}`);
				return { url: ((await res.json()) as { html_url: string }).html_url };
			}
			const payload = (await res.clone().json().catch(() => null)) as { errors?: { code?: string }[] } | null;
			const error = await failure(res);
			const exists = res.status === 422 && payload?.errors?.some((e) => e.code === 'already_exists');
			if (!exists) throw error;
			const existing = await call<{ id: number }>(`releases/tags/${tag}`);
			const updated = await call<{ html_url: string }>(`releases/${existing.id}`, 'PATCH', { body: notes });
			cache?.invalidatePrefix(`${base}/releases/tags/${tag}`);
			return { url: updated.html_url };
		},

		async releaseAssets(tag: string): Promise<ReleaseAsset[]> {
			const release = await cachedGet<{ assets: { name: string; size: number; browser_download_url: string }[] }>(`${base}/releases/tags/${tag}`, {
				ttlMs: ASSETS_TTL_MS,
				missing: [404],
			});
			return (release.data?.assets ?? []).map((a) => ({ name: a.name, size: a.size, url: a.browser_download_url }));
		},

		async findRun(tag: string, sha: string): Promise<Pipeline> {
			const runsUrl = `${base}/actions/runs?head_sha=${sha}&event=push&per_page=${RECENT_RUNS}`;
			const page = await cachedGet<{ workflow_runs: RawRun[] }>(runsUrl, { ttlMs: ACTIVE_RUN_TTL_MS });
			const run = (page.data?.workflow_runs ?? []).find((r) => r.head_branch === tag);
			if (!run) return { found: false };
			const completed = run.status === 'completed';
			if (completed && cache) {
				const entry = cache.entries.get(runsUrl);
				if (entry) cache.set(runsUrl, { ...entry, expiresAt: now() + COMPLETED_RUN_TTL_MS });
			}
			const jobsPage = await cachedGet<{ jobs: RawJob[] }>(`${base}/actions/runs/${run.id}/jobs?per_page=${PAGE_SIZE}`, {
				ttlMs: completed ? COMPLETED_RUN_TTL_MS : ACTIVE_RUN_TTL_MS,
			});
			const mapped: PipelineJob[] = (jobsPage.data?.jobs ?? []).map((j) => ({
				name: j.name,
				status: j.status,
				conclusion: j.conclusion,
				startedAt: j.started_at,
				completedAt: j.completed_at,
				url: j.html_url,
			}));
			return { found: true, runId: run.id, status: run.status, conclusion: run.conclusion, url: run.html_url, jobs: mapped };
		},
	};
}

export type GitHub = ReturnType<typeof createGitHub>;

const sharedCaches = new Map<string, GitHubCache>();

const repoName = () => process.env.DESK_GITHUB_REPO || DEFAULT_REPO;

export function github(): GitHub | null {
	const token = process.env.DESK_GITHUB_TOKEN ?? '';
	if (!token) return null;
	const repo = repoName();
	const key = `${token}\0${repo}`;
	let cache = sharedCaches.get(key);
	if (!cache) {
		cache = createGitHubCache();
		sharedCaches.set(key, cache);
	}
	return createGitHub({ token, repo, cache });
}

export const repoUrl = (path = '') => `https://github.com/${repoName()}${path ? '/' + path : ''}`;
