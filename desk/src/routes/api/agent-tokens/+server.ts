import { json } from '@sveltejs/kit';
import { body, invalid } from '$lib/server/api';
import { createAgentToken, listAgentTokens } from '$lib/server/agent-auth';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => json({ tokens: await listAgentTokens(locals.user!.id) });

export const POST: RequestHandler = async ({ request, locals }) => {
	const name = String((await body(request)).name ?? '').trim();
	if (!name) return invalid({ name: 'Name the token after the agent or machine, e.g. "Claude Code · MacBook".' });
	if (name.length > 80) return invalid({ name: 'Keep the name under 80 characters.' });
	const { token, raw } = await createAgentToken(locals.user!.id, locals.user!.memberId, name);
	return json({ token, raw }, { status: 201 });
};
