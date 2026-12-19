import { describe, expect, it } from 'vitest';
import { createGitHub, createGitHubCache, formatGitHubError, GitHubError } from './github';

type Call = { url: string; method: string; headers: Record<string, string>; body: unknown };

const json = (status: number, body: unknown, headers: Record<string, string> = {}) =>
	new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json', ...headers } });

function fake(...responses: Response[]) {
	const calls: Call[] = [];
	const queue = [...responses];
	const impl = (async (url: string, init: RequestInit = {}) => {
		calls.push({ url, method: init.method ?? 'GET', headers: init.headers as Record<string, string>, body: init.body ? JSON.parse(init.body as string) : undefined });
		return queue.shift()!;
	}) as unknown as typeof fetch;
	return { calls, gh: createGitHub({ token: 't', repo: 'o/r', fetch: impl }) };
}

describe('github client', () => {
	it('createRef posts the ref with a bearer token', async () => {
		const { gh, calls } = fake(json(201, {}));
		await gh.createRef('refs/tags/v0.2.0-staging1', 'abc');
		expect(calls[0].url).toBe('https://api.github.com/repos/o/r/git/refs');
		expect(calls[0].method).toBe('POST');
		expect(calls[0].body).toEqual({ ref: 'refs/tags/v0.2.0-staging1', sha: 'abc' });
		expect(calls[0].headers.authorization).toBe('Bearer t');
	});

	it('surfaces GitHub message', async () => {
		const { gh } = fake(json(422, { message: 'Reference already exists' }));
		const error = await gh.createRef('refs/tags/v1', 'abc').catch((e) => e);
		expect(error).toBeInstanceOf(GitHubError);
		expect(error.message).toBe('Reference already exists');
		expect(error.status).toBe(422);
	});

	it('upsertRelease falls back to PATCH on already_exists', async () => {
		const { gh, calls } = fake(
			json(422, { message: 'Validation Failed', errors: [{ code: 'already_exists' }] }),
			json(200, { id: 9 }),
			json(200, { html_url: 'https://github.com/o/r/releases/tag/v1' }),
		);
		const out = await gh.upsertRelease('v1', 'notes', 'staging', 'platform');
		expect(out.url).toBe('https://github.com/o/r/releases/tag/v1');
		expect(calls[0].body).toMatchObject({ prerelease: true, make_latest: 'false' });
		expect(calls[2].method).toBe('PATCH');
		expect(calls[2].url).toBe('https://api.github.com/repos/o/r/releases/9');
		expect(calls[2].body).toEqual({ body: 'notes' });
	});

	it('upsertRelease never marks a native production release as latest', async () => {
		const { gh, calls } = fake(json(201, { html_url: 'https://github.com/o/r/releases/tag/native-v1.0.1' }));
		await gh.upsertRelease('native-v1.0.1', 'notes', 'production', 'native');
		expect(calls[0].body).toMatchObject({ prerelease: false, make_latest: 'false' });
	});

	it('upsertRelease never marks a desk production release as latest', async () => {
		const { gh, calls } = fake(json(201, { html_url: 'https://github.com/o/r/releases/tag/desk-v0.1.37' }));
		await gh.upsertRelease('desk-v0.1.37', 'notes', 'production', 'desk');
		expect(calls[0].body).toMatchObject({ prerelease: false, make_latest: 'false' });
	});

	it('releaseAssets maps downloads and returns nothing on 404', async () => {
		const { gh } = fake(json(200, { assets: [{ name: 'a.apk', size: 10, browser_download_url: 'https://x.test/a.apk' }] }), json(404, { message: 'Not Found' }));
		expect(await gh.releaseAssets('native-v1.0.1')).toEqual([{ name: 'a.apk', size: 10, url: 'https://x.test/a.apk' }]);
		expect(await gh.releaseAssets('native-v9.9.9')).toEqual([]);
	});

	it('findRun returns not found when no run matches the tag', async () => {
		const { gh } = fake(json(200, { workflow_runs: [{ id: 1, head_branch: 'main', status: 'completed', conclusion: 'success', html_url: 'u' }] }));
		expect(await gh.findRun('v1', 'abc')).toEqual({ found: false });
	});

	it('findRun maps the matching run and its jobs', async () => {
		const { gh } = fake(
			json(200, { workflow_runs: [{ id: 5, head_branch: 'v1', status: 'completed', conclusion: 'success', html_url: 'ru' }] }),
			json(200, { jobs: [{ name: 'build', status: 'completed', conclusion: 'success', started_at: 's', completed_at: 'c', html_url: 'ju' }] }),
		);
		expect(await gh.findRun('v1', 'abc')).toEqual({
			found: true, runId: 5, status: 'completed', conclusion: 'success', url: 'ru',
			jobs: [{ name: 'build', status: 'completed', conclusion: 'success', startedAt: 's', completedAt: 'c', url: 'ju' }],
		});
	});

	it('listTags follows pagination and strips refs/tags/', async () => {
		const first = new Response(JSON.stringify([{ ref: 'refs/tags/v0.1.0', object: { sha: 'a' } }]), { headers: { link: '<https://api.github.com/next>; rel="next"' } });
		const { gh, calls } = fake(first, json(200, [{ ref: 'refs/tags/v0.2.0', object: { sha: 'b' } }]));
		expect(await gh.listTags()).toEqual(['v0.1.0', 'v0.2.0']);
		expect(calls[1].url).toBe('https://api.github.com/next');
	});

	it('ciState maps check runs', async () => {
		const run = (status: string, conclusion: string | null) => json(200, { check_runs: [{ status, conclusion }] });
		const { gh } = fake(json(200, { check_runs: [] }), run('in_progress', null), run('completed', 'failure'), run('completed', 'success'));
		expect(await gh.ciState('a')).toBe('none');
		expect(await gh.ciState('a')).toBe('pending');
		expect(await gh.ciState('a')).toBe('failure');
		expect(await gh.ciState('a')).toBe('success');
	});

	it('refSha returns null on 404 and branchHead takes the first message line', async () => {
		const { gh, calls } = fake(json(404, { message: 'Not Found' }), json(200, { ref: 'refs/heads/staging/0.2.0', object: { sha: 'z' } }), json(200, { sha: 'z', commit: { message: 'fix: a\n\nbody' } }));
		expect(await gh.refSha('refs/tags/v9')).toBeNull();
		expect(await gh.branchHead('staging/0.2.0')).toEqual({ sha: 'z', message: 'fix: a' });
		expect(calls[1].url).toBe('https://api.github.com/repos/o/r/git/ref/heads/staging/0.2.0');
		expect(calls[2].url).toBe('https://api.github.com/repos/o/r/commits/z');
	});

	it('branchHead returns null when the branch ref is missing', async () => {
		const { gh, calls } = fake(json(404, { message: 'Not Found' }));
		expect(await gh.branchHead('release/9.9.9')).toBeNull();
		expect(calls).toHaveLength(1);
	});

	it('reports a network failure as status 0', async () => {
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: (async () => { throw new Error('down'); }) as unknown as typeof fetch });
		const error = await gh.listTags().catch((e) => e);
		expect(error.status).toBe(0);
		expect(error.message).toBe('Couldn’t reach GitHub. Check the network and try again.');
	});

	it('reuses cached listTags within TTL and revalidates paginated refs via ETag', async () => {
		let clock = 1_000_000;
		const cache = createGitHubCache();
		const calls: Call[] = [];
		const responses = [
			json(200, [{ ref: 'refs/tags/v0.1.0', object: { sha: 'a' } }], { etag: '"p1"', link: '<https://api.github.com/repos/o/r/git/matching-refs/tags/?page=2>; rel="next"' }),
			json(200, [{ ref: 'refs/tags/v0.2.0', object: { sha: 'b' } }], { etag: '"p2"' }),
			new Response(null, { status: 304 }),
			new Response(null, { status: 304 }),
		];
		const impl = (async (url: string, init: RequestInit = {}) => {
			calls.push({ url, method: init.method ?? 'GET', headers: init.headers as Record<string, string>, body: undefined });
			return responses.shift()!;
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache, now: () => clock });

		expect(await gh.listTags()).toEqual(['v0.1.0', 'v0.2.0']);
		expect(calls).toHaveLength(2);

		clock += 10_000;
		expect(await gh.listTags()).toEqual(['v0.1.0', 'v0.2.0']);
		expect(calls).toHaveLength(2);

		clock += 25_000;
		expect(await gh.listTags()).toEqual(['v0.1.0', 'v0.2.0']);
		expect(calls).toHaveLength(4);
		expect(calls[2].headers['if-none-match']).toBe('"p1"');
		expect(calls[3].headers['if-none-match']).toBe('"p2"');
	});

	it('caches immutable commit summaries for one hour', async () => {
		let clock = 1_000_000;
		const cache = createGitHubCache();
		let hits = 0;
		const impl = (async () => {
			hits++;
			return json(200, { sha: 'abc', commit: { message: 'feat: cache\n\ndetails' } }, { etag: '"c1"' });
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache, now: () => clock });

		expect(await gh.commitSummary('abc')).toEqual({ sha: 'abc', message: 'feat: cache' });
		clock += 3_500_000;
		expect(await gh.commitSummary('abc')).toEqual({ sha: 'abc', message: 'feat: cache' });
		expect(hits).toBe(1);
	});

	it('always revalidates git/ref lookups with ETag so publish never sees a stale SHA', async () => {
		const cache = createGitHubCache();
		const calls: Call[] = [];
		const responses = [
			json(200, { ref: 'refs/heads/staging/0.2.0', object: { sha: 'sha1' } }, { etag: '"r1"' }),
			new Response(null, { status: 304 }),
			json(200, { ref: 'refs/heads/staging/0.2.0', object: { sha: 'sha2' } }, { etag: '"r2"' }),
		];
		const impl = (async (url: string, init: RequestInit = {}) => {
			calls.push({ url, method: init.method ?? 'GET', headers: init.headers as Record<string, string>, body: undefined });
			return responses.shift()!;
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache });

		expect(await gh.refSha('refs/heads/staging/0.2.0')).toBe('sha1');
		expect(await gh.refSha('refs/heads/staging/0.2.0')).toBe('sha1');
		expect(calls[1].headers['if-none-match']).toBe('"r1"');
		expect(await gh.refSha('refs/heads/staging/0.2.0')).toBe('sha2');
		expect(calls[2].headers['if-none-match']).toBe('"r1"');
	});

	it('deduplicates concurrent in-flight listTags calls', async () => {
		const cache = createGitHubCache();
		let hits = 0;
		const impl = (async () => {
			hits++;
			await new Promise((resolve) => setTimeout(resolve, 15));
			return json(200, [{ ref: 'refs/tags/v0.1.0', object: { sha: 'a' } }]);
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache });

		const [a, b] = await Promise.all([gh.listTags(), gh.listTags()]);
		expect(a).toEqual(['v0.1.0']);
		expect(b).toEqual(['v0.1.0']);
		expect(hits).toBe(1);
	});

	it('invalidates cached refs on createRef and cached release assets on upsertRelease', async () => {
		const cache = createGitHubCache();
		let calls = 0;
		const impl = (async (url: string, init: RequestInit = {}) => {
			calls++;
			if (init.method === 'POST' && url.endsWith('/git/refs')) return json(201, {});
			if (init.method === 'POST' && url.endsWith('/releases')) return json(201, { html_url: 'https://github.com/o/r/releases/tag/v1' });
			if (url.includes('/git/matching-refs/tags/')) return json(200, [{ ref: 'refs/tags/v1', object: { sha: 'a' } }]);
			if (url.endsWith('/releases/tags/v1')) return json(200, { assets: [] });
			return json(200, { ref: 'refs/tags/v1', object: { sha: 'a' } });
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache });

		await gh.listTags();
		await gh.releaseAssets('v1');
		expect(calls).toBe(2);

		await gh.createRef('refs/tags/v2', 'b');
		await gh.listTags();
		expect(calls).toBe(4);

		await gh.upsertRelease('v1', 'notes', 'staging', 'platform');
		await gh.releaseAssets('v1');
		expect(calls).toBe(6);
	});

	it('converts rate-limit responses into a friendly error and fails fast until reset', async () => {
		const now = Date.UTC(2026, 11, 19, 16, 5, 0);
		const resetSec = Math.floor(Date.UTC(2026, 11, 19, 16, 19, 0) / 1000);
		const cache = createGitHubCache();
		let hits = 0;
		const impl = (async () => {
			hits++;
			return json(
				403,
				{
					message:
						'API rate limit exceeded for user ID 41132846. If you reach out to GitHub Support for help, please include the request ID CE1A:16A4B0 and timestamp 2026-12-19 16:05:39 UTC. https://docs.github.com/en/site-policy/github-terms/github-terms-of-service',
				},
				{ 'x-ratelimit-remaining': '0', 'x-ratelimit-reset': String(resetSec) },
			);
		}) as unknown as typeof fetch;
		const gh = createGitHub({ token: 't', repo: 'o/r', fetch: impl, cache, now: () => now });

		const first = await gh.listTags().catch((e) => e);
		expect(first).toBeInstanceOf(GitHubError);
		expect(first.rateLimited).toBe(true);
		expect(first.resetAt).toBe(resetSec * 1000);
		expect(first.message).toBe('GitHub API rate limit reached. Try again in 14 min (at 16:19 UTC).');
		expect(first.message).not.toMatch(/user ID|request ID|site-policy/i);
		expect(formatGitHubError(first)).toBe(first.message);
		expect(formatGitHubError(new GitHubError(422, 'Reference already exists'))).toBe('GitHub said: Reference already exists');

		const second = await gh.listBranches().catch((e) => e);
		expect(second).toBeInstanceOf(GitHubError);
		expect(second.rateLimited).toBe(true);
		expect(hits).toBe(1);
	});
});
