import { ok } from '$lib/server/api';
import { disconnectGoogleAccount } from '$lib/server/google-drive';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals }) => {
	await disconnectGoogleAccount(locals.user!.id);
	return ok();
};
