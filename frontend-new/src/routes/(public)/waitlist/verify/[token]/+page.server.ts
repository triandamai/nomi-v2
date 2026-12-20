import { fail } from '@sveltejs/kit';
import { env } from '$env/dynamic/public';
import { domainsFrom } from '$lib/domains';
import { apiUrl } from '$lib/server/api';
import { getPlatformStatus } from '$lib/server/platform';
import { DEFAULT_PRIZE_TIERS, type PrizeTier, type PublicLeaderboardEntry, type VerifiedReferralPayload } from '$lib/waitlist/referrals';
import type { Actions, PageServerLoad } from './$types';

const TOKEN = /^[0-9a-f]{64}$/;

export type VerifyOutcome = 'verified' | 'invalid' | 'failed';

const emptyReferral = {
	referralCode: '',
	referralUrl: '',
	displayName: '',
	verifiedReferrals: 0,
	pendingReferrals: 0,
	rank: null as number | null,
	rewardTokens: 0,
	disqualified: false,
	totalParticipants: 0,
	prizeTiers: DEFAULT_PRIZE_TIERS as PrizeTier[],
	leaderboard: [] as PublicLeaderboardEntry[],
};

export const load: PageServerLoad = async ({ fetch, params, url }) => {
	const status = await getPlatformStatus(fetch);
	if (!TOKEN.test(params.token)) {
		return { outcome: 'invalid' as VerifyOutcome, email: '', alreadyVerified: false, status, ...emptyReferral };
	}
	const response = await fetch(apiUrl('/api/waitlist/verify'), {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ token: params.token }),
	}).catch(() => null);
	if (!response) {
		return { outcome: 'failed' as VerifyOutcome, email: '', alreadyVerified: false, status, ...emptyReferral };
	}
	if (response.ok) {
		const body = (await response.json().catch(() => ({}))) as Partial<VerifiedReferralPayload>;
		const domains = domainsFrom(env);
		const referralCode = typeof body.referral_code === 'string' ? body.referral_code : '';
		const shareOrigin = domains.landing ? `${url.protocol}//${domains.landing}` : url.origin;
		const referralUrl = referralCode ? `${shareOrigin}/?ref=${encodeURIComponent(referralCode)}` : '';
		return {
			outcome: 'verified' as VerifyOutcome,
			email: typeof body.email === 'string' ? body.email : '',
			alreadyVerified: Boolean(body.already_verified),
			status,
			referralCode,
			referralUrl,
			displayName: typeof body.display_name === 'string' ? body.display_name : '',
			verifiedReferrals: typeof body.verified_referrals === 'number' ? body.verified_referrals : 0,
			pendingReferrals: typeof body.pending_referrals === 'number' ? body.pending_referrals : 0,
			rank: typeof body.rank === 'number' ? body.rank : null,
			rewardTokens: typeof body.reward_tokens === 'number' ? body.reward_tokens : 0,
			disqualified: Boolean(body.disqualified),
			totalParticipants: typeof body.total_participants === 'number' ? body.total_participants : 0,
			prizeTiers: Array.isArray(body.prize_tiers) && body.prize_tiers.length > 0 ? body.prize_tiers : DEFAULT_PRIZE_TIERS,
			leaderboard: Array.isArray(body.leaderboard) ? body.leaderboard : [],
		};
	}
	if (response.status === 404) {
		return { outcome: 'invalid' as VerifyOutcome, email: '', alreadyVerified: false, status, ...emptyReferral };
	}
	return { outcome: 'failed' as VerifyOutcome, email: '', alreadyVerified: false, status, ...emptyReferral };
};

export const actions: Actions = {
	saveName: async ({ request, fetch, params }) => {
		if (!TOKEN.test(params.token)) return fail(404, { saveError: true });
		const formData = await request.formData();
		const displayName = String(formData.get('display_name') ?? '').trim().slice(0, 32);
		const response = await fetch(apiUrl('/api/waitlist/profile'), {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ token: params.token, display_name: displayName }),
		}).catch(() => null);
		if (!response?.ok) return fail(502, { saveError: true, displayName });
		const body = (await response.json().catch(() => ({}))) as { display_name?: string };
		return { saved: true as const, displayName: typeof body.display_name === 'string' ? body.display_name : displayName };
	},
};
