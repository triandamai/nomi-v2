import { body, invalid, ok } from '$lib/server/api';
import { createBudget } from '$lib/server/repo';
import { parseBudget } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request }) => {
	const r = parseBudget(await body(request));
	if (!r.ok) return invalid(r.errors);
	return ok(await createBudget(r.value));
};
