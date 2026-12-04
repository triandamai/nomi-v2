import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));
const { loadDeck } = await import('./deckStudio');

const deckHtml = '<div class="deck"><section class="slide"><h1>Warung</h1><aside class="notes">Hello.</aside></section><section class="slide"><h2>Menu</h2></section></div>';

describe('Presentation Studio’s deck', () => {
	it('is the newest deck version, with its slides and notes read from its page', async () => {
		const backend = fakeBackend((call) =>
			call.url.endsWith('/api/sessions/s1/design')
				? json({ previews: [{ version: 1, kind: 'deck', title: 'Old', preview_token: 'aa' }, { version: 2, kind: 'deck', title: 'Pitch deck', preview_token: 'bb' }], approval: { version: 1 } })
				: call.url.endsWith('/api/design/preview/bb/index.html')
					? new Response(deckHtml)
					: new Response('', { status: 404 }),
		);
		const loaded = await loadDeck(fakeEvent({ fetch: backend.fetch, cookies: { access_token: 't' } }) as never, 's1');
		expect(loaded.deck?.version).toBe(2);
		expect(loaded.slides).toEqual([{ title: 'Warung', notes: 'Hello.' }, { title: 'Menu', notes: '' }]);
		expect(loaded.approval).toEqual({ version: 1 });
		expect(loaded.versions).toBe(2);
	});

	it('is nothing yet while Sora hasn’t saved a deck', async () => {
		const backend = fakeBackend(() => json({ previews: [{ version: 1, kind: 'design', title: 'Page', preview_token: 'cc' }] }));
		expect(await loadDeck(fakeEvent({ fetch: backend.fetch, cookies: { access_token: 't' } }) as never, 's1')).toEqual({ deck: null, slides: [], approval: null, versions: 0 });
	});
});
