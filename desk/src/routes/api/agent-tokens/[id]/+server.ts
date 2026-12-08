import { error } from '@sveltejs/kit';
import { idParam, ok } from '$lib/server/api';
import { revokeAgentToken } from '$lib/server/agent-auth';
import type { RequestHandler } from './$types';

export const DELETE: RequestHandler = async ({ params, locals }) => {
	if (!(await revokeAgentToken(idParam(params.id), locals.user!.id))) error(404, { message: 'Token not found.' });
	return ok();
};
