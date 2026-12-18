import { describe, expect, it } from 'vitest';
import { computeReferralQuest, DEFAULT_PRIZE_TIERS, formatLaunchTokens, normalizeRefCode, rewardTokensForRank, whatsappShareUrl, xShareUrl } from './referrals';

describe('waitlist referrals helpers', () => {
	it('normalizes valid referral codes and rejects malformed strings', () => {
		expect(normalizeRefCode('  ab34cd56 ')).toBe('AB34CD56');
		expect(normalizeRefCode('bad-code!')).toBe('');
		expect(normalizeRefCode('ab')).toBe('');
		expect(normalizeRefCode(null)).toBe('');
	});

	it('formats launch token prize tiers cleanly in EN and ID', () => {
		expect(formatLaunchTokens(100_000_000, 'en')).toBe('100M tokens');
		expect(formatLaunchTokens(50_000_000, 'en')).toBe('50M tokens');
		expect(formatLaunchTokens(10_000_000, 'en')).toBe('10M tokens');
		expect(formatLaunchTokens(2_000_000, 'en')).toBe('2M tokens');
		expect(formatLaunchTokens(100_000_000, 'id')).toBe('100 juta token');
		expect(formatLaunchTokens(2_000_000, 'id')).toBe('2 juta token');
		expect(formatLaunchTokens(0, 'en')).toBe('—');
		expect(DEFAULT_PRIZE_TIERS).toHaveLength(4);
	});

	it('builds safe share URLs for WhatsApp and X', () => {
		expect(whatsappShareUrl('https://nomi.build/?ref=ABCD1234', 'Join Nomi')).toBe(
			'https://wa.me/?text=Join%20Nomi%20https%3A%2F%2Fnomi.build%2F%3Fref%3DABCD1234',
		);
		expect(xShareUrl('https://nomi.build/?ref=ABCD1234', 'Join Nomi')).toBe(
			'https://x.com/intent/tweet?text=Join%20Nomi&url=https%3A%2F%2Fnomi.build%2F%3Fref%3DABCD1234',
		);
	});

	it('computes Crew Quest milestones and next-rank coaching accurately', () => {
		const board = [
			{ rank: 1, display_name: 'Alice W.', verified_referrals: 12, reward_tokens: 100_000_000, is_you: false },
			{ rank: 2, display_name: 'Citra L.', verified_referrals: 9, reward_tokens: 50_000_000, is_you: false },
			{ rank: 3, display_name: 'Doni P.', verified_referrals: 6, reward_tokens: 10_000_000, is_you: false },
		];
		const leader = computeReferralQuest({ verifiedReferrals: 12, rank: 1, disqualified: false, leaderboard: board });
		expect(leader.unlockedCount).toBe(4);
		expect(leader.progressPct).toBe(100);
		expect(leader.coach).toEqual({ kind: 'leading', leadBy: 3, tokens: 100_000_000 });

		const chasing = computeReferralQuest({ verifiedReferrals: 6, rank: 3, disqualified: false, leaderboard: board });
		expect(chasing.coach).toEqual({ kind: 'chase', needed: 4, targetRank: 2, targetName: 'Citra L.', tokens: 50_000_000 });

		const fresh = computeReferralQuest({ verifiedReferrals: 0, rank: null, disqualified: false, leaderboard: [] });
		expect(fresh.unlockedCount).toBe(1);
		expect(fresh.coach).toEqual({ kind: 'claim_open', targetRank: 1, tokens: 100_000_000 });
		expect(rewardTokensForRank(4)).toBe(2_000_000);
	});
});
