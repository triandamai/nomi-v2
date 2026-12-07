import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load: loadPage } = await import('./+page.server');
const load = async (event: never) => (await loadPage(event)) as Record<string, unknown>;

const session = (id: string, extra: Record<string, unknown> = {}) => ({ id, title: id, pinned: false, in_project_id: null, project_id: null, last_message: { content: 'hi', created_at: '2026-10-21T07:00:00Z' }, updated_at: '2026-10-21T07:00:00Z', ...extra });

function eventWith(sessions: unknown) {
	const backend = fakeBackend((call) =>
		call.url.endsWith('/api/sessions') ? (sessions === 502 ? new Response('', { status: 502 }) : json({ sessions })) : call.url.endsWith('/api/projects') ? json({ org_id: 'o1', projects: [{ id: 'p1', name: 'Es Kopi Cekek', kind: 'presentation' }] }) : json({ orgs: [{ id: 'o1', name: 'Acme' }] }),
	);
	return fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' }, url: 'http://localhost/chats' }) as never;
}

describe('the Chats page', () => {
	it('counts the chats it lists and how many the crew works in, for the top bar', async () => {
		const data = await load(
			eventWith([
				session('a', { agent_active: true, working_agent: 'design' }),
				session('b'),
				session('own', { project_id: 'p1' }),
				session('empty-own', { project_id: 'p1', last_message: null }),
			]),
		);
		expect(data).toMatchObject({ title: 'Chats', meta: '3 chats · 1 working', status: 200 });
		expect(data.sessions).toHaveLength(4);
		expect(data.projects).toEqual([{ id: 'p1', name: 'Es Kopi Cekek', kind: 'presentation', workspace: 'Acme' }]);
	});

	it('says only the count while nobody is working', async () => {
		expect(await load(eventWith([session('a'), session('b')]))).toMatchObject({ meta: '2 chats' });
	});

	it('keeps the page up when the list fails, with the status and when, for its error', async () => {
		const data = await load(eventWith(502));
		expect(data).toMatchObject({ title: 'Chats', sessions: null, status: 502 });
		expect(data.meta).toBeUndefined();
		expect(typeof data.failedAt).toBe('string');
	});
});
