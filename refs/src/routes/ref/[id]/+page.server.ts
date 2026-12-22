import { error } from '@sveltejs/kit';
import { openRef, setRemoved, similarRefs } from '$server/refs';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
	const ref = await openRef(params.id);
	if (!ref) error(404, 'There is no design here.');
	return { ref, similar: ref.state === 'live' ? await similarRefs(ref) : [] };
};

export const actions: Actions = {
	remove: ({ params, locals }) => setRemoved(params.id, true, locals.person!.id),
	restore: ({ params, locals }) => setRemoved(params.id, false, locals.person!.id),
};
