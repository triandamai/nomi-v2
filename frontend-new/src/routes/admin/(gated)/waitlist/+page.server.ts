import { DEFAULT_RANGE, RANGES, type AdminReferralsReport, type BetaAdmin, type Summary } from '$lib/admin/waitlist';
import { act, field, getJson, mustLoad } from '$lib/server/admin';
import { invalidatePublicCache } from '$lib/server/publicCache';
import type { PublicStorageItem, PublicStorageResponse } from '../storage/public/+page.server';
import type { Actions, PageServerLoad } from './$types';

const DAY_MS = 24 * 60 * 60 * 1000;
const isoDay = (time: number) => new Date(time).toISOString().slice(0, 10);

export const load: PageServerLoad = async (event) => {
	const asked = Number(event.url.searchParams.get('days'));
	const days = (RANGES as readonly number[]).includes(asked) ? asked : DEFAULT_RANGE;
	const now = Date.now();
	const [summaryRes, betaRes, referralsRes, storageRes] = await Promise.all([
		getJson<Summary>(event, `/api/admin/waitlist/summary?from=${isoDay(now - (days - 1) * DAY_MS)}&to=${isoDay(now)}`),
		getJson<BetaAdmin>(event, '/api/admin/platform/beta'),
		getJson<AdminReferralsReport>(event, '/api/admin/waitlist/referrals?limit=5'),
		getJson<PublicStorageResponse>(event, '/api/admin/storage/public'),
	]);
	const publicAssets: PublicStorageItem[] = storageRes.ok ? storageRes.data.items : [];
	return { days, summary: mustLoad(summaryRes), beta: mustLoad(betaRes), referrals: referralsRes.ok ? referralsRes.data : null, publicAssets };
};

export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		const res = await act(event, 'save', '/api/admin/waitlist/settings', 'PUT', {
			status: form.get('open') === 'on' ? 'open' : 'closed',
			closed_message: field(form, 'closed_message'),
			launch_date: field(form, 'launch_date'),
			hero_asset_url: field(form, 'hero_asset_url'),
		});
		await invalidatePublicCache('platform-status');
		return res;
	},
	mode: async (event) => {
		const beta = field(await event.request.formData(), 'beta') === 'open' ? 'open' : 'closed';
		const res = await act<{ beta: string; moved_to_waitlist: number }>(event, 'mode', '/api/admin/platform/beta', 'PUT', { beta });
		await invalidatePublicCache('platform-status');
		return res;
	},
};
