import { describe, expect, it } from 'vitest';
import { fakeEvent } from '$lib/server/testing/fakeEvent';

const { POST } = await import('./+server');

const post = (body: string) => {
	const base = fakeEvent({ url: 'https://nomi.build/waitlist/theme' });
	const request = new Request('https://nomi.build/waitlist/theme', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body,
	});
	return { ...base, request };
};

describe('POST /waitlist/theme', () => {
	it('stores light or dark in the theme cookie with no-store response', async () => {
		const dark = post(JSON.stringify({ theme: 'dark' }));
		const darkRes = await POST(dark as never);
		expect(darkRes.status).toBe(200);
		expect(darkRes.headers.get('cache-control')).toBe('no-store');
		expect(await darkRes.json()).toEqual({ theme: 'dark' });
		expect(dark.jar.get('nm_theme')).toBe('dark');
		expect(dark.cookieOptions.get('nm_theme')).toMatchObject({ path: '/', httpOnly: true, sameSite: 'lax' });

		const light = post(JSON.stringify({ theme: 'light' }));
		const lightRes = await POST(light as never);
		expect(lightRes.status).toBe(200);
		expect(await lightRes.json()).toEqual({ theme: 'light' });
		expect(light.jar.get('nm_theme')).toBe('light');
	});

	it('rejects unsupported theme values and invalid JSON', async () => {
		const invalid = post(JSON.stringify({ theme: 'purple' }));
		expect((await POST(invalid as never)).status).toBe(400);
		expect(invalid.jar.has('nm_theme')).toBe(false);

		const malformed = post('{not-json');
		expect((await POST(malformed as never)).status).toBe(400);
	});
});
