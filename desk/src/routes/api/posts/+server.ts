import { actorName, body, invalid, me, ok } from '$lib/server/api';
import { createPost, log } from '$lib/server/repo';
import { parsePost } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const r = parsePost(await body(request));
	if (!r.ok) return invalid(r.errors);
	const p = await createPost(r.value, me(locals));
	await log(me(locals), `${actorName(locals)} scheduled “${p.title}”`, `/calendar?post=${p.id}`);
	return ok(p);
};
