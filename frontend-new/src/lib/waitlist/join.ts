export type JoinProblem = 'email_invalid' | 'email_disposable' | 'email_domain_invalid' | 'captcha_failed' | 'closed' | 'rate_limited' | 'failed';

export const JOINED_COOKIE = 'nm_wl_joined';

export type Joined = { email: string; building: string };

export const joinedCookie = (joined: Joined) => JSON.stringify(joined);

export function readJoined(raw: string | undefined): Joined | null {
	if (!raw) return null;
	try {
		const value = JSON.parse(raw) as Partial<Joined>;
		if (typeof value.email !== 'string' || !value.email.includes('@')) return null;
		return { email: value.email.slice(0, 254), building: typeof value.building === 'string' ? value.building.slice(0, 280) : '' };
	} catch {
		return null;
	}
}
