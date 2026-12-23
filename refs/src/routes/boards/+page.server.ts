import { error, redirect } from '@sveltejs/kit';
import { FIRST_TITLE } from '$refs/moodboard';
import { listBoards, makeBoard } from '$server/boards';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({ boards: await listBoards() });

export const actions: Actions = {
	default: async ({ locals }) => {
		const made = await makeBoard({ title: FIRST_TITLE, refs: [] }, { personId: locals.person!.id });
		if ('problem' in made) error(400, made.problem);
		redirect(303, `/boards/${made.id}`);
	},
};
