import { describe, expect, it, vi } from 'vitest';
import type { Access } from '$lib/admin/access';
import { fakeBackend, fakeEvent, json, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const detail = {
	id: 'u1',
	email: 'ana@kopikita.id',
	created_at: '2026-06-01T08:00:00Z',
	is_platform_admin: false,
	display_name: 'Ana',
	username: 'ana',
	plan_name: 'Starter',
	custom_quota: false,
	monthly_tokens: 1_000_000,
	tokens_used: 120_000,
	tokens_all_time: 500_000,
	project_count: 2,
	permissions: [],
	memberships: [],
};

function event(options: { access: Access; search?: string; form?: Record<string, string>; answer?: (call: BackendCall) => Response }) {
	const api = fakeBackend(options.answer ?? ((call) => (call.url.endsWith('/api/admin/users/u1') ? json(detail) : json([]))));
	const base = fakeEvent({ url: `http://localhost/admin/people/u1${options.search ?? ''}`, params: { id: 'u1' }, form: options.form, fetch: api.fetch, locals: { accessToken: 't' } });
	return { api, event: { ...base, parent: async () => ({ access: options.access }) } as never };
}

const urls = (api: { calls: BackendCall[] }) => api.calls.map((call) => `${call.method} ${call.url.replace('http://api.test', '')}`);

describe('a person in the users view (no permission management)', () => {
	it('exposes no access or revoke actions', () => {
		expect('access' in actions).toBe(false);
		expect('revoke' in actions).toBe(false);
	});

	it('loads the person and orgs when caller has people write access', async () => {
		const viewer = event({ access: { people: 'view' } });
		const result = await load(viewer.event);
		expect(urls(viewer.api)).toEqual(['GET /api/admin/users/u1']);
		expect(result).toMatchObject({ title: 'ana@kopikita.id', person: { ok: true, data: detail }, orgs: null, subscription: null, plans: null });

		const editor = event({ access: { people: 'write', plans: 'write' } });
		await load(editor.event);
		expect(urls(editor.api).sort()).toEqual(['GET /api/admin/orgs', 'GET /api/admin/plans', 'GET /api/admin/users/u1', 'GET /api/admin/users/u1/subscription']);
	});

	it('supports profile, membership, subscription, and project actions', async () => {
		const profile = event({ access: { people: 'write' }, form: { display_name: 'Ana Lestari', username: 'ana_l' }, answer: () => json(detail) });
		expect(await actions.profile(profile.event)).toMatchObject({ action: 'profile', ok: true });
		expect(profile.api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/admin/users/u1/profile', body: { display_name: 'Ana Lestari', username: 'ana_l' } });

		const adding = event({ access: { people: 'write' }, form: { org_id: 'o1', role: 'admin' }, answer: () => json([]) });
		expect(await actions.addMembership(adding.event)).toMatchObject({ action: 'addMembership', ok: true });
		expect(adding.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/users/u1/memberships', body: { org_id: 'o1', role: 'admin' } });

		const removing = event({ access: { people: 'write' }, form: { org_id: 'o1' }, answer: () => json([]) });
		expect(await actions.removeMembership(removing.event)).toMatchObject({ action: 'removeMembership', ok: true });
		expect(removing.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/admin/users/u1/memberships/o1' });

		const sub = event({ access: { plans: 'write' }, form: { plan_id: 'p1', quota_override: '', override_until: '', note: '' }, answer: () => json({}) });
		expect(await actions.subscription(sub.event)).toMatchObject({ action: 'subscription', ok: true });

		const renaming = event({ access: { projects: 'write' }, form: { project_id: 'p1', name: 'Warung Kita', description: 'POS' }, answer: () => new Response(null, { status: 204 }) });
		expect(await actions.renameProject(renaming.event)).toMatchObject({ action: 'renameProject', ok: true });

		const deleting = event({ access: { projects: 'manage' }, form: { project_id: 'p1' }, answer: () => new Response(null, { status: 204 }) });
		expect(await actions.deleteProject(deleting.event)).toMatchObject({ action: 'deleteProject', ok: true });
	});

	it('loads user projects and storage tabs', async () => {
		const { api, event: req } = event({
			access: { people: 'view' },
			search: '?tab=storage&category=project&project=p1',
			answer: (call) => {
				if (call.url.includes('/storage')) return json({ backend: 's3', bucket: 'nomi', total_files: 1, total_bytes: 42, counts: { project: 1, asset: 0, design_artifact: 0 }, items: [] });
				if (call.url.endsWith('/projects')) return json({ projects: [] });
				return json(detail);
			},
		});
		const result = await load(req);
		expect(urls(api).sort()).toEqual([
			'GET /api/admin/users/u1',
			'GET /api/admin/users/u1/projects',
			'GET /api/admin/users/u1/storage?category=project&project_id=p1',
		]);
		expect(result).toMatchObject({ tab: 'storage', storageCategory: 'project', storageProjectId: 'p1' });
	});
});
