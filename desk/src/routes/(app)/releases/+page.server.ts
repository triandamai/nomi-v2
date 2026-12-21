import { previousTag } from '$lib/domain/semver';
import type { BranchInfo, Release } from '$lib/domain/types';
import { formatGitHubError, GitHubError, github, repoUrl, type GitHub } from '$lib/server/github';
import { listBranchInfoWithTags, listReleases, pipeline } from '$lib/server/releases';
import type { PageServerLoad } from './$types';

type ReleasableBranch = BranchInfo & { previousTag: string | null };
type RunState = Pick<Release, 'runStatus' | 'runConclusion'>;

const BRANCHES_FAILED = 'Couldn’t load branches. Try again.';
const RUN_REFRESH_LIMIT = 5;
const RECENT_PUBLISH_MS = 86_400_000;

async function refreshRun(gh: GitHub, id: number): Promise<{ entry: [number, RunState] | null; rateLimited: boolean }> {
	try {
		const run = await pipeline(gh, id);
		return { entry: run.found ? [id, { runStatus: run.status, runConclusion: run.conclusion }] : null, rateLimited: false };
	} catch (error) {
		if (error instanceof GitHubError && error.rateLimited) return { entry: null, rateLimited: true };
		if (!(error instanceof GitHubError)) console.error(error);
		return { entry: null, rateLimited: false };
	}
}

async function refreshRuns(gh: GitHub, releases: Release[]): Promise<Record<number, RunState>> {
	const cutoff = Date.now() - RECENT_PUBLISH_MS;
	const unfinished = releases
		.filter((r) => r.status === 'published' && r.runStatus !== 'completed' && (r.runStatus !== null || (r.publishedAt !== null && Date.parse(r.publishedAt) > cutoff)))
		.slice(0, RUN_REFRESH_LIMIT);
	const refreshed: [number, RunState][] = [];
	for (const r of unfinished) {
		const { entry, rateLimited } = await refreshRun(gh, r.id);
		if (entry) refreshed.push(entry);
		if (rateLimited) break;
	}
	return Object.fromEntries(refreshed);
}

export const load: PageServerLoad = async ({ depends, url }) => {
	depends('desk:releases');
	const releases = await listReleases();
	const picked = url.searchParams.get('branch');
	const repo = repoUrl();
	const gh = github();
	if (!gh) return { connected: false, releases, branches: null, runs: null, picked, repo };
	const branches = listBranchInfoWithTags(gh).then(
		({ list, tags }) => ({ list: list.map((b): ReleasableBranch => ({ ...b, previousTag: previousTag(b.nextTag.tag, tags) })), tags, error: null as string | null }),
		(error) => {
			if (error instanceof GitHubError) return { list: [] as ReleasableBranch[], tags: [] as string[], error: formatGitHubError(error) };
			console.error(error);
			return { list: [] as ReleasableBranch[], tags: [] as string[], error: BRANCHES_FAILED };
		},
	);
	const runs = refreshRuns(gh, releases).catch((error) => {
		console.error(error);
		return {} as Record<number, RunState>;
	});
	return { connected: true, releases, branches, runs, picked, repo };
};
