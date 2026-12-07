import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { loadVideo } = await import('./videoStudio');

describe('loadVideo', () => {
	it('loads the newest video version and extracts its outline', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/sessions/s1/design')) {
				return json({
					previews: [
						{ version: 1, kind: 'video', title: 'Draft 1', preview_token: 'tk1' },
						{ version: 3, kind: 'video', title: 'Promo 3', preview_token: 'tk3' },
						{ version: 2, kind: 'deck', title: 'Other', preview_token: 'tk2' },
					],
					approval: { version: 3 },
				});
			}
			if (call.url.endsWith('/api/design/preview/tk3/index.html')) {
				return new Response('<div data-composition-id="promo" data-width="1080" data-height="1920" data-duration="15" data-fps="30"></div>');
			}
			return new Response('', { status: 404 });
		});
		const event = fakeEvent({ url: 'http://localhost/projects/p1', fetch: backend.fetch, locals: { accessToken: 'tok' } });
		const studio = await loadVideo(event as never, 's1');
		expect(studio.video?.version).toBe(3);
		expect(studio.outline).toEqual({ width: 1080, height: 1920, duration: 15000, fps: 30, scenes: [] });
		expect(studio.approval).toEqual({ version: 3 });
	});

	it('returns a null outline when the preview HTML is unreachable', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/sessions/s1/design')) {
				return json({
					previews: [
						{ version: 1, kind: 'video', title: 'Draft 1', preview_token: 'tk1' },
						{ version: 2, kind: 'video', title: 'Draft 2', preview_token: 'tk2' },
					],
					approval: null,
				});
			}
			return new Response('', { status: 500 });
		});
		const event = fakeEvent({ url: 'http://localhost/projects/p1', fetch: backend.fetch, locals: { accessToken: 'tok' } });
		const studio = await loadVideo(event as never, 's1');
		expect(studio.video?.version).toBe(2);
		expect(studio.outline).toBeNull();
		expect(studio.approval).toBeNull();
	});
});
