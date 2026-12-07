import { actorName, body, invalid, me, ok, requireWikiEditor } from '$lib/server/api';
import { log } from '$lib/server/repo';
import { parseWikiPage } from '$lib/server/validate';
import { createWikiPage, getWikiPage, listWikiPages } from '$lib/server/wiki-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async () => ok(await listWikiPages());

export const POST: RequestHandler = async ({ request, locals }) => {
	const user = requireWikiEditor(locals);
	const r = parseWikiPage(await body(request));
	if (!r.ok) return invalid(r.errors);
	if (await getWikiPage(r.value.slug)) {
		return invalid({ slug: `A chapter with slug "${r.value.slug}" already exists.` });
	}
	const page = await createWikiPage(r.value, user.id);
	await log(me(locals), `${actorName(locals)} created Wiki chapter “${page.title}”`, `/wiki/${page.slug}`);
	return ok(page);
};
