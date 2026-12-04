import { body, idParam, invalid, ok } from '$lib/server/api';
import { deleteBudget, setBudgetStatus } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const { status } = await body(request);
	if (status !== 'planned' && status !== 'bought' && status !== 'reimbursed') return invalid({ status: 'Pick a status.' });
	await setBudgetStatus(idParam(params.id), status);
	return ok();
};

export const DELETE: RequestHandler = async ({ params }) => {
	await deleteBudget(idParam(params.id));
	return ok();
};
