import type { DeployOverview, PublishRow } from '$lib/adapters/api';
import type { Moment } from '$lib/chat/thread';
import type { PublishState } from '$lib/projects/deploy';
import type { TreeEntry } from '$lib/projects/code';

export type PhonePill =
	| { kind: 'none' }
	| { kind: 'loading' }
	| { kind: 'idle' }
	| { kind: 'ready'; count: number; onpublish: () => void }
	| { kind: 'publishing'; elapsed: string }
	| { kind: 'failed'; onretry?: () => void }
	| { kind: 'ask'; busy?: boolean; onask: () => void }
	| { kind: 'asked'; onopen: () => void };

export type PhoneSheet =
	| 'tools'
	| 'publish'
	| 'mine'
	| 'deployments'
	| 'issues'
	| 'usage'
	| 'domain'
	| 'branding'
	| 'seo'
	| 'media'
	| 'email'
	| 'showcase'
	| 'analytics'
	| 'roadmap'
	| 'personalize'
	| 'skills'
	| 'memory'
	| 'database'
	| 'hosting'
	| 'settings'
	| 'visibility'
	| 'people'
	| 'access'
	| 'invite'
	| 'environment'
	| 'transfer'
	| 'takedown'
	| 'delete'
	| 'share'
	| 'export'
	| 'github'
	| 'presence';

type PillActions = { onpublish: () => void; onask: () => void; onopen: () => void; asking: boolean };

/**
 * The pill by the deploy overview's state and the person's role: an admin publishes and retries; a
 * member asks (also where this Nomi can't publish, so the admins still hear), then waits on their
 * request; a viewer sees the state and nothing to press (the backend refuses them a publish, F1).
 */
export function publishPill(button: PublishState, role: string | null, asked: boolean, actions: PillActions): PhonePill {
	if (button.state === 'publishing') return { kind: 'publishing', elapsed: button.elapsed };
	if (button.state === 'idle') return { kind: 'idle' };
	if (role === 'viewer') return button.state === 'failed' ? { kind: 'failed' } : { kind: 'none' };
	if (role === 'member') return asked ? { kind: 'asked', onopen: actions.onopen } : { kind: 'ask', busy: actions.asking, onask: actions.onask };
	if (button.state === 'ready') return { kind: 'ready', count: button.count, onpublish: actions.onpublish };
	if (button.state === 'failed') return { kind: 'failed', onretry: actions.onpublish };
	return { kind: 'none' };
}

export type RunningPublish = { id: string | null; version: number; elapsed: string; step?: string };

/**
 * The production publish going on. While the app's backend is made or its data updated first, the
 * publish has no row, so no id to stop it by, and it's the next version.
 */
export function runningPublish(overview: DeployOverview | null, next: number, elapsed: string): RunningPublish | null {
	const row = overview?.publishes.find((one) => one.environment === 'production' && one.status === 'running');
	if (row) return { id: row.id, version: row.version, elapsed, ...(row.step && { step: row.step }) };
	const setup = overview?.backend_setup;
	return setup && setup.state !== 'failed' ? { id: null, version: next, elapsed } : null;
}

export type FailedPublish = { number: number; step: string; message: string; tail: string[]; elapsed: string | null; live: number | null };

// How long the publish ran, as the pen writes it ("00:41", ALFZb); null without a finish time, so
// the card never claims "0:00".
const elapsed = (from: string, to: string | null) => {
	if (!to) return null;
	const seconds = Math.max(0, Math.round((Date.parse(to) - Date.parse(from)) / 1000));
	return `${String(Math.floor(seconds / 60)).padStart(2, '0')}:${String(seconds % 60).padStart(2, '0')}`;
};

/**
 * The newest production publish when it failed: where it stopped and what it said (the backend's
 * `failure`, else the row's error), its log's last lines, and the deploy still live (null when
 * nothing is: the first publish failed, G3). `_timeZone` is kept for the card's times later.
 */
export function failedPublish(overview: DeployOverview, _timeZone?: string): FailedPublish | null {
	const newest = productionOf(overview)[0];
	return newest?.status === 'failed' ? describeFailure(newest, productionOf(overview)) : null;
}

const productionOf = (overview: DeployOverview | null) => (overview?.publishes ?? []).filter((one) => one.environment === 'production');

function describeFailure(row: PublishRow, production: PublishRow[]): FailedPublish {
	const live = production.find((one) => one.is_live);
	const failure = row.failure ?? null;
	return {
		number: row.version,
		step: failure?.step || 'publish',
		message: failure?.message || row.error || '',
		tail: [...(failure?.tail ?? []), ...(failure?.runtime_logs ?? [])],
		elapsed: elapsed(row.created_at, row.finished_at),
		live: live?.version ?? null,
	};
}

/** One failed publish by its id; `current` while no newer publish has started. */
export function failureOfPublish(overview: DeployOverview | null, id: string): (FailedPublish & { current: boolean }) | null {
	const production = productionOf(overview);
	const at = production.findIndex((one) => one.id === id && one.status === 'failed');
	return at < 0 ? null : { ...describeFailure(production[at], production), current: at === 0 };
}

/** The publishes the chat draws where they ended: every failure, and the one that just went live. */
export function publishMoments(overview: DeployOverview | null, wentLive: string | null): Moment[] {
	return productionOf(overview).flatMap((one, index): Moment[] => {
		const at = one.finished_at ?? one.created_at;
		if (one.status === 'failed') return [{ id: one.id, at, outcome: 'failed', alone: index === 0 }];
		return one.id === wentLive && one.is_live ? [{ id: one.id, at, outcome: 'live', alone: true }] : [];
	});
}

/** The publish that was running before and is live now: it went live while the workspace was open. */
export function settledLive(before: DeployOverview | null, after: DeployOverview | null): string | null {
	const running = before?.publishes.find((one) => one.status === 'running');
	if (!running || !after) return null;
	const now = after.publishes.find((one) => one.id === running.id);
	return now?.status === 'succeeded' ? now.id : null;
}

export type PhoneTreeRow = { kind: TreeEntry['kind']; path: string; label: string; meta: string | undefined; open: boolean };

/**
 * Code's tree as phone rows: the top level, and inside each folder that's open, its entries (named
 * by their path from the top, since a phone row has no room to indent). A folder says what it holds.
 */
export function phoneTree(entries: TreeEntry[], open: string[]): PhoneTreeRow[] {
	const shown = (entry: TreeEntry) => {
		const parts = entry.path.split('/');
		return parts.slice(0, -1).every((_, at) => open.includes(parts.slice(0, at + 1).join('/')));
	};
	return entries.filter(shown).map((entry) => {
		const children = entries.filter((one) => one.depth === entry.depth + 1 && one.path.startsWith(`${entry.path}/`));
		return {
			kind: entry.kind,
			path: entry.path,
			label: entry.path,
			meta: entry.kind === 'folder' ? children.map((one) => one.name).join(' · ') : undefined,
			open: entry.kind === 'folder' && open.includes(entry.path),
		};
	});
}
