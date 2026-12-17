import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/public', () => ({ env: { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' } }));
vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');
const layout = await import('./+layout.server');

const published = { slug: 'privasi', version: '1.1', effective_at: null, requires_acceptance: true, titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' }, summaries: { id: 'Data apa.', en: 'What data.' } };

describe('the legal hub', () => {
	it('lists the published documents with their version, page and PDF, in the language asked for', async () => {
		const event = fakeEvent({ fetch: fakeBackend(() => json([published])).fetch, url: 'http://localhost/legal?lang=en' });
		expect(await load(event as never)).toMatchObject({
			lang: 'en',
			documents: [{ slug: 'privasi', version: '1.1', title: 'Privacy Policy', about: 'What data.', href: '/legal/privasi?lang=en', pdf: '/legal/privasi/pdf?lang=en' }],
			seo: { robots: 'index' },
		});
	});

	it('says when the documents can’t be loaded', async () => {
		const event = fakeEvent({ fetch: fakeBackend(() => 'unreachable').fetch, url: 'http://localhost/legal' });
		expect(await load(event as never)).toMatchObject({ lang: 'id', documents: null, seo: { robots: 'index' } });
	});

	it('links sign-in and sign-up to the app’s domain from the landing’s, as the landing page does', () => {
		expect(layout.load({ url: new URL('https://nomi.build/legal') } as never)).toEqual({ home: '/', signIn: 'https://app.nomi.build/sign-in', register: 'https://app.nomi.build/register' });
	});
});
