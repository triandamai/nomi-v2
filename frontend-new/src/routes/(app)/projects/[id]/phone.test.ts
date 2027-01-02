import { describe, expect, it, vi } from 'vitest';
import type { DeployOverview, PublishRow } from '$lib/adapters/api';
import type { TreeEntry } from '$lib/projects/code';
import { failedPublish, failureOfPublish, phoneTree, publishMoments, publishPill, runningPublish, settledLive } from './phone';

// The phone workspace's own logic (Mobile Build contract): the publish pill per role, the failed
// publish's card (G3, G8), the publish that went live while it was open, and Code's tree.

const row = (patch: Partial<PublishRow>): PublishRow => ({
	id: 'p1',
	environment: 'production',
	status: 'succeeded',
	url: null,
	error: null,
	version: 1,
	rollback_of: null,
	rollback_of_version: null,
	can_roll_back: false,
	created_by: 'Mario',
	started_by_agent: null,
	created_at: '2026-11-18T08:18:00Z',
	finished_at: '2026-11-18T08:18:41Z',
	is_live: false,
	...patch,
});
const overview = (publishes: PublishRow[], patch: Partial<DeployOverview> = {}): DeployOverview => ({ available: true, role: 'admin', url: null, publishes, backend_setup: null, unpublished_changes: 0, ...patch });
const actions = { onpublish: vi.fn(), onask: vi.fn(), onopen: vi.fn(), asking: false };

describe('the publish pill', () => {
	it('follows the state for an admin: up to date, ready with the count, publishing with its time, failed with retry', () => {
		expect(publishPill({ state: 'idle' }, 'admin', false, actions)).toEqual({ kind: 'idle' });
		expect(publishPill({ state: 'ready', count: 3 }, 'admin', false, actions)).toMatchObject({ kind: 'ready', count: 3 });
		expect(publishPill({ state: 'publishing', elapsed: '0:24' }, 'admin', false, actions)).toEqual({ kind: 'publishing', elapsed: '0:24' });
		const failed = publishPill({ state: 'failed' }, 'admin', false, actions);
		expect(failed).toMatchObject({ kind: 'failed' });
		expect(failed.kind === 'failed' && failed.onretry).toBe(actions.onpublish);
		expect(publishPill({ state: 'off' }, 'admin', false, actions)).toEqual({ kind: 'none' });
	});

	it('gives a member Ask to publish where Publish would be, also without Shipyard, then Asked', () => {
		expect(publishPill({ state: 'ready', count: 2 }, 'member', false, actions)).toMatchObject({ kind: 'ask' });
		expect(publishPill({ state: 'failed' }, 'member', false, actions)).toMatchObject({ kind: 'ask' });
		expect(publishPill({ state: 'off' }, 'member', false, actions)).toMatchObject({ kind: 'ask' });
		expect(publishPill({ state: 'ready', count: 2 }, 'member', true, actions)).toMatchObject({ kind: 'asked' });
		expect(publishPill({ state: 'publishing', elapsed: '0:05' }, 'member', true, actions)).toMatchObject({ kind: 'publishing' });
		expect(publishPill({ state: 'idle' }, 'member', false, actions)).toEqual({ kind: 'idle' });
	});

	it('gives a viewer the state only (F1): nothing to press, nothing while changes wait', () => {
		expect(publishPill({ state: 'ready', count: 2 }, 'viewer', false, actions)).toEqual({ kind: 'none' });
		expect(publishPill({ state: 'failed' }, 'viewer', false, actions)).toEqual({ kind: 'failed' });
		expect(publishPill({ state: 'idle' }, 'viewer', false, actions)).toEqual({ kind: 'idle' });
		expect(publishPill({ state: 'off' }, 'viewer', false, actions)).toEqual({ kind: 'none' });
	});
});

describe('the publish going on, in the list of deployments', () => {
	it('is there from the moment Publish is pressed, also while the app’s backend is made first', () => {
		const before = [row({ id: 'p1', version: 1, is_live: true })];
		expect(runningPublish(overview(before, { backend_setup: { state: 'creating' } }), 2, '')).toEqual({ id: null, version: 2, elapsed: '' });
		expect(runningPublish(overview(before, { backend_setup: { state: 'preparing', started_at: '2026-11-18T08:45:00Z' } }), 2, '0:12')).toEqual({ id: null, version: 2, elapsed: '0:12' });
	});

	it('is the publish itself once it runs', () => {
		const running = row({ id: 'p2', version: 2, status: 'running', finished_at: null });
		expect(runningPublish(overview([running]), 3, '0:20')).toEqual({ id: 'p2', version: 2, elapsed: '0:20' });
	});

	it('says which step it is at when its host tells', () => {
		const running = row({ id: 'p2', version: 2, status: 'running', finished_at: null, step: 'build' });
		expect(runningPublish(overview([running]), 3, '0:20')).toEqual({ id: 'p2', version: 2, elapsed: '0:20', step: 'build' });
	});

	it('is nothing when none is going on, its backend couldn’t be made, or the overview hasn’t come', () => {
		expect(runningPublish(overview([row({})]), 2, '')).toBeNull();
		expect(runningPublish(overview([], { backend_setup: { state: 'failed' } }), 1, '')).toBeNull();
		expect(runningPublish(null, 1, '')).toBeNull();
	});
});

