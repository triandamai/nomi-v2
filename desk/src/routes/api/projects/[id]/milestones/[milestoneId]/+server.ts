import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, ok } from '$lib/server/api';
import { deleteMilestone, updateMilestone } from '$lib/server/projects-repo';
import { parseMilestonePatch } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const milestoneId = idParam(params.milestoneId);
	const parsed = parseMilestonePatch(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	if (!Object.keys(parsed.data).length) return invalid({ status: 'Nothing to update.' });
	const updated = await updateMilestone(milestoneId, parsed.data);
	if (!updated) error(404, { message: 'Milestone not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params }) => {
	const okDel = await deleteMilestone(idParam(params.milestoneId));
	if (!okDel) error(404, { message: 'Milestone not found.' });
	return ok();
};
