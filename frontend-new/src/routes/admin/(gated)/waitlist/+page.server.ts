import { DEFAULT_RANGE, RANGES, type Summary } from '$lib/admin/waitlist';
import { act, field, getJson, mustLoad } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

const DAY_MS = 24 * 60 * 60 * 1000;
const isoDay = (time: number) => new Date(time).toISOString().slice(0, 10);

export const load: PageServerLoad = async (event) => {
	const asked = Number(event.url.searchParams.get('days'));
	const days = (RANGES as readonly number[]).includes(asked) ? asked : DEFAULT_RANGE;
	const now = Date.now();
	const summary = mustLoad(await getJson<Summary>(event, `/api/admin/waitlist/summary?from=${isoDay(now - (days - 1) * DAY_MS)}&to=${isoDay(now)}`));
	return { days, summary };
};

export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		return act(event, 'save', '/api/admin/waitlist/settings', 'PUT', {
			status: form.get('open') === 'on' ? 'open' : 'closed',
			closed_message: field(form, 'closed_message'),
			launch_date: field(form, 'launch_date'),
			hero_asset_url: field(form, 'hero_asset_url'),
		});
	},
};
