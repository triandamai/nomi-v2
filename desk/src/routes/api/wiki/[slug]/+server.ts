import { error } from '@sveltejs/kit';
import { actorName, body, invalid, me, ok, requireWikiEditor } from '$lib/server/api';
import { log } from '$lib/server/repo';
import { parseWikiPage } from '$lib/server/validate';
import { deleteWikiPage, getWikiPage, listWikiRevisions, updateWikiPage } from '$lib/server/wiki-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params }) => {
	const page = await getWikiPage(params.slug);
	if (!page) error(404, { message: 'Wiki chapter not found.' });
	const revisions = await listWikiRevisions(page.id);
	return ok({ page, revisions });
};

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const user = requireWikiEditor(locals);
	const r = parseWikiPage(await body(request));
	if (!r.ok) return invalid(r.errors);
	if (r.value.slug !== params.slug && (await getWikiPage(r.value.slug))) {
		return invalid({ slug: `A chapter with slug "${r.value.slug}" already exists.` });
	}
	const page = await updateWikiPage(params.slug, r.value, user.id);
	if (!page) error(404, { message: 'Wiki chapter not found.' });
	await log(me(locals), `${actorName(locals)} updated Wiki chapter “${page.title}”`, `/wiki/${page.slug}`);
	return ok(page);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	requireWikiEditor(locals);
	const title = await deleteWikiPage(params.slug);
	if (!title) error(404, { message: 'Wiki chapter not found.' });
	await log(me(locals), `${actorName(locals)} deleted Wiki chapter “${title}”`, '/wiki');
	return ok();
};
