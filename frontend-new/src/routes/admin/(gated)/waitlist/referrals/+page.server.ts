import type { AdminReferralsReport } from '$lib/admin/waitlist';
import { act, field, getJson, mustLoad } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

const STATUS_FILTERS = new Set(['eligible', 'disqualified']);

export const load: PageServerLoad = async (event) => {
	const q = (event.url.searchParams.get('q') ?? '').trim().slice(0, 120);
	const rawStatus = (event.url.searchParams.get('status') ?? '').trim();
	const status = STATUS_FILTERS.has(rawStatus) ? rawStatus : '';
	const params = new URLSearchParams();
	if (q) params.set('q', q);
	if (status) params.set('status', status);
	const query = params.toString();
	const report = mustLoad(await getJson<AdminReferralsReport>(event, `/api/admin/waitlist/referrals${query ? `?${query}` : ''}`));
	return { report, filter: { q, status }, query };
};

export const actions: Actions = {
	eligibility: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'id');
		const disqualified = field(form, 'disqualified') === 'true';
		const reason = field(form, 'reason');
		return act(event, 'eligibility', `/api/admin/waitlist/referrals/${encodeURIComponent(id)}/eligibility`, 'PATCH', {
			disqualified,
			reason,
		});
	},
};
