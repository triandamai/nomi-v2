import { afterEach, describe, expect, it, vi } from 'vitest';

const publicEnv: Record<string, string | undefined> = {};
vi.mock('$env/dynamic/public', () => ({ env: publicEnv }));
vi.mock('$app/environment', () => ({ building: false }));

const { reroute } = await import('./hooks');

afterEach(() => {
	delete publicEnv.PUBLIC_LANDING_HOST;
	delete publicEnv.PUBLIC_APP_HOST;
});

const respond = (body: unknown, ok = true) =>
	vi.fn(async () => new Response(JSON.stringify(body), { status: ok ? 200 : 500, headers: { 'content-type': 'application/json' } })) as unknown as typeof fetch;

describe('reroute', () => {
	it('renders the waiting list at the main domain root when beta is closed', async () => {
		Object.assign(publicEnv, { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' });
		const fetch = respond({ beta: 'closed' });
		expect(await reroute({ url: new URL('https://nomi.build/'), fetch })).toBe('/waitlist');
		expect(fetch).toHaveBeenCalledWith('/waitlist/status', { cache: 'no-store' });
	});

	it('renders the landing page at the main domain root when beta is open', async () => {
		Object.assign(publicEnv, { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' });
		const fetch = respond({ beta: 'open' });
		expect(await reroute({ url: new URL('https://nomi.build/'), fetch })).toBe('/welcome');
	});

	it('falls back to the landing page when status fetch fails', async () => {
		Object.assign(publicEnv, { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' });
		const failingFetch = vi.fn(async () => {
			throw new Error('offline');
		}) as unknown as typeof globalThis.fetch;
		expect(await reroute({ url: new URL('https://nomi.build/'), fetch: failingFetch })).toBe('/welcome');
	});

	it('skips status lookup for non-root paths, the app domain, and single-domain setups', async () => {
		Object.assign(publicEnv, { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' });
		const fetch = respond({ beta: 'closed' });
		expect(await reroute({ url: new URL('https://nomi.build/manifesto'), fetch })).toBeUndefined();
		expect(await reroute({ url: new URL('https://app.nomi.build/'), fetch })).toBeUndefined();
		delete publicEnv.PUBLIC_LANDING_HOST;
		expect(await reroute({ url: new URL('http://localhost:5175/'), fetch })).toBeUndefined();
		expect(fetch).not.toHaveBeenCalled();
	});
});
