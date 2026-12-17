import { describe, expect, it } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

const { GET } = await import('./+server');

describe('GET /waitlist/status', () => {
	it('returns the platform waitlist status with no-store caching', async () => {
		const backend = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', hero_asset_url: 'https://assets.nomi.build/waitlist/hero.mp4', beta: 'closed' }));
		const response = await GET(fakeEvent({ url: 'https://nomi.build/waitlist/status', fetch: backend.fetch }) as never);
		expect(response.status).toBe(200);
		expect(response.headers.get('cache-control')).toBe('no-store');
		expect(await response.json()).toEqual({ open: true, closedMessage: '', launchDate: '2027-02-07', heroAssetUrl: 'https://assets.nomi.build/waitlist/hero.mp4', beta: 'closed' });
	});

	it('falls back to open when the backend cannot answer', async () => {
		const backend = fakeBackend(() => 'unreachable');
		const response = await GET(fakeEvent({ url: 'https://nomi.build/waitlist/status', fetch: backend.fetch }) as never);
		expect(response.status).toBe(200);
		expect(await response.json()).toEqual({ open: true, closedMessage: '', launchDate: '2027-02-07', heroAssetUrl: '', beta: 'open' });
	});
});
