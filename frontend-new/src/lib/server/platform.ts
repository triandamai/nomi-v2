import { apiFetch, apiUrl, type ApiEvent } from './api';

export type BetaStory = { apps_built: number; builders: number; chats: number };

export type PlatformStatus = {
	open: boolean;
	closedMessage: string;
	launchDate: string;
	beta: 'open' | 'closed';
};

export type Access = { beta: 'open' | 'closed'; blocked: boolean; launchDate: string; story: BetaStory | null };

export const LAUNCH_DATE = '2027-02-07';

type StatusBody = { open: boolean; closed_message: string; launch_date: string; beta: 'open' | 'closed' };

const OPEN_STATUS: PlatformStatus = { open: true, closedMessage: '', launchDate: LAUNCH_DATE, beta: 'open' };

export async function getPlatformStatus(fetchFn: typeof fetch): Promise<PlatformStatus> {
	try {
		const response = await fetchFn(apiUrl('/api/waitlist/status'));
		if (!response.ok) return OPEN_STATUS;
		const body = (await response.json()) as StatusBody;
		return { open: body.open, closedMessage: body.closed_message, launchDate: body.launch_date, beta: body.beta };
	} catch {
		return OPEN_STATUS;
	}
}

export async function getAccess(event: ApiEvent): Promise<Access | null> {
	try {
		const response = await apiFetch(event, '/api/platform/access', undefined, { signedOut: 'return' });
		if (!response.ok) return null;
		const body = (await response.json()) as { beta: 'open' | 'closed'; blocked: boolean; launch_date: string; story: BetaStory | null };
		return { beta: body.beta, blocked: body.blocked, launchDate: body.launch_date, story: body.story };
	} catch {
		return null;
	}
}
