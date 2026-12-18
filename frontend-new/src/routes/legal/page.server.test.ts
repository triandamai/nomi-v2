import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/public', () => ({ env: { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' } }));
vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');
const layout = await import('./+layout.server');
const { loadLegalPage } = await import('$lib/server/legalPage');

const published = { slug: 'privasi', version: '1.1', effective_at: null, requires_acceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: 'Data apa.', en: 'What data.' } };
const termsDoc = { slug: 'ketentuan', version: '1.0', effective_at: null, requires_acceptance: true, titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' }, summaries: { id: 'Aturan.', en: 'Rules.' } };
const cookieDoc = { slug: 'cookie', version: '1.0', effective_at: null, requires_acceptance: false, titles: { id: 'Pemberitahuan Cookie', en: 'Cookie Notice' }, summaries: { id: 'Cookie.', en: 'Cookies.' } };

describe('the legal hub', () => {
	it('lists the published documents with their version, page and PDF, in the language asked for', async () => {
		const backend = fakeBackend((req) => {
			if (req.url.endsWith('/api/waitlist/status')) return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' });
			return json([published, cookieDoc]);
		});
		const event = fakeEvent({ fetch: backend.fetch, url: 'http://localhost/legal?lang=en' });
		expect(await load(event as never)).toMatchObject({
			lang: 'en',
			documents: [
				{ slug: 'privasi', version: '1.1', title: 'Privacy Policy', about: 'What data.', href: '/legal/privasi?lang=en', pdf: '/legal/privasi/pdf?lang=en' },
				{ slug: 'cookie', version: '1.0', title: 'Cookie Notice', about: 'Cookies.', href: '/legal/cookie?lang=en', pdf: '/legal/cookie/pdf?lang=en' },
			],
			seo: { robots: 'index' },
		});
	});

	it('hides every legal document except Terms of Service and Privacy Policy while the waitlist is active', async () => {
		const backend = fakeBackend((req) => {
			if (req.url.endsWith('/api/waitlist/status')) return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' });
			if (req.url.includes('/api/legal/documents/privasi')) {
				return json({ slug: 'privasi', lang: 'id', version: '1.1', title: 'Kebijakan Privasi', summary: 'Data apa.', body_md: '## Ringkasan\n\nHalo.', effective_at: null, published_at: null, history: [] });
			}
			return json([published, termsDoc, cookieDoc]);
		});
		const hubEvent = fakeEvent({ fetch: backend.fetch, url: 'http://localhost/legal' });
		const hub = (await load(hubEvent as never)) as { documents: { slug: string }[] | null };
		expect(hub.documents?.map((doc) => doc.slug)).toEqual(['privasi', 'ketentuan']);

		const docEvent = fakeEvent({ fetch: backend.fetch, url: 'http://localhost/legal/privasi' });
		const pageData = await loadLegalPage(docEvent as never, 'privasi', 'id', undefined, { waitlistOnly: true });
		expect(pageData.documents.map((doc) => doc.slug)).toEqual(['privasi', 'ketentuan']);

		await expect(loadLegalPage(docEvent as never, 'cookie', 'id', undefined, { waitlistOnly: true })).rejects.toMatchObject({ status: 404 });
	});

	it('says when the documents can’t be loaded', async () => {
		const event = fakeEvent({ fetch: fakeBackend(() => 'unreachable').fetch, url: 'http://localhost/legal' });
		expect(await load(event as never)).toMatchObject({ lang: 'id', documents: null, seo: { robots: 'index' } });
	});

	it('links sign-in and sign-up to the app’s domain from the landing’s, as the landing page does', async () => {
		const openFetch = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' })).fetch;
		const lightCookies = { get: () => undefined };
		expect(await layout.load({ url: new URL('https://nomi.build/legal'), fetch: openFetch, cookies: lightCookies, locals: { accessToken: null } } as never)).toEqual({
			home: '/',
			signIn: 'https://app.nomi.build/sign-in',
			register: 'https://app.nomi.build/register',
			waitlist: '/waitlist',
			waitlistActive: false,
			theme: 'light',
			signedIn: false,
		});
		const closedFetch = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' })).fetch;
		const darkCookies = { get: () => 'dark' };
		expect(await layout.load({ url: new URL('https://nomi.build/legal'), fetch: closedFetch, cookies: darkCookies, locals: { accessToken: 'tok' } } as never)).toEqual({
			home: '/',
			signIn: 'https://app.nomi.build/sign-in',
			register: 'https://app.nomi.build/register',
			waitlist: '/',
			waitlistActive: true,
			theme: 'dark',
			signedIn: true,
		});
	});
});
