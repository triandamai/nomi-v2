import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { loadLegalPage, legalPdfResponse } = await import('./legalPage');

const history = [
	{ version: '1.1', effective_at: '2027-02-01T00:00:00Z', published_at: '2027-01-15T00:00:00Z', material: false },
	{ version: '1.0', effective_at: '2027-01-01T00:00:00Z', published_at: '2026-12-20T00:00:00Z', material: true },
];
const docAt = (version: string, lang = 'id') => ({
	slug: 'privasi',
	lang,
	version,
	title: lang === 'en' ? 'Privacy Policy' : 'Kebijakan Privasi',
	summary: 'Ringkas.',
	body_md: '## Ringkasan\n\nTeks [Ketentuan](/legal/ketentuan).\n\n## 1. Siapa kami\n\nPT.',
	effective_at: version === '1.1' ? '2027-02-01T00:00:00Z' : '2027-01-01T00:00:00Z',
	published_at: '2027-01-15T00:00:00Z',
	history,
});
const list = [
	{ slug: 'privasi', version: '1.1', effective_at: null, requires_acceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: '', en: '' } },
	{ slug: 'ketentuan', version: '1.0', effective_at: null, requires_acceptance: true, titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' }, summaries: { id: '', en: '' } },
];

function backend() {
	return fakeBackend((call) => {
		const url = new URL(call.url);
		if (url.pathname === '/api/legal/documents') return json(list);
		const lang = url.searchParams.get('lang') ?? 'id';
		if (url.pathname === '/api/legal/documents/privasi') return json(docAt('1.1', lang));
		if (url.pathname === '/api/legal/documents/privasi/versions/1.0') return json(docAt('1.0', lang));
		if (url.pathname.startsWith('/api/legal/documents/')) return new Response('', { status: 404 });
		return new Response('', { status: 500 });
	});
}
const event = (url = 'http://localhost/legal/privasi') => fakeEvent({ fetch: backend().fetch, url });

describe('a legal document’s page, from the backend', () => {
	it('shows the version in effect with its dates, sections, PDF, history and every document', async () => {
		const page = await loadLegalPage(event(), 'privasi', 'id');
		expect(page).toMatchObject({
			title: 'Kebijakan Privasi',
			version: '1.1',
			effective: '1 Februari 2027',
			updated: '15 Januari 2027',
			pdf: '/legal/privasi/pdf',
			hrefs: { id: '/legal/privasi', en: '/legal/privasi?lang=en' },
			older: null,
		});
		expect(page.toc).toEqual([
			{ id: 'ringkasan', label: 'Ringkasan' },
			{ id: '1-siapa-kami', label: '1. Siapa kami' },
		]);
		expect(page.history).toEqual([
			{ version: '1.1', effective: '1 Februari 2027', material: false, current: true, shown: true, href: '/legal/privasi', pdf: '/legal/privasi/pdf' },
			{ version: '1.0', effective: '1 Januari 2027', material: true, current: false, shown: false, href: '/legal/privasi/v/1.0', pdf: '/legal/privasi/v/1.0/pdf' },
		]);
		expect(page.documents).toEqual([
			{ slug: 'privasi', label: 'Kebijakan Privasi', href: '/legal/privasi', current: true },
			{ slug: 'ketentuan', label: 'Syarat dan Ketentuan', href: '/legal/ketentuan', current: false },
		]);
	});

	it('shows an older version as one, in English when asked, linking the version in effect', async () => {
		const page = await loadLegalPage(event(), 'privasi', 'en', '1.0');
		expect(page).toMatchObject({ lang: 'en', version: '1.0', effective: '1 January 2027', pdf: '/legal/privasi/v/1.0/pdf?lang=en', older: { currentHref: '/legal/privasi?lang=en', current: '1.1' } });
		expect(page.html).toContain('href="/legal/ketentuan?lang=en"');
	});

	it('is a 404 for a document with nothing published, and a 503 when the backend can’t answer', async () => {
		expect(await thrown(() => loadLegalPage(event(), 'nope', 'id'))).toMatchObject({ status: 404 });
		expect(await thrown(() => loadLegalPage(event(), '../admin', 'id'))).toMatchObject({ status: 404 });
		const down = fakeEvent({ fetch: fakeBackend(() => 'unreachable').fetch });
		expect(await thrown(() => loadLegalPage(down, 'privasi', 'id'))).toMatchObject({ status: 503 });
	});
});

describe('a legal document’s PDF', () => {
	it('downloads as a PDF named for the document, version and language', async () => {
		const response = await legalPdfResponse(event() as never, 'privasi', 'en', '1.0');
		expect(response.headers.get('content-type')).toBe('application/pdf');
		expect(response.headers.get('content-disposition')).toBe('attachment; filename="privasi-v1.0-en.pdf"');
		expect(Buffer.from(await response.arrayBuffer()).subarray(0, 5).toString()).toBe('%PDF-');
	});
});
