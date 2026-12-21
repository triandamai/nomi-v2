import { json } from '@sveltejs/kit';
import { send } from '$lib/server/admin';
import type { RequestHandler } from './$types';

const ALLOWED_OPS = new Set(['test', 'scan', 'start', 'cancel', 'clear']);

export const POST: RequestHandler = async (event) => {
	let body: { op?: unknown; payload?: unknown };
	try {
		body = (await event.request.json()) as { op?: unknown; payload?: unknown };
	} catch {
		return json({ error: 'Invalid request payload.' }, { status: 400 });
	}

	const op = typeof body.op === 'string' ? body.op.trim() : '';
	if (!ALLOWED_OPS.has(op)) {
		return json({ error: 'Unsupported storage migration operation.' }, { status: 400 });
	}

	const res = await send(event, `/api/admin/storage/migration/${op}`, 'POST', body.payload ?? {});
	if (!res.ok) {
		const status = res.problem.status >= 400 ? res.problem.status : 500;
		return json({ error: res.problem.message }, { status });
	}
	return json(res.data, { status: op === 'start' ? 202 : 200 });
};
