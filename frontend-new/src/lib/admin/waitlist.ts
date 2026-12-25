export type Count = { key: string; count: number };
export type Day = { date: string; visitors: number; submits: number };

export type WaitlistSettings = { status: 'open' | 'closed'; closed_message: string; launch_date: string; hero_asset_url?: string; updated_at: string };
export type BetaState = { beta: 'open' | 'closed'; staff_domains: string[]; changed_at: string };

export type SourceRow = { key: string; visits: number; signups: number };
export type Period = { visitors: number; submits: number; verified: number; campaign: number };
export type Funnel = { visitors: number; manifesto_clicks: number; submitted: number; verified: number; joined: number };

export type Summary = {
	from: string;
	to: string;
	total: number;
	by_status: Count[];
	by_source: Count[];
	by_business_type: Count[];
	by_locale: Count[];
	by_utm_source: Count[];
	visitors: number;
	submits: number;
	conversion: number;
	playground_clicks: number;
	days: Day[];
	settings: WaitlistSettings;
	beta: BetaState;
	verified?: number;
	campaign?: number;
	pending?: number;
	previous?: Period;
	funnel?: Funnel;
	landing_pages?: SourceRow[];
	referrers?: SourceRow[];
	utm_sources?: SourceRow[];
	utm_mediums?: SourceRow[];
	utm_campaigns?: SourceRow[];
	period_business_types?: Count[];
};

export type Insights = Required<Summary> & { detailed: boolean };

export function insightsOf(s: Summary): Insights {
	return {
		...s,
		verified: s.verified ?? 0,
		campaign: s.campaign ?? 0,
		pending: s.pending ?? 0,
		previous: s.previous ?? { visitors: 0, submits: 0, verified: 0, campaign: 0 },
		funnel: s.funnel ?? { visitors: s.visitors, manifesto_clicks: 0, submitted: s.submits, verified: 0, joined: 0 },
		landing_pages: s.landing_pages ?? [],
		referrers: s.referrers ?? [],
		utm_sources: s.utm_sources ?? [],
		utm_mediums: s.utm_mediums ?? [],
		utm_campaigns: s.utm_campaigns ?? [],
		period_business_types: s.period_business_types ?? [],
		detailed: s.previous !== undefined,
	};
}

export const ratio = (part: number, whole: number) => (whole > 0 ? part / whole : 0);

export type Change = { direction: 'up' | 'down' | 'same' | 'new'; percent: number };

export function change(current: number, previous: number): Change {
	if (previous === 0) return current > 0 ? { direction: 'new', percent: 0 } : { direction: 'same', percent: 0 };
	const percent = Math.round((Math.abs(current - previous) / previous) * 100);
	if (percent === 0) return { direction: 'same', percent: 0 };
	return { direction: current > previous ? 'up' : 'down', percent };
}

export function weekly(days: Day[]): Day[] {
	const weeks: Day[] = [];
	days.forEach((day, index) => {
		if (index % 7 === 0) weeks.push({ date: day.date, visitors: 0, submits: 0 });
		const week = weeks[weeks.length - 1];
		week.visitors += day.visitors;
		week.submits += day.submits;
	});
	return weeks;
}

export const RANGES = [7, 28, 90, 365] as const;
export const DEFAULT_RANGE = 28;
export const VISITS_KEPT_DAYS = 90;

export const ENTRY_STATUSES = ['pending', 'waiting', 'emailed', 'joined', 'unsubscribed'] as const;
export const SOURCES = ['form', 'beta'] as const;
export const BUSINESS_TYPES = ['umkm', 'small_business', 'company', 'freelancer', 'other'] as const;

export type Entry = {
	id: string;
	email: string;
	name: string;
	business_name: string;
	business_type: (typeof BUSINESS_TYPES)[number];
	building: string;
	locale: string;
	source: (typeof SOURCES)[number];
	priority: boolean;
	status: (typeof ENTRY_STATUSES)[number];
	utm_source: string;
	utm_campaign: string;
	referrer_host: string;
	created_at: string;
	last_emailed_at: string | null;
};

export type EntryPage = { entries: Entry[]; total: number; page: number; per_page: number };

export type Audience = { q?: string; status?: string; source?: string; business_type?: string; limit?: number };

export type CampaignSender = 'nomi' | 'ceo';

export type Campaign = {
	id: string;
	wave: number;
	subject: string;
	body: string;
	action_label: string;
	action_url: string;
	sender?: CampaignSender;
	audience: Audience;
	opens_nomi: boolean;
	status: 'draft' | 'sending' | 'sent';
	created_at: string;
	sent_at: string | null;
	queued: number;
	sent: number;
	failed: number;
	unsubscribed: number;
};

export type AdminReferralSummary = {
	total_referrers: number;
	total_referred_signups: number;
	verified_referred_signups: number;
	pending_referred_signups: number;
	referral_share_pct: number;
	total_prize_pool_tokens: number;
};

export type AdminReferralEntry = {
	id: string;
	rank: number | null;
	email: string;
	name: string;
	display_name: string;
	referral_code: string;
	verified_referrals: number;
	pending_referrals: number;
	same_ip_flagged_count: number;
	reward_tokens: number;
	disqualified: boolean;
	disqualified_reason: string;
	created_at: string;
	last_referral_at: string | null;
};

export type AdminReferralsReport = {
	summary: AdminReferralSummary;
	prize_tiers: { rank_from: number; rank_to: number; tokens: number }[];
	entries: AdminReferralEntry[];
};

export type BetaAdmin = BetaState & { beta_users: number; already_on_list: number; staff: number };

export const countOf = (counts: Count[], key: string) => counts.find((each) => each.key === key)?.count ?? 0;

const pick = (value: string, allowed: readonly string[]) => (allowed.includes(value) ? value : undefined);

export function audienceFrom(params: { get(name: string): unknown }): Audience {
	const read = (name: string) => {
		const value = params.get(name);
		return typeof value === 'string' ? value.trim() : '';
	};
	const limit = Number(read('limit'));
	return {
		q: read('q') || undefined,
		status: pick(read('status'), ENTRY_STATUSES),
		source: pick(read('source'), SOURCES),
		business_type: pick(read('business_type'), BUSINESS_TYPES),
		limit: Number.isInteger(limit) && limit > 0 ? limit : undefined,
	};
}

export function audienceQuery(audience: Audience): string {
	const params = new URLSearchParams();
	for (const [key, value] of Object.entries(audience)) if (value !== undefined && value !== '') params.set(key, String(value));
	return params.toString();
}
