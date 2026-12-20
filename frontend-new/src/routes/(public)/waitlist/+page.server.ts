import { fail, redirect } from '@sveltejs/kit';
import { env } from '$env/dynamic/public';
import { domainsFrom } from '$lib/domains';
import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { apiUrl } from '$lib/server/api';
import { readApiError } from '$lib/server/apiError';
import { getPlatformStatus } from '$lib/server/platform';
import { organizationAndApp, type PageSeo } from '$lib/seo/seo';
import { waitlistFaqItems } from '$lib/waitlist/faq';
import { JOINED_COOKIE, joinedCookie, type JoinProblem } from '$lib/waitlist/join';
import { launchDateLabel } from '$lib/waitlist/launch';
import { normalizeRefCode, type ReferrerInfo } from '$lib/waitlist/referrals';
import { resolveLaunchVideo, resolvePublicAssetUrl } from '$lib/waitlist/video';
import type { Actions, PageServerLoad } from './$types';

const FROM_AUTH = new Set(['sign-in', 'register']);

export const load: PageServerLoad = async ({ fetch, url }) => {
	const rawRef = normalizeRefCode(url.searchParams.get('ref'));
	const [rawStatus, referrerRes] = await Promise.all([
		getPlatformStatus(fetch),
		rawRef
			? fetch(apiUrl(`/api/waitlist/referrer/${encodeURIComponent(rawRef)}`), { signal: AbortSignal.timeout(1500) }).catch(() => null)
			: Promise.resolve(null),
	]);
	const status = {
		...rawStatus,
		heroAssetUrl: resolvePublicAssetUrl(rawStatus.heroAssetUrl, env.PUBLIC_ASSETS_HOST),
	};
	let referrer: ReferrerInfo | null = null;
	let refCode = rawRef;
	if (referrerRes?.ok) {
		const info = (await referrerRes.json().catch(() => null)) as { valid?: boolean; display_name?: string } | null;
		if (info?.valid && typeof info.display_name === 'string' && info.display_name.trim()) {
			referrer = { code: rawRef, displayName: info.display_name.trim() };
		} else if (info && info.valid === false) {
			refCode = '';
		}
	}
	const domains = domainsFrom(env);
	const locale = getLocale();
	const description = m.waitlist_description();
	const launchVideo = resolveLaunchVideo(env, status.heroAssetUrl);
	const date = launchDateLabel(status.launchDate, locale);
	const faq = waitlistFaqItems(date).map(({ question, answer }) => ({ question, answer }));
	const video = launchVideo.video;
	const videoSchema = video
		? {
				name: m.waitlist_video_title(),
				description: m.waitlist_video_subtitle(),
				thumbnailUrl: video.poster ?? '/waitlist/launch-poster.webp',
				contentUrl: video.kind === 'hls' || video.kind === 'file' ? video.src : undefined,
				embedUrl: video.kind === 'youtube' || video.kind === 'iframe' ? video.embedUrl : undefined,
				duration: video.duration,
			}
		: undefined;
	const canonicalPath = status.beta === 'closed' && (!domains.landing || url.hostname === domains.landing) ? '/' : undefined;
	const seo: PageSeo = {
		title: m.waitlist_title(),
		description,
		robots: 'index',
		...(canonicalPath ? { canonicalPath } : {}),
		structured: organizationAndApp({ origin: url.origin, description, locale, faq, video: videoSchema }),
	};
	return {
		status,
		fromAuth: FROM_AUTH.has(url.searchParams.get('from') ?? ''),
		email: (url.searchParams.get('email') ?? '').slice(0, 254),
		refCode,
		referrer,
		now: Date.now(),
		launchVideo,
		seo,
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
			turnstile_token: field(data, 'turnstile_token', 2048),
			ref_code: normalizeRefCode(field(data, 'ref_code', 24)),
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
			const problem: JoinProblem =
				code === 'disposable_email'
					? 'email_disposable'
					: code === 'invalid_email_domain'
						? 'email_domain_invalid'
						: code === 'captcha_failed'
							? 'captcha_failed'
							: 'email_invalid';
			return reject(400, problem);
		}
		if (response.status === 409) return reject(409, 'closed');
		if (response.status === 429) return reject(429, 'rate_limited');
		if (response.status === 503) {
			const { code } = await readApiError(response);
			return reject(503, code === 'captcha_unavailable' ? 'captcha_failed' : 'failed');
		}
		return reject(502, 'failed');
	},
};
