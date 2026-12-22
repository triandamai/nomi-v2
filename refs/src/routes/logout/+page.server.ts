import { redirect } from '@sveltejs/kit';
import { closeSession } from '$server/session-cookie';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = () => redirect(303, '/');

export const actions: Actions = {
	default: async ({ cookies }) => {
		await closeSession(cookies);
		redirect(303, '/login');
	},
};
