import { actorName, body, invalid, me, ok } from '$lib/server/api';
import { createItem, log } from '$lib/server/repo';
import { parseItem } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const r = parseItem(await body(request));
	if (!r.ok) return invalid(r.errors);
	const i = await createItem(r.value);
	await log(me(locals), `${actorName(locals)} added “${i.title}” to the plan`, '/plan');
	return ok(i);
};
