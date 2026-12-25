import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiFetch = vi.fn();
vi.mock('$lib/server/api', () => ({ apiFetch }));

type Handler = typeof import('./+server').POST;
const PNG = new Uint8Array([137, 80, 78, 71]);
let paths: string[] = [];
let put: { path: string; body: { content: string; encoding: string } }[] = [];

const post = async (fields: Record<string, string | File>, origin = 'https://app.nomi.local') => {
	const body = new FormData();
	for (const [name, value] of Object.entries(fields)) body.set(name, value);
	const url = 'https://app.nomi.local/projects/p1/edits/picture';
	const event = { params: { id: 'p1' }, url: new URL(url), request: new Request(url, { method: 'POST', headers: { origin }, body }) };
	return (await import('./+server')).POST(event as unknown as Parameters<Handler>[0]);
};
const photo = (name = 'Kopi Susu Gula Aren.PNG', type = 'image/png') => new File([PNG], name, { type });

beforeEach(() => {
	paths = ['package.json', 'svelte.config.js', 'src/routes/+page.svelte'];
	put = [];
	apiFetch.mockReset().mockImplementation(async (_event: unknown, path: string, init?: RequestInit) => {
		if (path === '/api/projects/p1') return Response.json({ files: paths.map((one) => ({ path: one })) });
		if (path === '/api/projects/p1/media?category=image') return Response.json({ items: [{ id: 'm1', name: 'es kopi.webp', content_type: 'image/webp', public_url: '/hooks/sites/p1/media/m1/es%20kopi.webp' }] });
		if (path === '/api/hooks/sites/p1/media/m1/es%20kopi.webp') return new Response(PNG);
		if (init?.method === 'PUT') {
			put.push({ path, body: JSON.parse(String(init.body)) });
			return new Response(null, { status: 200 });
		}
		return new Response('', { status: 404 });
	});
});

describe('a picture for the app', () => {
	it('is kept in the app itself, so it leaves with the app', async () => {
		const response = await post({ file: photo(), from: 'src/routes/+page.svelte' });
		expect(await response.json()).toEqual({ src: '/images/kopi-susu-gula-aren.png' });
		expect(put).toEqual([{ path: '/api/projects/p1/files/static/images/kopi-susu-gula-aren.png', body: { content: Buffer.from(PNG).toString('base64'), encoding: 'base64' } }]);
	});

	it('never replaces a picture that is already there', async () => {
		paths.push('static/images/kopi.png', 'static/images/kopi-2.png');
		expect(await (await post({ file: photo('kopi.png'), from: '' })).json()).toEqual({ src: '/images/kopi-3.png' });
	});

	it('goes where each kind of app looks for it', async () => {
		paths = ['package.json', 'src/App.tsx'];
		expect(await (await post({ file: photo('a.png'), from: 'src/App.tsx' })).json()).toEqual({ src: '/images/a.png' });
		expect(put.at(-1)?.path).toContain('/files/public/images/a.png');
		paths = ['index.html', 'menu/index.html'];
		expect(await (await post({ file: photo('a.png'), from: 'menu/index.html' })).json()).toEqual({ src: '../images/a.png' });
		expect(put.at(-1)?.path).toContain('/files/images/a.png');
	});

	it('can come from Files & Media', async () => {
		expect(await (await post({ media: 'm1', from: '' })).json()).toEqual({ src: '/images/es-kopi.webp' });
		expect((await post({ media: 'other', from: '' })).status).toBe(404);
	});

	it('is a picture, not too big, and from here', async () => {
		expect((await post({ file: photo('a.pdf', 'application/pdf'), from: '' })).status).toBe(415);
		expect((await post({ file: new File([new Uint8Array(10 * 1024 * 1024 + 1)], 'a.png', { type: 'image/png' }), from: '' })).status).toBe(413);
		expect((await post({ file: photo(), from: '' }, 'https://evil.example')).status).toBe(403);
		expect(put).toHaveLength(0);
	});
});
