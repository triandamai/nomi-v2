export type Count = { key: string; count: number };
export type Day = { date: string; visitors: number; submits: number };

export type WaitlistSettings = { status: 'open' | 'closed'; closed_message: string; launch_date: string; updated_at: string };
export type BetaState = { beta: 'open' | 'closed'; staff_domains: string[]; changed_at: string };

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
};

export const RANGES = [7, 30, 90] as const;

export const ENTRY_STATUSES = ['waiting', 'emailed', 'joined', 'unsubscribed'] as const;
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

export type Campaign = {
	id: string;
	wave: number;
	subject: string;
	body: string;
	action_label: string;
	action_url: string;
	audience: Audience;
	status: 'draft' | 'sending' | 'sent';
	created_at: string;
	sent_at: string | null;
	queued: number;
	sent: number;
	failed: number;
	unsubscribed: number;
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