describe('a failed publish', () => {
	it('is the newest production publish, with the backend’s step, message and log, and the deploy still live', () => {
		const failed = row({ id: 'p2', version: 2, status: 'failed', error: 'build failed', created_at: '2026-11-18T08:45:00Z', finished_at: '2026-11-18T08:45:41Z', failure: { step: 'build', message: "Cannot find module './PickupSlots.svelte'", tail: ['vite v5', 'error'] } });
		const live = row({ id: 'p1', version: 1, is_live: true });
		expect(failedPublish(overview([failed, live]))).toEqual({ number: 2, step: 'build', message: "Cannot find module './PickupSlots.svelte'", tail: ['vite v5', 'error'], elapsed: '00:41', live: 1 });
	});

	it('keeps what the app printed when it didn’t start, after the log', () => {
		const failed = row({ status: 'failed', failure: { step: 'cloud_run_deploy', message: 'no', tail: ['Secret overlaps'], runtime_logs: ['Error: no DATABASE_URL'] } });
		expect(failedPublish(overview([failed]))?.tail).toEqual(['Secret overlaps', 'Error: no DATABASE_URL']);
	});

	it('says nothing is live when it was the first (G3), and falls back to the row’s error without a failure', () => {
		expect(failedPublish(overview([row({ status: 'failed', error: 'exit 1', failure: null })]))).toMatchObject({ number: 1, step: 'publish', message: 'exit 1', tail: [], live: null });
		// A publish with no finish time has no elapsed time to show (never "0:00"), and the pen's
		// meta reads "deploy #2 · build step · 00:41" (ALFZb): minutes in two digits.
		expect(failedPublish(overview([row({ status: 'failed', error: 'exit 1', failure: null, finished_at: null })]))?.elapsed).toBeNull();
	});

	it('is gone once a newer publish runs or succeeded', () => {
		expect(failedPublish(overview([row({ id: 'p3', version: 3, status: 'running' }), row({ id: 'p2', version: 2, status: 'failed' })]))).toBeNull();
		expect(failedPublish(overview([row({ id: 'p1', is_live: true })]))).toBeNull();
	});
});

describe('publishes in the chat', () => {
	const first = row({ id: 'p1', version: 1, status: 'failed', finished_at: '2026-11-18T08:18:41Z' });
	const second = row({ id: 'p2', version: 2, status: 'failed', finished_at: null, created_at: '2026-11-18T09:00:00Z' });

	it('places every failed production publish when it ended, and only the newest stands on its own', () => {
		expect(publishMoments(overview([second, first, row({ id: 'd1', status: 'failed', environment: 'dev' })]), null)).toEqual([
			{ id: 'p2', at: '2026-11-18T09:00:00Z', outcome: 'failed', alone: true },
			{ id: 'p1', at: '2026-11-18T08:18:41Z', outcome: 'failed', alone: false },
		]);
		expect(publishMoments(null, null)).toEqual([]);
	});

	it('keeps a failure in its place once a newer publish runs, and adds the one that just went live', () => {
		const live = row({ id: 'p3', version: 3, is_live: true, finished_at: '2026-11-18T10:00:00Z' });
		expect(publishMoments(overview([row({ id: 'p4', version: 4, status: 'running' }), first]), null)).toEqual([{ id: 'p1', at: '2026-11-18T08:18:41Z', outcome: 'failed', alone: false }]);
		expect(publishMoments(overview([live, first]), 'p3')[0]).toEqual({ id: 'p3', at: '2026-11-18T10:00:00Z', outcome: 'live', alone: true });
		expect(publishMoments(overview([live, first]), null)).toHaveLength(1);
	});

	it('says which failure it is, and whether it is still the last word', () => {
		const all = overview([second, first]);
		expect(failureOfPublish(all, 'p1')).toMatchObject({ number: 1, current: false });
		expect(failureOfPublish(all, 'p2')).toMatchObject({ number: 2, current: true });
		expect(failureOfPublish(all, 'gone')).toBeNull();
	});
});

describe('the publish that went live', () => {
	it('is the one that was running and has succeeded since', () => {
		const running = overview([row({ id: 'p2', status: 'running', version: 2 })]);
		const done = overview([row({ id: 'p2', status: 'succeeded', version: 2, is_live: true })]);
		expect(settledLive(running, done)).toBe('p2');
		expect(settledLive(done, done)).toBeNull();
		expect(settledLive(null, done)).toBeNull();
		expect(settledLive(running, overview([row({ id: 'p2', status: 'failed', version: 2 })]))).toBeNull();
	});
});

describe('Code’s tree on a phone', () => {
	const entries: TreeEntry[] = [
		{ name: 'src', depth: 0, kind: 'folder', path: 'src' },
		{ name: 'lib', depth: 1, kind: 'folder', path: 'src/lib' },
		{ name: 'menu.ts', depth: 2, kind: 'file', path: 'src/lib/menu.ts' },
		{ name: 'app.html', depth: 1, kind: 'file', path: 'src/app.html' },
		{ name: 'README.md', depth: 0, kind: 'text', path: 'README.md' },
	];

	it('shows the top level with what each folder holds, and opens folders in place', () => {
		expect(phoneTree(entries, [])).toEqual([
			{ kind: 'folder', path: 'src', label: 'src', meta: 'lib · app.html', open: false },
			{ kind: 'text', path: 'README.md', label: 'README.md', meta: undefined, open: false },
		]);
		expect(phoneTree(entries, ['src']).map((one) => one.label)).toEqual(['src', 'src/lib', 'src/app.html', 'README.md']);
		expect(phoneTree(entries, ['src', 'src/lib']).map((one) => one.label)).toEqual(['src', 'src/lib', 'src/lib/menu.ts', 'src/app.html', 'README.md']);
	});
});
