import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const legal = await import('./legal');

function eventWith(answer: Parameters<typeof fakeBackend>[0]) {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' } }) };
}

const status = (terms: string | null, privacy: string | null, outdated = true) => ({
	outdated,
	documents: [
		{ document: 'terms', current_version: '1.0', accepted_version: terms, accepted_at: terms ? '2027-01-02T03:04:05Z' : null },
		{ document: 'privacy', current_version: '1.0', accepted_version: privacy, accepted_at: privacy ? '2027-01-02T03:04:05Z' : null },
	],
});

describe('what the person has agreed to', () => {
	it('is the backend’s status: a new account owes everything, so it gets the welcome', async () => {
		const { backend, event } = eventWith(() => json(status(null, null)));
		expect(await legal.loadLegalStatus(event)).toEqual({
			outdated: true,
			welcome: true,
			documents: [
				{ document: 'terms', current: '1.0', accepted: null, acceptedAt: null },
				{ document: 'privacy', current: '1.0', accepted: null, acceptedAt: null },
			],
		});
		expect(backend.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/legal/status' });
	});

	it('asks an account that agreed to an older version again, without the welcome', async () => {
		const { event } = eventWith(() => json(status('0.9', '1.0')));
		expect(await legal.loadLegalStatus(event)).toMatchObject({ outdated: true, welcome: false });
	});

	it('lets someone up to date through', async () => {
		const { event } = eventWith(() => json(status('1.0', '1.0', false)));
		expect(await legal.loadLegalStatus(event)).toMatchObject({ outdated: false, welcome: false });
	});

	it('never stands in the way when the backend can’t say (no such route yet, down, unreachable)', async () => {
		for (const answer of [() => new Response('', { status: 404 }), () => new Response('', { status: 500 }), () => 'unreachable' as const, () => json({ nonsense: true })]) {
			const { event } = eventWith(answer);
			const result = await legal.loadLegalStatus(event);
			expect(result?.outdated ?? false).toBe(false);
		}
	});

	it('doesn’t sign anyone out over it', async () => {
		const { event } = eventWith(() => new Response('', { status: 401 }));
		expect(await legal.loadLegalStatus(event)).toBeNull();
	});
});

describe('agreeing', () => {
	it('records the Terms and the Privacy Policy from the web, and leaves marketing email alone when not ticked', async () => {
		const { backend, event } = eventWith(() => new Response(null, { status: 204 }));
		expect(await legal.acceptLegal(event, { marketing: false })).toEqual({ ok: true, data: undefined });
		expect(backend.calls).toHaveLength(1);
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/legal/accept', body: { documents: ['terms', 'privacy'], channel: 'web' } });
	});

	it('turns news and offers on only when ticked, keeping the account email as it was', async () => {
		const { backend, event } = eventWith((call) => {
			if (call.url.endsWith('/api/legal/accept')) return new Response(null, { status: 204 });
			if (call.method === 'GET') return json({ email_account: false, email_promos: false });
			return json(call.body);
		});
		expect(await legal.acceptLegal(event, { marketing: true })).toMatchObject({ ok: true });
		expect(backend.calls.at(-1)).toMatchObject({ method: 'PUT', url: 'http://api.test/api/notifications/preferences', body: { email_account: false, email_promos: true } });
	});

	it('says why when the backend refuses, and opts into nothing then', async () => {
		const { backend, event } = eventWith(() => json({ error: 'unknown document' }, 400));
		expect(await legal.acceptLegal(event, { marketing: true })).toMatchObject({ ok: false, status: 400 });
		expect(backend.calls).toHaveLength(1);
	});
});

const summary = { slug: 'privasi', version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: 'Ringkas.', en: 'Short.' } };
const document = {
	slug: 'privasi',
	lang: 'id',
	version: '1.1',
	title: 'Kebijakan Privasi',
	summary: 'Ringkas.',
	body_md: '## Ringkasan\n\nTeks.',
	effective_at: '2027-02-01T00:00:00Z',
	published_at: '2027-01-15T00:00:00Z',
	history: [
		{ version: '1.1', effective_at: '2027-02-01T00:00:00Z', published_at: '2027-01-15T00:00:00Z', material: false },
		{ version: '1.0', effective_at: '2027-01-01T00:00:00Z', published_at: '2026-12-20T00:00:00Z', material: true },
	],
};

