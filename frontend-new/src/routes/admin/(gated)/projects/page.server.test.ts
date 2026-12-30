import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

describe('admin projects', () => {
	it('lists every project, searched by name or owner', async () => {
		const api = fakeBackend(() => json({ projects: [{ id: 'p1', name: 'warung-kopi-menu' }] }));
		const loaded = await load(fakeEvent({ url: 'http://localhost/admin/projects?query=kopi', fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(loaded).toEqual({ query: 'kopi', projects: { ok: true, data: [{ id: 'p1', name: 'warung-kopi-menu' }] } });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/projects?q=kopi');
	});

	it('says why the list failed', async () => {
		const api = fakeBackend(() => new Response('database down', { status: 500 }));
		expect(await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never)).toMatchObject({ projects: { ok: false, problem: { status: 500 } } });
	});

	it('filters projects by organization when org is in the address', async () => {
		const api = fakeBackend(() => json({ projects: [{ id: 'p2', org_id: 'o1', name: 'kopi-pos' }] }));
		const loaded = await load(fakeEvent({ url: 'http://localhost/admin/projects?org=o1&query=kopi', fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(loaded).toMatchObject({ query: 'kopi', org: 'o1', projects: { ok: true, data: [{ id: 'p2', org_id: 'o1', name: 'kopi-pos' }] } });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/projects?q=kopi&org=o1');
	});

	it('transfers a project to another organization and refuses empty fields', async () => {
		const missingProject = fakeBackend(() => json({}));
		expect(await actions.transfer(fakeEvent({ form: { project_id: '', target_org_id: 'o2' }, fetch: missingProject.fetch, locals: { accessToken: 't' } }) as never)).toMatchObject({ status: 400 });
		expect(missingProject.calls).toEqual([]);

		const missingOrg = fakeBackend(() => json({}));
		expect(await actions.transfer(fakeEvent({ form: { project_id: 'p1', target_org_id: '' }, fetch: missingOrg.fetch, locals: { accessToken: 't' } }) as never)).toMatchObject({ status: 400 });
		expect(missingOrg.calls).toEqual([]);

		const ok = fakeBackend(() => json({ project_id: 'p1', org_id: 'o2', workspace: 'Org Two', owner_id: 'u2' }));
		const result = await actions.transfer(fakeEvent({ form: { project_id: 'p1', target_org_id: 'o2' }, fetch: ok.fetch, locals: { accessToken: 't' } }) as never);
		expect(result).toMatchObject({ action: 'transfer', ok: true });
		expect(ok.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/projects/p1/transfer', body: { target_org_id: 'o2' } });
	});
});
