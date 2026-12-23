import { json } from '@sveltejs/kit';
import { FIRST_TITLE } from '$refs/moodboard';
import { addToBoard, listBoards, makeBoard } from '$server/boards';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async () => json(await listBoards(), { headers: { 'Cache-Control': 'private, no-store' } });

export const POST: RequestHandler = async ({ request, locals }) => {
	const { refs, board } = (await request.json().catch(() => null)) ?? {};
	if (!Array.isArray(refs) || !refs.every((ref) => typeof ref === 'string')) return json({ problem: 'Choose at least one design.' }, { status: 400 });
	const answer = typeof board === 'string' ? await addToBoard(board, refs) : await makeBoard({ title: FIRST_TITLE, refs }, { personId: locals.person!.id });
	return json(answer, { status: 'problem' in answer ? 400 : 200 });
};
