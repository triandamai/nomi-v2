import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiFetch = vi.fn();
vi.mock('$lib/server/api', () => ({ apiFetch }));

const JPEG = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 1, 2]);
const event = (path: string, init?: RequestInit) => ({ params: { id: 'p1', path }, url: new URL('https://app.nomi.local/projects/p1/pictures'), request: new Request('https://app.nomi.local/projects/p1/pictures', init) }) as never;
const show = async (path: string) => (await import('./[...path]/+server')).GET(event(path));
const ask = async (body: unknown, origin = 'https://app.nomi.local') => (await import('./+server')).POST(event('', { method: 'POST', headers: { origin }, body: JSON.stringify(body) }));

beforeEach(() => void apiFetch.mockReset());

describe('the pictures of an app', () => {
	it('shows a picture as a picture', async () => {
		apiFetch.mockResolvedValue(new Response(JPEG));
		const response = await show('static/images/bar kopi.jpg');
		expect(response.headers.get('content-type')).toBe('image/jpeg');
		expect(response.headers.get('x-content-type-options')).toBe('nosniff');
		expect(apiFetch.mock.calls[0][1]).toBe('/api/projects/p1/files/static/images/bar%20kopi.jpg');
	});

	it('never shows a page or a script that only calls itself a picture', async () => {
		apiFetch.mockImplementation(async () => new Response('<script>alert(1)</script>'));
		expect((await show('static/images/kopi.jpg')).status).toBe(404);
		expect((await show('src/routes/+page.svelte')).status).toBe(404);
		expect((await show('../../secret.jpg')).status).toBe(404);
	});

	it('asks for a picture in the words of the person, from our own page only', async () => {
		apiFetch.mockImplementation(async () => new Response('{"id":"a"}', { status: 201 }));
		expect((await ask({ shows: ' Es kopi susu ', like: '/images/kopi.jpg', change: true, large: true })).status).toBe(201);
		expect(JSON.parse(apiFetch.mock.calls[0][2].body)).toEqual({ shows: 'Es kopi susu', like: '/images/kopi.jpg', change: true });
		expect((await ask({ shows: '   ' })).status).toBe(400);
		expect((await ask({ shows: 'Es kopi' }, 'https://lain.test')).status).toBe(403);
		expect(apiFetch).toHaveBeenCalledTimes(1);
	});
});
