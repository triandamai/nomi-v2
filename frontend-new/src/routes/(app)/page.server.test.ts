import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

describe('Home page server load and remix action', () => {
	it('streams projects, models, and community showcase apps in parallel', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/projects')) return json({ org_id: 'org-1', new_build_order: 'build_first', projects: [{ id: 'p1', name: 'Kopi POS', status: 'ready', updated_at: '2026-12-10T00:00:00Z' }] });
			if (call.url.endsWith('/api/orgs/org-1')) return json({ members: [] });
			if (call.url.endsWith('/api/sessions')) return json({ sessions: [] });
			if (call.url.endsWith('/api/llm/model-options')) return json({ groups: [], current: null });
			if (call.url.endsWith('/api/showcase')) {
				return json([
					{ id: 's1', name: 'Kopi Senja POS', blurb: 'Kasir QRIS', url: 'https://kopi.apps.nomi.build', stack: 'SvelteKit', team: 'Kopi Kita', showcased_at: '2026-12-12T00:00:00Z' },
				]);
			}
			return new Response('', { status: 404 });
		});

		const event = fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'tok' }, url: 'http://localhost/' });
		const result = await load({ ...event, parent: async () => ({}) } as never);
		expect(result).toMatchObject({ v4: true });
		const resolved = await (result as { ready: Promise<Record<string, unknown>> }).ready;
		expect(resolved.projects).toHaveLength(1);
		expect(resolved.plans).toBe(true);
		expect(resolved.showcase).toEqual({
			items: [{ id: 's1', name: 'Kopi Senja POS', blurb: 'Kasir QRIS', url: 'https://kopi.apps.nomi.build', stack: 'SvelteKit', team: 'Kopi Kita', showcased_at: '2026-12-12T00:00:00Z' }],
			failed: false,
		});
	});

	it('hands over what was typed on the website, at most 2,000 characters', async () => {
		const event = (url: string) => ({ ...fakeEvent({ url }), parent: async () => ({}) }) as never;
		expect(await load(event('http://localhost/?q=Kasir%20warung%20kopi%20%26%20QRIS'))).toMatchObject({ prompt: 'Kasir warung kopi & QRIS' });
		expect(((await load(event(`http://localhost/?q=${'a'.repeat(3000)}`))) as { prompt: string }).prompt).toHaveLength(2000);
		expect(await load(event('http://localhost/'))).toMatchObject({ prompt: '' });
	});

	it('marks showcase as failed without breaking projects or models when showcase returns 502', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/projects')) return json({ org_id: 'org-1', projects: [] });
			if (call.url.endsWith('/api/orgs/org-1')) return json({ members: [] });
			if (call.url.endsWith('/api/llm/model-options')) return json({ groups: [], current: null });
			if (call.url.endsWith('/api/showcase')) return new Response('', { status: 502 });
			return new Response('', { status: 404 });
		});

		const event = fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'tok' }, url: 'http://localhost/' });
		const result = await load({ ...event, parent: async () => ({}) } as never);
		const resolved = await (result as { ready: Promise<Record<string, unknown>> }).ready;
		expect(resolved.projects).toEqual([]);
		expect(resolved.plans).toBe(false);
		expect(resolved.showcase).toEqual({ items: [], failed: true });
	});

	it('remixes a showcase app into the active workspace and redirects to its project', async () => {
		const backend = fakeBackend((call) => {
			if (call.method === 'POST' && call.url.endsWith('/api/showcase/s1/remix')) {
				return json({ project_id: 'p-copy', session_id: 'sess-copy' }, 201);
			}
			return new Response('', { status: 404 });
		});

		const event = fakeEvent({
			fetch: backend.fetch,
			locals: { accessToken: 'tok' },
			url: 'http://localhost/?/remix',
			form: { id: 's1', org: 'org-1' },
		});

		const redirect = await thrown(() => actions.remix(event as never));
		expect(redirect).toMatchObject({ status: 303, location: '/projects/p-copy' });
		expect(backend.calls[0].body).toEqual({ org_id: 'org-1' });
	});
});
