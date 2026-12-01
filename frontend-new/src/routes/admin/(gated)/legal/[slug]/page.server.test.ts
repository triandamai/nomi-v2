import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const text = (title: string) => ({ title, summary: '', body_md: `## ${title}` });
const doc = {
	slug: 'privasi',
	sort: 1,
	consent_key: 'privacy',
	deleted: false,
	versions: [
		{ version: '1.1', status: 'draft', effective_at: null, material: false, published_at: null, updated_at: '2027-01-02T00:00:00Z', texts: { id: text('Baru') } },
		{ version: '1.0', status: 'published', effective_at: '2027-01-01', material: true, published_at: '2027-01-01T00:00:00Z', updated_at: '2027-01-01T00:00:00Z', texts: { id: text('Lama'), en: text('Old') } },
	],
};
const event = (backend: ReturnType<typeof fakeBackend>, options: { url?: string; form?: Record<string, string> } = {}) =>
	fakeEvent({ url: options.url ?? 'http://localhost/admin/legal/privasi', params: { slug: 'privasi' }, fetch: backend.fetch, locals: { accessToken: 't' }, form: options.form }) as never;

describe('Admin › Legal › a document', () => {
	it('shows the newest version, or the one asked for', async () => {
		const api = fakeBackend(() => json(doc));
		expect(await load(event(api))).toMatchObject({ document: { ok: true }, selected: '1.1' });
		expect(await load(event(api, { url: 'http://localhost/admin/legal/privasi?v=1.0' }))).toMatchObject({ selected: '1.0' });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/legal/documents/privasi');
	});

	it('is a 404 for a document that isn’t there', async () => {
		const api = fakeBackend(() => new Response('not found', { status: 404 }));
		expect(await thrown(() => load(event(api)))).toMatchObject({ status: 404 });
	});

	it('saves a draft with both languages', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		const result = await actions.saveVersion(event(api, { form: { version: '1.1', effective_at: '2027-02-01', material: 'on', id_title: 'Baru', id_summary: '', id_body: '## 1', en_title: '', en_summary: '', en_body: '' } }));
		expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/admin/legal/documents/privasi/versions/1.1', method: 'PUT', body: { version: '1.1', material: true, en: null } });
		expect(result).toMatchObject({ action: 'saveVersion', ok: true });
	});

	it('starts a new version from the one shown and opens it', async () => {
		const api = fakeBackend((call) => (call.method === 'GET' ? json(doc) : new Response(null, { status: 201 })));
		const redirect = await thrown(() => actions.newVersion(event(api, { form: { version: '2.0', material: 'on', from: '1.0' } })));
		expect(api.calls[1]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/legal/documents/privasi/versions', body: { version: '2.0', material: true, id: text('Lama'), en: text('Old') } });
		expect(redirect).toMatchObject({ status: 303, location: '/admin/legal/privasi?v=2.0' });
	});

	it('publishes, deletes a draft and withdraws, with the backend’s reason when it refuses', async () => {
		const api = fakeBackend((call) => (call.url.endsWith('/publish') ? json({ error: 'that version is already published' }, 409) : new Response(null, { status: 204 })));
		expect(await actions.publish(event(api, { form: { version: '1.0' } }))).toMatchObject({ status: 409, data: { action: 'publish', ok: false } });
		expect(await thrown(() => actions.deleteVersion(event(api, { form: { version: '1.1' } })))).toMatchObject({ location: '/admin/legal/privasi' });
		expect(api.calls[1]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/admin/legal/documents/privasi/versions/1.1' });
		expect(await thrown(() => actions.withdraw(event(api)))).toMatchObject({ location: '/admin/legal' });
	});

	it('saves the document’s order and consent key', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		await actions.saveDocument(event(api, { form: { slug: 'privasi', sort: '2', consent_key: 'privacy' } }));
		expect(api.calls[0]).toMatchObject({ method: 'PATCH', body: { slug: 'privasi', sort: 2, consent_key: 'privacy' } });
	});
});
