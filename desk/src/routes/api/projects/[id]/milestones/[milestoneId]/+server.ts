import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, ok } from '$lib/server/api';
import { deleteMilestone, updateMilestone } from '$lib/server/projects-repo';
import { parseMilestone } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const milestoneId = idParam(params.milestoneId);
	const raw = await body(request);
	const patch: Record<string, unknown> = {};
	if (raw.name !== undefined || raw.dueDate !== undefined) {
		const parsed = parseMilestone(raw);
		if (!parsed.ok) return invalid(parsed.errors);
		Object.assign(patch, parsed.data);
	} else if (raw.status === 'open' || raw.status === 'done') {
		patch.status = raw.status;
	} else {
		return invalid({ status: 'Nothing to update.' });
	}
	const updated = await updateMilestone(milestoneId, patch as any);
	if (!updated) error(404, { message: 'Milestone not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params }) => {
	const okDel = await deleteMilestone(idParam(params.milestoneId));
	if (!okDel) error(404, { message: 'Milestone not found.' });
	return ok();
};
