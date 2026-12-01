import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

describe('Admin › Legal', () => {
	it('lists the documents from the backend', async () => {
		const api = fakeBackend(() => json([{ slug: 'privasi', sort: 1, consent_key: 'privacy', deleted: false, title: 'Kebijakan Privasi', current_version: null, draft_version: '1.0', updated_at: null }]));
		const result = await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(api.calls[0].url).toBe('http://api.test/api/admin/legal/documents');
		expect(result).toMatchObject({ documents: { ok: true, data: [{ slug: 'privasi' }] } });
	});

	it('creates a document and opens it', async () => {
		const api = fakeBackend(() => new Response(null, { status: 201 }));
		const redirect = await thrown(() => actions.create(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' }, form: { slug: 'keamanan', sort: '10', consent_key: '' } }) as never));
		expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/admin/legal/documents', method: 'POST', body: { slug: 'keamanan', sort: 10, consent_key: null } });
		expect(redirect).toMatchObject({ status: 303, location: '/admin/legal/keamanan' });
	});

	it('says why a document can’t be made', async () => {
		const bad = await actions.create(fakeEvent({ form: { slug: 'Not OK' } }) as never);
		expect(bad).toMatchObject({ status: 400, data: { action: 'create', ok: false } });
		const api = fakeBackend(() => json({ error: 'a document with that address or consent key already exists' }, 409));
		const taken = await actions.create(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' }, form: { slug: 'privasi' } }) as never);
		expect(taken).toMatchObject({ status: 409, data: { action: 'create', ok: false } });
	});
});
