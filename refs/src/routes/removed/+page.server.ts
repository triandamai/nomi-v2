import { readForm } from '$server/form';
import { removedRefs, setRemoved } from '$server/refs';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({ refs: await removedRefs() });

export const actions: Actions = {
	restore: async ({ request, locals }) => setRemoved((await readForm(request)).list('id'), false, locals.person!.id),
};
