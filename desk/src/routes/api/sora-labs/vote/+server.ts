import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { recordSoraVote, SoraLabsError } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const payload = await body(request);
	try {
		const result = await recordSoraVote(payload, locals.user);
		return json(result, { status: 201 });
	} catch (err) {
		if (err instanceof SoraLabsError) {
			return json({ ok: false, error: err.message }, { status: err.status });
		}
		throw err;
	}
};
