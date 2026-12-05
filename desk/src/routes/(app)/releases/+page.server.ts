import { previousTag } from '$lib/domain/semver';
import type { BranchInfo, Release } from '$lib/domain/types';
import { GitHubError, github, repoUrl, type GitHub } from '$lib/server/github';
import { listBranchInfo, listReleases, pipeline } from '$lib/server/releases';
import type { PageServerLoad } from './$types';

type ReleasableBranch = BranchInfo & { previousTag: string | null };
type RunState = Pick<Release, 'runStatus' | 'runConclusion'>;

const BRANCHES_FAILED = 'Couldn’t load branches. Try again.';
const RUN_REFRESH_LIMIT = 5;

async function refreshRun(gh: GitHub, id: number): Promise<[number, RunState] | null> {
	try {
		const run = await pipeline(gh, id);
		return run.found ? [id, { runStatus: run.status, runConclusion: run.conclusion }] : null;
	} catch (error) {
		if (!(error instanceof GitHubError)) console.error(error);
		return null;
	}
}

async function refreshRuns(gh: GitHub, releases: Release[]): Promise<Record<number, RunState>> {
	const unfinished = releases.filter((r) => r.status === 'published' && r.runStatus !== 'completed').slice(0, RUN_REFRESH_LIMIT);
	const refreshed = await Promise.all(unfinished.map((r) => refreshRun(gh, r.id)));
	return Object.fromEntries(refreshed.filter((entry) => entry !== null));
}

export const load: PageServerLoad = async ({ depends, url }) => {
	depends('desk:releases');
	const releases = await listReleases();
	const picked = url.searchParams.get('branch');
	const repo = repoUrl();
	const gh = github();
	if (!gh) return { connected: false, releases, branches: null, runs: null, picked, repo };
	const branches = Promise.all([listBranchInfo(gh), gh.listTags()]).then(
		([list, tags]) => ({ list: list.map((b): ReleasableBranch => ({ ...b, previousTag: previousTag(b.nextTag.tag, tags) })), tags, error: null as string | null }),
		(error) => {
			if (error instanceof GitHubError) return { list: [] as ReleasableBranch[], tags: [] as string[], error: `GitHub said: ${error.message}` };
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
