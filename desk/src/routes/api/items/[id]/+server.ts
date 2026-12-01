import { error } from '@sveltejs/kit';
import { actorName, body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteItem, log, updateItem } from '$lib/server/repo';
import { parseItem } from '$lib/server/validate';
import type { RequestHandler } from './$types';

const LABEL: Record<string, string> = { todo: 'To do', doing: 'Doing', blocked: 'Blocked', done: 'Done' };

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const b = await body(request);
	const id = idParam(params.id);
	// A status change on its own, from the list; otherwise the whole item.
	if (Object.keys(b).length === 1 && 'status' in b) {
		if (!(String(b.status) in LABEL)) return invalid({ status: 'Pick a status.' });
		const i = await updateItem(id, { status: b.status as 'todo' });
		if (!i) error(404, { message: 'This item was deleted.' });
		await log(me(locals), `${actorName(locals)} moved “${i.title}” to ${LABEL[i.status]}`, '/plan');
		return ok(i);
	}
	const r = parseItem(b);
	if (!r.ok) return invalid(r.errors);
	const i = await updateItem(id, r.value);
	if (!i) error(404, { message: 'This item was deleted.' });
	return ok(i);
};

export const DELETE: RequestHandler = async ({ params }) => {
	await deleteItem(idParam(params.id));
	return ok();
};
