import { invalid, ok } from '$lib/server/api';
import { withGitHub } from '$lib/server/release-api';
import { branchOptions } from '$lib/server/releases';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) => {
	const kind = url.searchParams.get('kind');
	if (kind !== 'staging' && kind !== 'release') return invalid({ kind: 'Pick staging or release.' });
	return withGitHub(async (gh) => ok(await branchOptions(gh, kind)));
};
