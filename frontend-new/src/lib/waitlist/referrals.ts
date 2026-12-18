export type PrizeTier = {
	rank_from: number;
	rank_to: number;
	tokens: number;
};

export type PublicLeaderboardEntry = {
	rank: number;
	display_name: string;
	verified_referrals: number;
	reward_tokens: number;
	is_you: boolean;
};

export type VerifiedReferralPayload = {
	email: string;
	status: string;
	already_verified: boolean;
	referral_code: string;
	display_name: string;
	verified_referrals: number;
	pending_referrals: number;
	rank: number | null;
	reward_tokens: number;
	disqualified: boolean;
	total_participants: number;
	prize_tiers: PrizeTier[];
	leaderboard: PublicLeaderboardEntry[];
};

export type ReferrerInfo = {
	code: string;
	displayName: string;
};

export const REF_CODE_PATTERN = /^[A-Z0-9]{4,24}$/;

export const DEFAULT_PRIZE_TIERS: PrizeTier[] = [
	{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
	{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
	{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
	{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
];

export function normalizeRefCode(raw: string | null | undefined): string {
	const cleaned = (raw ?? '').trim().toUpperCase().slice(0, 24);
	return REF_CODE_PATTERN.test(cleaned) ? cleaned : '';
}

export function formatLaunchTokens(tokens: number, locale: string): string {
	if (!Number.isFinite(tokens) || tokens <= 0) return '—';
	if (tokens >= 1_000_000) {
		const millions = tokens / 1_000_000;
		const formatted = Number.isInteger(millions) ? String(millions) : millions.toFixed(1);
		return locale === 'en' ? `${formatted}M tokens` : `${formatted} juta token`;
	}
	const tag = locale === 'en' ? 'en-GB' : 'id-ID';
	return locale === 'en' ? `${tokens.toLocaleString(tag)} tokens` : `${tokens.toLocaleString(tag)} token`;
}

export function whatsappShareUrl(referralUrl: string, text: string): string {
	return `https://wa.me/?text=${encodeURIComponent(`${text} ${referralUrl}`.trim())}`;
}

export function xShareUrl(referralUrl: string, text: string): string {
	return `https://x.com/intent/tweet?text=${encodeURIComponent(text)}&url=${encodeURIComponent(referralUrl)}`;
}

export function rewardTokensForRank(rank: number): number {
	if (rank === 1) return 100_000_000;
	if (rank === 2) return 50_000_000;
	if (rank === 3) return 10_000_000;
	if (rank >= 4 && rank <= 10) return 2_000_000;
	return 0;
}

export type QuestMilestoneId = 'confirmed' | 'first_invite' | 'top10' | 'podium';

export type QuestMilestone = {
	id: QuestMilestoneId;
	agent: 'nomi' | 'kala' | 'dana' | 'koda';
	unlocked: boolean;
};

export type QuestCoach =
	| { kind: 'disqualified' }
	| { kind: 'leading'; leadBy: number; tokens: number }
	| { kind: 'solo_first'; tokens: number }
	| { kind: 'chase'; needed: number; targetRank: number; targetName: string; tokens: number }
	| { kind: 'claim_open'; targetRank: number; tokens: number }
	| { kind: 'enter_top10'; needed: number; tokens: number };

export type ReferralQuest = {
	milestones: QuestMilestone[];
	unlockedCount: number;
	progressPct: number;
	coach: QuestCoach;
};

export function computeReferralQuest(input: {
	verifiedReferrals: number;
	rank: number | null;
	disqualified: boolean;
	leaderboard: PublicLeaderboardEntry[];
}): ReferralQuest {
	const { verifiedReferrals, rank, disqualified, leaderboard } = input;
	const inTop10 = !disqualified && rank !== null && rank <= 10;
	const onPodium = !disqualified && rank !== null && rank <= 3;

	const milestones: QuestMilestone[] = [
		{ id: 'confirmed', agent: 'nomi', unlocked: true },
		{ id: 'first_invite', agent: 'kala', unlocked: !disqualified && verifiedReferrals >= 1 },
		{ id: 'top10', agent: 'dana', unlocked: inTop10 },
		{ id: 'podium', agent: 'koda', unlocked: onPodium },
	];
	const unlockedCount = milestones.filter((step) => step.unlocked).length;
	const progressPct = Math.round(((unlockedCount - 1) / (milestones.length - 1)) * 100);

	if (disqualified) {
		return { milestones, unlockedCount, progressPct, coach: { kind: 'disqualified' } };
	}
	if (rank === 1) {
		const second = leaderboard.find((row) => row.rank === 2);
		if (second) {
			return {
				milestones,
				unlockedCount,
				progressPct,
				coach: { kind: 'leading', leadBy: Math.max(0, verifiedReferrals - second.verified_referrals), tokens: 100_000_000 },
			};
		}
		return { milestones, unlockedCount, progressPct, coach: { kind: 'solo_first', tokens: 100_000_000 } };
	}
	if (rank !== null && rank > 1 && rank <= 10) {
		const ahead = leaderboard.find((row) => row.rank === rank - 1);
		if (ahead) {
			return {
				milestones,
				unlockedCount,
				progressPct,
				coach: {
					kind: 'chase',
					needed: Math.max(1, ahead.verified_referrals - verifiedReferrals + 1),
					targetRank: ahead.rank,
					targetName: ahead.display_name,
					tokens: ahead.reward_tokens || rewardTokensForRank(ahead.rank),
				},
			};
		}
	}
	if (leaderboard.length < 10) {
		const openRank = leaderboard.length + 1;
		return {
			milestones,
			unlockedCount,
			progressPct,
			coach: { kind: 'claim_open', targetRank: openRank, tokens: rewardTokensForRank(openRank) },
		};
	}
	const tenth = leaderboard[9];
	return {
		milestones,
		unlockedCount,
		progressPct,
		coach: { kind: 'enter_top10', needed: Math.max(1, tenth.verified_referrals - verifiedReferrals + 1), tokens: 2_000_000 },
	};
}
