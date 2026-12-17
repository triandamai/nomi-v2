import type { BetaAdmin } from '$lib/admin/waitlist';
import { act, field, getJson, mustLoad } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ beta: mustLoad(await getJson<BetaAdmin>(event, '/api/admin/platform/beta')) });

export const actions: Actions = {
	set: async (event) => {
		const beta = field(await event.request.formData(), 'beta') === 'open' ? 'open' : 'closed';
		return act<{ beta: string; moved_to_waitlist: number }>(event, 'set', '/api/admin/platform/beta', 'PUT', { beta });
	},
};
