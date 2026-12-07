import { error } from '@sveltejs/kit';
import { body, idParam, me, ok } from '$lib/server/api';
import { markNotificationRead } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const memberId = me(locals);
	if (!memberId) error(403, { message: 'No member profile linked.' });
	const raw = await body(request);
	const read = raw.read !== false;
	const updated = await markNotificationRead(idParam(params.id), memberId, read);
	if (!updated) error(404, { message: 'Notification not found.' });
	return ok();
};
