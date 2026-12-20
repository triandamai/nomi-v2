import { error } from '@sveltejs/kit';
import { formatGitHubError, GitHubError, github, repoUrl } from '$lib/server/github';
import { getRelease, leaders } from '$lib/server/releases';
import type { PageServerLoad } from './$types';

const HEAD_FAILED = 'Couldn’t check the branch head. Try again.';

export const load: PageServerLoad = async ({ params, depends }) => {
	depends('desk:release');
	const id = Number(params.id);
	const release = Number.isInteger(id) && id > 0 ? await getRelease(id) : null;
	if (!release) error(404, { message: 'This release was deleted.' });
	const repo = repoUrl();
	const gh = github();
	if (!gh) return { connected: false, release, head: null, repo, leaders: leaders() };
	if (release.status === 'published') return { connected: true, release, head: null, repo, leaders: leaders() };
	const head = gh.branchHead(release.branch).then(
		(found) => ({ sha: found?.sha ?? null, error: found ? null : `Couldn’t find the branch ${release.branch}.` }),
		(failure) => {
			if (failure instanceof GitHubError) return { sha: null, error: formatGitHubError(failure) };
			console.error(failure);
			return { sha: null, error: HEAD_FAILED };
		},
	);
	return { connected: true, release, head, repo, leaders: leaders() };
};
