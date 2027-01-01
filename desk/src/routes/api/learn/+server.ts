import { learnHref, learnTitle } from '$lib/domain/learn';
import { actorName, body, invalid, me, ok, requireLearnEditor } from '$lib/server/api';
import { createLearnPage, getLearnPage, listLearnPages } from '$lib/server/learn-repo';
import { log } from '$lib/server/repo';
import { parseLearnPage } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async () => ok(await listLearnPages());

export const POST: RequestHandler = async ({ request, locals }) => {
	const user = requireLearnEditor(locals);
	const r = parseLearnPage(await body(request));
	if (!r.ok) return invalid(r.errors);
	if (r.value.parentId && !(await getLearnPage(r.value.parentId))) return invalid({ parentId: 'That page was deleted. Pick another one.' });
	const page = await createLearnPage(r.value, user.id);
	await log(me(locals), `${actorName(locals)} added the Learn page “${learnTitle(page)}”`, learnHref(page));
	return ok(page);
};
