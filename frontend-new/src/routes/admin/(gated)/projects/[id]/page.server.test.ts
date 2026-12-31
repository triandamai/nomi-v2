import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

const PROJECT = { id: 'p1', org_id: 'o1', name: 'warung-kopi', owner_email: 'budi@kopi.test', workspace: 'Kopi', runtime: 'sandbox', created_at: '2026-12-01T00:00:00Z', sandbox_phase: 'running', sandbox_records: 2, open_issues: 1, issues: 3 };

function open(url: string, access: Record<string, string>) {
	const api = fakeBackend((call) =>
		call.url.includes('/api/admin/logs/') ? json({ entries: [], page: 1, more: false }) : call.url.endsWith('/issues') ? json({ project: { id: 'p1', name: 'warung-kopi' }, issues: [] }) : json(PROJECT),
	);
	const base = fakeEvent({ url, params: { id: 'p1' }, fetch: api.fetch, locals: { accessToken: 't' } });
	return { api, event: { ...base, parent: async () => ({ access }) } as never };
}

describe('one project in admin', () => {
	it('opens on its sandbox log, narrowed to the project', async () => {
		const { api, event } = open('http://localhost/admin/projects/p1', { projects: 'view', observability: 'view' });
		const loaded = await load(event);
		expect(loaded).toMatchObject({ title: 'warung-kopi', tab: 'sandbox', logs: true, project: { ok: true, data: { name: 'warung-kopi' } }, feed: { ok: true } });
		expect(api.calls.map((call) => call.url).sort()).toEqual(['http://api.test/api/admin/logs/sandboxes?project=p1', 'http://api.test/api/admin/projects/p1']);
	});

	it('keeps the search, problems and page on the crew log', async () => {
		const { api, event } = open('http://localhost/admin/projects/p1?tab=crew&query=roti&problems=true&page=2', { projects: 'view', observability: 'view' });
		const loaded = await load(event);
		expect(loaded).toMatchObject({ tab: 'crew', query: 'roti', problems: true });
		expect(api.calls.map((call) => call.url)).toContain('http://api.test/api/admin/logs/turns?q=roti&problems=true&page=2&project=p1');
	});

	it('shows the builds, deployments and issues on their own tabs', async () => {
		for (const [tab, path] of [
			['builds', '/api/admin/logs/builds?project=p1'],
			['deployments', '/api/admin/logs/deployments?project=p1'],
			['issues', '/api/admin/projects/p1/issues'],
		]) {
			const { api, event } = open(`http://localhost/admin/projects/p1?tab=${tab}`, { projects: 'view', observability: 'view' });
			expect(await load(event)).toMatchObject({ tab });
			expect(api.calls.map((call) => call.url)).toContain(`http://api.test${path}`);
		}
	});

	it('shows only the issues to someone who may not read the logs', async () => {
		const { api, event } = open('http://localhost/admin/projects/p1?tab=crew', { projects: 'view' });
		const loaded = await load(event);
		expect(loaded).toMatchObject({ tab: 'issues', logs: false, issues: { ok: true } });
		expect(api.calls.some((call) => call.url.includes('/logs/'))).toBe(false);
	});

	it('treats an unknown tab as the first one', async () => {
		const { event } = open('http://localhost/admin/projects/p1?tab=nope', { projects: 'view', observability: 'view' });
		expect(await load(event)).toMatchObject({ tab: 'sandbox' });
	});
});
