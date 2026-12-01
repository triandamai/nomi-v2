import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const published = [
	{ slug: 'privasi', version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: 'a', en: 'a' } },
	{ slug: 'ketentuan', version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' }, summaries: { id: 'b', en: 'b' } },
	{ slug: 'cookie', version: '1.2', effective_at: null, requires_acceptance: false, titles: { id: 'Pemberitahuan Cookie', en: 'Cookie Notice' }, summaries: { id: 'Fungsional saja.', en: 'Functional only.' } },
];

function open(answer: Parameters<typeof fakeBackend>[0]) {
	const backend = fakeBackend(answer);
	const event = fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' }, url: 'http://localhost/settings/legal' });
	return load({ ...event, depends: () => {} } as never) as Promise<Record<string, unknown>>;
}

const status = {
	outdated: false,
	documents: [
		{ document: 'terms', current_version: '1.0', accepted_version: '1.0', accepted_at: '2027-01-02T03:04:05Z' },
		{ document: 'privacy', current_version: '1.0', accepted_version: null, accepted_at: null },
	],
};

describe('Settings › Terms & privacy', () => {
	it('shows what the person agreed to and when, every document with its PDF, and whether news and offers are on', async () => {
		const data = await open((call) => (call.url.endsWith('/api/legal/status') ? json(status) : call.url.endsWith('/api/legal/documents') ? json(published) : json({ email_account: true, email_promos: false })));
		expect(data.title).toBe('Terms & privacy');
		expect(data.agreed).toEqual([
			{ document: 'terms', slug: 'ketentuan', version: '1.0', effective: expect.stringMatching(/^1 Januar[iy] 2027$/), accepted: '1.0', acceptedAt: '2027-01-02T03:04:05Z', current: true },
			{ document: 'privacy', slug: 'privasi', version: '1.0', effective: expect.stringMatching(/^1 Januar[iy] 2027$/), accepted: null, acceptedAt: null, current: false },
		]);
		const others = data.documents as { slug: string; version: string; title: string; pdf: string }[];
		expect(others).toHaveLength(1);
		expect(others[0]).toMatchObject({ slug: 'cookie', version: '1.2', pdf: expect.stringMatching(/^\/legal\/cookie\/pdf(\?lang=en)?$/) });
		expect(data.promos).toBe(false);
		expect(data.statusLoaded).toBe(true);
	});

	it('says what couldn’t be loaded rather than guess', async () => {
		const data = await open(() => new Response('', { status: 404 }));
		expect(data.statusLoaded).toBe(false);
		expect(data.documents).toBeNull();
		expect((data.agreed as { accepted: unknown }[]).every((row) => row.accepted === null)).toBe(true);
		expect(data.promos).toBeNull();
	});

	it('shows where the data export stands: none yet, being made, ready until a date, or failed', async () => {
		const answer = (job: unknown, status = 200) => (call: { url: string }) =>
			call.url.endsWith('/api/account/export') ? (status === 200 ? json(job) : new Response('not found', { status })) : call.url.endsWith('/api/legal/documents') ? json(published) : json(status === 200 ? {} : {});
		expect((await open(answer(null))).exportJob).toEqual({ kind: 'none' });
		expect((await open(answer({ id: 'e1', status: 'building', size_bytes: null, created_at: '2027-01-02T00:00:00Z', ready_at: null, expires_at: null }))).exportJob).toEqual({ kind: 'preparing' });
		expect((await open(answer({ id: 'e1', status: 'ready', size_bytes: 2_500_000, created_at: '2027-01-02T00:00:00Z', ready_at: '2027-01-02T00:05:00Z', expires_at: '2027-01-09T00:05:00Z' }))).exportJob).toEqual({ kind: 'ready', sizeBytes: 2_500_000, expiresAt: '2027-01-09T00:05:00Z' });
		expect((await open(answer({ id: 'e1', status: 'failed', size_bytes: null, created_at: '2027-01-02T00:00:00Z', ready_at: null, expires_at: null }))).exportJob).toEqual({ kind: 'failed' });
		expect((await open(answer(null, 404))).exportJob).toEqual({ kind: 'unavailable' });
	});

	it('asks for an export', async () => {
		const backend = fakeBackend(() => json({ id: 'e1', status: 'pending', size_bytes: null, created_at: '2027-01-02T00:00:00Z', ready_at: null, expires_at: null }, 202));
		const result = await actions.requestExport(fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' }, form: {} }) as never);
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/account/export', method: 'POST' });
		expect(result).toEqual({ action: 'requestExport', ok: true });
		const failing = fakeBackend(() => new Response('down', { status: 500 }));
		expect(await actions.requestExport(fakeEvent({ fetch: failing.fetch, locals: { accessToken: 't' }, form: {} }) as never)).toMatchObject({ status: 502, data: { action: 'requestExport', ok: false } });
	});
});

