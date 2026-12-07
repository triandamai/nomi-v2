import { error } from '@sveltejs/kit';
import { actorName, body, idParam, me, ok, requireWikiEditor } from '$lib/server/api';
import { log } from '$lib/server/repo';
import { restoreWikiRevision } from '$lib/server/wiki-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request, locals }) => {
	const user = requireWikiEditor(locals);
	const payload = await body(request);
	const revisionId = idParam(String(payload.revisionId ?? ''));
	const page = await restoreWikiRevision(params.slug, revisionId, user.id);
	if (!page) error(404, { message: 'Wiki chapter or revision not found.' });
	await log(me(locals), `${actorName(locals)} restored “${page.title}” to revision #${revisionId}`, `/wiki/${page.slug}`);
	return ok(page);
};
