import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

const run = async (url: string, answer = json({ organizations: [], total: 0 })) => {
	const api = fakeBackend(() => answer.clone());
	const result = await load(fakeEvent({ url, fetch: api.fetch, locals: { accessToken: 't' } }) as never);
	return { calls: api.calls.map((call) => call.url), result };
};

describe('admin organizations', () => {
	it('loads organizations with paging, search, and kind filter', async () => {
		expect((await run('http://localhost/admin/organizations')).calls).toEqual(['http://api.test/api/admin/organizations?page=1&page_size=20']);
		expect((await run('http://localhost/admin/organizations?query=%20acme%20&kind=team&page=2')).calls).toEqual(['http://api.test/api/admin/organizations?page=2&page_size=20&query=acme&kind=team']);
		expect((await run('http://localhost/admin/organizations?kind=personal')).calls).toEqual(['http://api.test/api/admin/organizations?page=1&page_size=20&kind=personal']);
		expect((await run('http://localhost/admin/organizations?kind=bogus&page=-5')).calls).toEqual(['http://api.test/api/admin/organizations?page=1&page_size=20']);
	});

	it('returns loaded organizations and normalized filters', async () => {
		const { result } = await run('http://localhost/admin/organizations?kind=team&query=acme&page=2', json({ organizations: [{ id: 'o1', name: 'Acme' }], total: 21 }));
		expect(result).toEqual({ list: { ok: true, data: { organizations: [{ id: 'o1', name: 'Acme' }], total: 21 } }, query: 'acme', kind: 'team', page: 2, pageSize: 20 });
	});

	it('shows the no-access page when the backend refuses the area', async () => {
		await expect(run('http://localhost/admin/organizations', json({ error: 'forbidden' }, 403))).rejects.toMatchObject({ status: 403 });
	});
});
