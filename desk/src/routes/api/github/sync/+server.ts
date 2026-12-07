import { error, json } from '@sveltejs/kit';
import { syncRecentGitHubPrs } from '$lib/server/github-pr-sync';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async () => {
	try {
		const result = await syncRecentGitHubPrs();
		return json(result);
	} catch (e: any) {
		error(503, { message: e?.message || 'GitHub sync failed.' });
	}
};
