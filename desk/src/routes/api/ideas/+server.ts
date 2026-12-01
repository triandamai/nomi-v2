import { actorName, body, invalid, me, ok } from '$lib/server/api';
import { createIdea, log } from '$lib/server/repo';
import { parseIdea } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const r = parseIdea(await body(request));
	if (!r.ok) return invalid(r.errors);
	const i = await createIdea(r.value, me(locals));
	await log(me(locals), `${actorName(locals)} added an idea: “${i.text.slice(0, 60)}”`, '/ideas');
	return ok(i);
};
