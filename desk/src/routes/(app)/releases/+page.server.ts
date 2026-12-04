import { previousTag } from '$lib/domain/semver';
import type { BranchInfo } from '$lib/domain/types';
import { GitHubError, github, repoUrl } from '$lib/server/github';
import { listBranchInfo, listReleases } from '$lib/server/releases';
import type { PageServerLoad } from './$types';

type ReleasableBranch = BranchInfo & { previousTag: string | null };

const BRANCHES_FAILED = 'Couldn’t load branches. Try again.';

export const load: PageServerLoad = async ({ depends, url }) => {
	depends('desk:releases');
	const releases = await listReleases();
	const picked = url.searchParams.get('branch');
	const repo = repoUrl();
	const gh = github();
	if (!gh) return { connected: false, releases, branches: null, picked, repo };
	const branches = Promise.all([listBranchInfo(gh), gh.listTags()]).then(
		([list, tags]) => ({ list: list.map((b): ReleasableBranch => ({ ...b, previousTag: previousTag(b.nextTag.tag, tags) })), error: null as string | null }),
		(error) => {
			if (error instanceof GitHubError) return { list: [] as ReleasableBranch[], error: `GitHub said: ${error.message}` };
			console.error(error);
			return { list: [] as ReleasableBranch[], error: BRANCHES_FAILED };
		},
	);
	return { connected: true, releases, branches, picked, repo };
};
