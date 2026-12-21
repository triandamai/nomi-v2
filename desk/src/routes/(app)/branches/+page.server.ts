import { formatGitHubError, GitHubError, github, repoUrl } from '$lib/server/github';
import { listBranchInfo } from '$lib/server/releases';
import type { PageServerLoad } from './$types';

const LOAD_FAILED = 'Couldn’t load branches. Try again.';

export const load: PageServerLoad = ({ depends }) => {
	depends('desk:branches');
	const gh = github();
	const repo = repoUrl();
	if (!gh) return { connected: false, branches: null, repo };
	const branches = listBranchInfo(gh).then(
		(list) => ({ list, error: null as string | null }),
		(error) => {
			if (error instanceof GitHubError) return { list: [], error: formatGitHubError(error) };
			console.error(error);
			return { list: [], error: LOAD_FAILED };
		},
	);
	return { connected: true, branches, repo };
};