describe('the published documents, from the backend', () => {
	it('lists what’s published, for the hub, without needing a sign-in', async () => {
		const backend = fakeBackend(() => json([summary]));
		const event = fakeEvent({ fetch: backend.fetch });
		expect(await legal.loadLegalDocuments(event)).toEqual([
			{ slug: 'privasi', version: '1.0', effectiveAt: '2027-01-01T00:00:00Z', requiresAcceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: 'Ringkas.', en: 'Short.' } },
		]);
		expect(backend.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/legal/documents' });
		expect(backend.calls[0].headers.authorization).toBeUndefined();
	});

	it('says null when the list can’t be read', async () => {
		for (const answer of [() => new Response('', { status: 500 }), () => 'unreachable' as const, () => json({ not: 'a list' })]) {
			expect(await legal.loadLegalDocuments(fakeEvent({ fetch: fakeBackend(answer).fetch }))).toBeNull();
		}
	});

	it('reads one document in a language, current or an older version', async () => {
		const backend = fakeBackend(() => json(document));
		const event = fakeEvent({ fetch: backend.fetch });
		expect(await legal.loadLegalDocument(event, 'privasi', 'en')).toMatchObject({ slug: 'privasi', version: '1.1', title: 'Kebijakan Privasi', body: '## Ringkasan\n\nTeks.', effectiveAt: '2027-02-01T00:00:00Z', publishedAt: '2027-01-15T00:00:00Z' });
		await legal.loadLegalDocument(event, 'privasi', 'id', '1.0');
		expect(backend.calls.map((call) => call.url)).toEqual(['http://api.test/api/legal/documents/privasi?lang=en', 'http://api.test/api/legal/documents/privasi/versions/1.0?lang=id']);
		expect((await legal.loadLegalDocument(event, 'privasi', 'id'))?.valueOf()).toMatchObject({ history: [{ version: '1.1', material: false }, { version: '1.0', material: true }] });
	});

	it('tells a document that isn’t published from a backend that can’t answer', async () => {
		expect(await legal.loadLegalDocument(fakeEvent({ fetch: fakeBackend(() => new Response('', { status: 404 })).fetch }), 'nope', 'id')).toBe('missing');
		expect(await legal.loadLegalDocument(fakeEvent({ fetch: fakeBackend(() => 'unreachable').fetch }), 'privasi', 'id')).toBeNull();
	});
});

describe('a document as a page', () => {
	it('is its Markdown with anchored sections, listed for the table of contents', async () => {
		const page = await legal.renderLegal('## Ringkasan\n\nLihat [Ketentuan](/legal/ketentuan) dan [situs](https://example.com).\n\n## 1. Siapa kami\n\nPT.');
		expect(page.toc).toEqual([
			{ id: 'ringkasan', label: 'Ringkasan' },
			{ id: '1-siapa-kami', label: '1. Siapa kami' },
		]);
		expect(page.html).toContain('<h2 id="1-siapa-kami">1. Siapa kami</h2>');
		expect(page.html).toContain('<a href="/legal/ketentuan">Ketentuan</a>');
		expect(page.html).toContain('target="_blank"');
	});

	it('keeps an English reader in English when a document links to another', async () => {
		expect((await legal.renderLegal('[Ketentuan](/legal/ketentuan)', 'en')).html).toContain('<a href="/legal/ketentuan?lang=en">');
	});

	it('labels each table cell with its column, so a phone can stack the rows', async () => {
		const page = await legal.renderLegal('| Kategori | Contoh |\n|---|---|\n| Akun | email |');
		expect(page.html).toContain('<td data-label="Kategori">Akun</td>');
		expect(page.html).toContain('<td data-label="Contoh">email</td>');
	});
});
