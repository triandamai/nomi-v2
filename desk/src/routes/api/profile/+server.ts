import { json } from '@sveltejs/kit';
import { body, invalid } from '$lib/server/api';
import { ProfileError, updateProfileName } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ request, locals }) => {
	const b = await body(request);
	const user = locals.user!;
	try {
		const name = await updateProfileName(user.id, user.memberId, String(b.name ?? ''));
		return json({ name });
	} catch (e) {
		if (e instanceof ProfileError) return invalid({ [e.field]: e.message });
		throw e;
	}
};
