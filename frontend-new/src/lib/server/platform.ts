import { apiFetch, apiUrl, type ApiEvent } from './api';
import { cachedPublic, withTimeout } from './publicCache';

export type BetaStory = { apps_built: number; builders: number; chats: number };

export type PlatformStatus = {
	open: boolean;
	closedMessage: string;
	launchDate: string;
	heroAssetUrl: string;
	beta: 'open' | 'closed';
};

export type Access = { beta: 'open' | 'closed'; blocked: boolean; playground: boolean; launchDate: string; story: BetaStory | null; community: string | null };

export const LAUNCH_DATE = '2027-02-07';

type StatusBody = { open: boolean; closed_message: string; launch_date: string; hero_asset_url?: string; beta: 'open' | 'closed' };

const OPEN_STATUS: PlatformStatus = { open: true, closedMessage: '', launchDate: LAUNCH_DATE, heroAssetUrl: '', beta: 'open' };
const STATUS_TTL_MS = 5_000;
const STATUS_TIMEOUT_MS = 800;

export async function getPlatformStatus(fetchFn: typeof fetch, options?: { fresh?: boolean }): Promise<PlatformStatus> {
	return cachedPublic<PlatformStatus>({ key: 'platform-status', ttlMs: STATUS_TTL_MS, fallback: OPEN_STATUS, fresh: options?.fresh }, async () => {
		const response = await fetchFn(apiUrl('/api/waitlist/status'), withTimeout(undefined, STATUS_TIMEOUT_MS));
		if (!response.ok) return { ok: false };
		const body = (await response.json()) as StatusBody;
		return {
			ok: true,
			value: {
				open: body.open,
				closedMessage: body.closed_message,
				launchDate: body.launch_date,
				heroAssetUrl: body.hero_asset_url ?? '',
				beta: body.beta,
			},
		};
	});
}

export async function getAccess(event: ApiEvent): Promise<Access | null> {
	const locals = event.locals as App.Locals | undefined;
	if (locals?.access) return locals.access;
	const pending = (async (): Promise<Access | null> => {
		try {
			const response = await apiFetch(event, '/api/platform/access', undefined, { signedOut: 'return' });
			if (!response.ok) return null;
			const body = (await response.json()) as { beta: 'open' | 'closed'; blocked: boolean; playground?: boolean; launch_date: string; story: BetaStory | null; community?: string | null };
			return { beta: body.beta, blocked: body.blocked, playground: body.playground ?? false, launchDate: body.launch_date, story: body.story, community: body.community ?? null };
		} catch {
			return null;
		}
	})();
	if (locals) locals.access = pending;
	return pending;
}
