import { error } from '@sveltejs/kit';
import { today } from '$lib/domain/dates';
import { actorName, body, idParam, invalid, me, ok } from '$lib/server/api';
import { deletePost, log, setPostStatus, updatePost } from '$lib/server/repo';
import { parsePost } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const PUT: RequestHandler = async ({ params, request, locals }) => {
	const r = parsePost(await body(request));
	if (!r.ok) return invalid(r.errors);
	const p = await updatePost(idParam(params.id), r.value);
	if (!p) error(404, { message: 'This post was deleted.' });
	await log(me(locals), `${actorName(locals)} updated “${p.title}”`, `/calendar?post=${p.id}`);
	return ok(p);
};

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const b = await body(request);
	const status = b.status;
	if (status !== 'draft' && status !== 'scheduled' && status !== 'posted') return invalid({ status: 'Pick a status.' });
	const p = await setPostStatus(idParam(params.id), status, today());
	if (!p) error(404, { message: 'This post was deleted.' });
	if (status === 'posted') await log(me(locals), `${actorName(locals)} marked “${p.title}” posted`, `/calendar?post=${p.id}`);
	return ok(p);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	const title = await deletePost(idParam(params.id));
	if (title) await log(me(locals), `${actorName(locals)} deleted “${title}”`);
	return ok();
};
