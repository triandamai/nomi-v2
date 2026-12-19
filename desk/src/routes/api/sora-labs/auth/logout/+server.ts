import { json } from '@sveltejs/kit';
import { revokeAgentToken } from '$lib/server/agent-auth';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals }) => {
	if (locals.user && locals.agentTokenId) {
		await revokeAgentToken(locals.agentTokenId, locals.user.id);
	}
	return json({ ok: true });
};
