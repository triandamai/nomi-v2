import { json } from '@sveltejs/kit';
import { readEdits } from '$lib/canvas/edits';
import { EDITS_MAX, saveEdits } from '$lib/server/canvas/project';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = (await event.request.json().catch(() => null)) as { page?: unknown; edits?: unknown } | null;
	const { edits, refused } = readEdits(body?.edits);
	const total = edits.length + refused.length;
	if (total === 0 || total > EDITS_MAX) return new Response(null, { status: 400 });
	const page = typeof body?.page === 'string' ? body.page.slice(0, 200) : '/';
	const answer = await saveEdits(event, event.params.id, page, edits, refused);
	return 'failed' in answer ? json({ message: answer.message }, { status: answer.status }) : json(answer);
};
