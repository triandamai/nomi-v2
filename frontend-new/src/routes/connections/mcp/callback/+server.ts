import { redirect } from '@sveltejs/kit';
import { finishMcpOAuth } from '$lib/server/connections';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const code = event.url.searchParams.get('code');
	const state = event.url.searchParams.get('state');
	if (event.url.searchParams.get('error') || !code || !state) {
		redirect(303, '/settings/connections?error=declined');
	}
	const done = await finishMcpOAuth(event, code, state);
	if (!done.ok) redirect(303, '/settings/connections?error=failed');
	redirect(303, '/settings/connections?connected=mcp');
};
