import { error, redirect } from '@sveltejs/kit';
import { deleteBoard, openBoard } from '$server/boards';
import { loadWall } from '$server/load-wall';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params, url }) => {
	const [board, wall] = await Promise.all([openBoard(params.id), loadWall(url.searchParams)]);
	if (!board) error(404, 'There is no moodboard here.');
	return { board, ...wall };
};

export const actions: Actions = {
	delete: async ({ params }) => {
		await deleteBoard(params.id);
		redirect(303, '/boards');
	},
};
