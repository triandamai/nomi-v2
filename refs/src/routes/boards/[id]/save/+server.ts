import { json } from '@sveltejs/kit';
import { saveBoard } from '$server/boards';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request }) => json(await saveBoard(params.id, await request.json().catch(() => null)));
