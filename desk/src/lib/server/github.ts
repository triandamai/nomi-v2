import type { BranchInfo, CommitSummary, Pipeline, PipelineJob, ReleaseAsset, ReleaseCategory } from '$lib/domain/types';

const DEFAULT_API = 'https://api.github.com';
const DEFAULT_REPO = 'triandamai/nomi-v2';
const PAGE_SIZE = 100;
const RECENT_RUNS = 20;
const UNREACHABLE = 'Couldn’t reach GitHub. Check the network and try again.';
const FAILED_CONCLUSIONS = new Set(['failure', 'cancelled', 'timed_out', 'action_required']);

export class GitHubError extends Error {
	constructor(public status: number, message: string) {
		super(message);
	}
}

type Ref = { ref: string; object: { sha: string } };
type CheckRun = { status: string; conclusion: string | null };
type RawJob = { name: string; status: string; conclusion: string | null; started_at: string | null; completed_at: string | null; html_url: string };
type RawRun = { id: number; head_branch: string | null; status: string; conclusion: string | null; html_url: string };

const nextLink = (header: string | null) => header?.match(/<([^>]+)>;\s*rel="next"/)?.[1] ?? null;

export function createGitHub(opts: { token: string; repo: string; fetch?: typeof fetch; api?: string }) {
	const doFetch = opts.fetch ?? fetch;
	const base = `${opts.api ?? DEFAULT_API}/repos/${opts.repo}`;
	const headers = {
		authorization: `Bearer ${opts.token}`,
		accept: 'application/vnd.github+json',
		'x-github-api-version': '2022-11-28',
		'user-agent': 'nomi-desk',
	};

	async function send(url: string, method = 'GET', body?: unknown): Promise<Response> {
		try {
			return await doFetch(url, {
				method,
				headers: body === undefined ? headers : { ...headers, 'content-type': 'application/json' },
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
		return new GitHubError(res.status, detail ? `${message}: ${detail}` : message);
	}

	async function call<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
		const res = await send(`${base}/${path}`, method, body);
		if (!res.ok) throw await failure(res);
		return (await res.json()) as T;
	}

	async function callOrNull<T>(path: string, missing: number[]): Promise<T | null> {
		const res = await send(`${base}/${path}`);
		if (missing.includes(res.status)) return null;
		if (!res.ok) throw await failure(res);
		return (await res.json()) as T;
	}

	async function matchingRefs(prefix: string): Promise<Ref[]> {
		const all: Ref[] = [];
		let url: string | null = `${base}/git/matching-refs/${prefix}?per_page=${PAGE_SIZE}`;
		while (url) {
			const res = await send(url);
			if (res.status === 404) return all;
			if (!res.ok) throw await failure(res);
			all.push(...((await res.json()) as Ref[]));
			url = nextLink(res.headers.get('link'));
		}
		return all;
	}

	async function commitSummary(sha: string): Promise<CommitSummary | null> {
		const commit = await callOrNull<{ sha: string; commit: { message: string } }>(`commits/${sha}`, [404, 422]);
		return commit ? { sha: commit.sha, message: commit.commit.message.split('\n')[0] } : null;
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
			const ref = await callOrNull<{ object: { sha: string } }>(`git/ref/heads/${name}`, [404, 422]);
			return ref ? commitSummary(ref.object.sha) : null;
		},

		async ciState(sha: string): Promise<BranchInfo['ci']> {
			const { check_runs } = await call<{ check_runs: CheckRun[] }>(`commits/${sha}/check-runs?per_page=${PAGE_SIZE}`);
			if (check_runs.length === 0) return 'none';
			if (check_runs.some((c) => c.status !== 'completed')) return 'pending';
			if (check_runs.some((c) => c.conclusion && FAILED_CONCLUSIONS.has(c.conclusion))) return 'failure';
			return 'success';
		},

		async createRef(ref: string, sha: string): Promise<void> {
			await call('git/refs', 'POST', { ref, sha });
		},

		async refSha(ref: string): Promise<string | null> {
			const found = await callOrNull<{ object: { sha: string } }>(`git/ref/${ref.replace(/^refs\//, '')}`, [404]);
			return found?.object.sha ?? null;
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
			if (res.ok) return { url: ((await res.json()) as { html_url: string }).html_url };
			const payload = (await res.clone().json().catch(() => null)) as { errors?: { code?: string }[] } | null;
			const error = await failure(res);
			const exists = res.status === 422 && payload?.errors?.some((e) => e.code === 'already_exists');
			if (!exists) throw error;
			const existing = await call<{ id: number }>(`releases/tags/${tag}`);
			const updated = await call<{ html_url: string }>(`releases/${existing.id}`, 'PATCH', { body: notes });
			return { url: updated.html_url };
		},

		async releaseAssets(tag: string): Promise<ReleaseAsset[]> {
			const release = await callOrNull<{ assets: { name: string; size: number; browser_download_url: string }[] }>(`releases/tags/${tag}`, [404]);
			return (release?.assets ?? []).map((a) => ({ name: a.name, size: a.size, url: a.browser_download_url }));
		},

		async findRun(tag: string, sha: string): Promise<Pipeline> {
			const { workflow_runs } = await call<{ workflow_runs: RawRun[] }>(`actions/runs?head_sha=${sha}&event=push&per_page=${RECENT_RUNS}`);
			const run = workflow_runs.find((r) => r.head_branch === tag);
			if (!run) return { found: false };
			const { jobs } = await call<{ jobs: RawJob[] }>(`actions/runs/${run.id}/jobs?per_page=${PAGE_SIZE}`);
			const mapped: PipelineJob[] = jobs.map((j) => ({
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

const repoName = () => process.env.DESK_GITHUB_REPO || DEFAULT_REPO;

export function github(): GitHub | null {
	const token = process.env.DESK_GITHUB_TOKEN ?? '';
	return token ? createGitHub({ token, repo: repoName() }) : null;
}

export const repoUrl = (path = '') => `https://github.com/${repoName()}${path ? '/' + path : ''}`;
