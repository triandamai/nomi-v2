import { fail, redirect } from '@sveltejs/kit';
import { getLocale } from '$lib/paraglide/runtime';
import { apiUrl } from '$lib/server/api';
import { readApiError } from '$lib/server/apiError';
import { getPlatformStatus } from '$lib/server/platform';
import { JOINED_COOKIE, joinedCookie, type JoinProblem } from '$lib/waitlist/join';
import type { Actions, PageServerLoad } from './$types';

const FROM_AUTH = new Set(['sign-in', 'register']);

export const load: PageServerLoad = async ({ fetch, url }) => {
	const status = await getPlatformStatus(fetch);
	return {
		status,
		fromAuth: FROM_AUTH.has(url.searchParams.get('from') ?? ''),
		email: (url.searchParams.get('email') ?? '').slice(0, 254),
		now: Date.now(),
	};
};

const field = (data: FormData, name: string, limit: number) => String(data.get(name) ?? '').trim().slice(0, limit);

export const actions: Actions = {
	join: async ({ request, fetch, cookies, getClientAddress }) => {
		const data = await request.formData();
		const email = field(data, 'email', 254);
		const values = { email, businessType: field(data, 'business_type', 40), building: field(data, 'building', 280) };
		const reject = (status: number, problem: JoinProblem) => fail(status, { problem, values });
		if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) return reject(400, 'email_invalid');

		const body = {
			email,
			business_type: values.businessType,
			building: values.building,
			locale: getLocale(),
			utm_source: field(data, 'utm_source', 120),
			utm_medium: field(data, 'utm_medium', 120),
			utm_campaign: field(data, 'utm_campaign', 120),
			referrer_host: field(data, 'referrer_host', 120),
		};
		const response = await fetch(apiUrl('/api/waitlist'), {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', 'X-Forwarded-For': getClientAddress() },
			body: JSON.stringify(body),
		}).catch(() => null);
		if (!response) return reject(503, 'failed');
		if (response.ok) {
			cookies.set(JOINED_COOKIE, joinedCookie({ email, building: values.building }), { path: '/waitlist', httpOnly: true, sameSite: 'lax', maxAge: 60 * 60 * 24 });
			redirect(303, '/waitlist/joined');
		}
		if (response.status === 400) {
			const { code } = await readApiError(response);
			return reject(400, code === 'disposable_email' ? 'email_disposable' : 'email_invalid');
		}
		if (response.status === 409) return reject(409, 'closed');
		if (response.status === 429) return reject(429, 'rate_limited');
		return reject(502, 'failed');
	},
};
