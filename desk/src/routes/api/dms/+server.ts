import { error } from '@sveltejs/kit';
import { isDate } from '$lib/domain/dates';
import { body, invalid, me, ok } from '$lib/server/api';
import { setDms } from '$lib/server/repo';
import type { RequestHandler } from './$types';

/** Your own DM count for a day. */
export const PUT: RequestHandler = async ({ request, locals }) => {
	const member = me(locals);
	if (!member) error(400, { message: 'Your account isn’t linked to a team member yet. Ask an admin.' });
	const { date, count } = await body(request);
	if (!isDate(date) || typeof count !== 'number' || !Number.isFinite(count)) return invalid({ count: 'Enter a number.' });
	await setDms(member, date, count);
	return ok();
};
