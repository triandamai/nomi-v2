import { error } from '@sveltejs/kit';
import { idParam, ok } from '$lib/server/api';
import { deleteSavedView } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const DELETE: RequestHandler = async ({ params }) => {
	const deleted = await deleteSavedView(idParam(params.id));
	if (!deleted) error(404, { message: 'Saved view not found.' });
	return ok();
};
