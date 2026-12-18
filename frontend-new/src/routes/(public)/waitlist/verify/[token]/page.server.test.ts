import { describe, expect, it } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

const { actions, load } = await import('./+page.server');

const TOKEN = 'a'.repeat(64);

describe('waitlist verification and referral hub', () => {
	it('returns referral code, stats, prize tiers, and leaderboard on valid verification', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/waitlist/verify')) {
				return json({
					email: 'alice@kopisenja.id',
					status: 'waiting',
					already_verified: false,
					referral_code: 'ALICE123',
					display_name: 'Alice W.',
					verified_referrals: 4,
					pending_referrals: 2,
					rank: 1,
					reward_tokens: 100_000_000,
					disqualified: false,
					total_participants: 42,
					prize_tiers: [
						{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
						{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
						{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
						{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
					],
					leaderboard: [{ rank: 1, display_name: 'Alice W.', verified_referrals: 4, reward_tokens: 100_000_000, is_you: true }],
				});
			}
			return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' });
		});
		const result = await load({ ...fakeEvent({ url: `http://localhost/waitlist/verify/${TOKEN}`, fetch: backend.fetch }), params: { token: TOKEN } } as never);
		expect(result).toMatchObject({
			outcome: 'verified',
			email: 'alice@kopisenja.id',
			referralCode: 'ALICE123',
			referralUrl: 'http://localhost/?ref=ALICE123',
			displayName: 'Alice W.',
			verifiedReferrals: 4,
			pendingReferrals: 2,
			rank: 1,
			rewardTokens: 100_000_000,
			totalParticipants: 42,
		});
	});

	it('updates the leaderboard display name via saveName action', async () => {
		const backend = fakeBackend(() => json({ display_name: 'Warung Alice' }));
		const event = {
			...fakeEvent({ url: `http://localhost/waitlist/verify/${TOKEN}?/saveName`, form: { display_name: 'Warung Alice' }, fetch: backend.fetch }),
			params: { token: TOKEN },
		};
		const result = await actions.saveName(event as never);
		expect(result).toEqual({ saved: true, displayName: 'Warung Alice' });
		expect(backend.calls[0].method).toBe('PATCH');
		expect(backend.calls[0].url).toMatch(/\/api\/waitlist\/profile$/);
		expect(backend.calls[0].body).toEqual({ token: TOKEN, display_name: 'Warung Alice' });
	});

	it('marks malformed tokens invalid without calling the backend', async () => {
		const backend = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' }));
		const result = await load({ ...fakeEvent({ url: 'http://localhost/waitlist/verify/short', fetch: backend.fetch }), params: { token: 'short' } } as never);
		expect(result).toMatchObject({ outcome: 'invalid', referralCode: '' });
	});
});
