import { error, redirect } from '@sveltejs/kit';
import { readPage, wallSize } from '$refs/search-query';
import { countSimilar, openRef, setRemoved, similarRefs } from '$server/refs';
import { approveRef } from '$server/save-ref';
import type { Actions, PageServerLoad } from './$types';

const FIRST_SIMILAR = 24;

export const load: PageServerLoad = async ({ params, url }) => {
	const ref = await openRef(params.id);
	if (!ref) error(404, 'There is no design here.');
	const page = readPage(url.searchParams.get('page'));
	if (ref.state !== 'live') return { ref, page, similar: [], similarTotal: 0 };
	const [similar, similarTotal] = await Promise.all([similarRefs(ref, wallSize(page, FIRST_SIMILAR)), countSimilar(ref)]);
	return { ref, page, similar, similarTotal };
};

export const actions: Actions = {
	remove: async ({ params, locals }) => {
		const wasWaiting = (await openRef(params.id))?.state === 'waiting';
		await setRemoved([params.id], true, locals.person!.id);
		if (wasWaiting) redirect(303, '/waiting');
	},
	add: async ({ params, locals }) => {
		await approveRef(params.id, locals.person!.id);
		redirect(303, '/waiting');
	},
	restore: ({ params, locals }) => setRemoved([params.id], false, locals.person!.id),
};
