import { createHash } from 'node:crypto';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiFetch = vi.fn();
vi.mock('$lib/server/api', () => ({ apiFetch }));

const PAGE = '<h1 class="text-lg">Menu</h1>\n<p>Halo</p>\n';
const KODAS = '<nav>Baru</nav>\n<h1 class="text-lg">Menu</h1>\n<p>Halo</p>\n';
const PATH = 'src/routes/+page.svelte';
const place = { path: PATH, line: 1, column: 0 };
const fingerprint = (text: string) => createHash('sha256').update(text).digest('hex');

type Handler = typeof import('./+server').POST;
const event = (body: unknown, origin = 'https://app.nomi.local') =>
	({ params: { id: 'p1' }, url: new URL('https://app.nomi.local/projects/p1/edits'), request: new Request('https://app.nomi.local/projects/p1/edits', { method: 'POST', headers: { origin }, body: JSON.stringify(body) }) }) as unknown as Parameters<Handler>[0];
const post = async (body: unknown, origin?: string) => (await import('./+server')).POST(event(body, origin));
const change = { id: 'a', at: place, tag: 'h1', change: { kind: 'text', from: 'Menu', to: 'Menu kami' } };

let now = PAGE;
let conflicts = 0;
let sent: { page: string; files: { path: string; content: string; expected: string; what: string[] }[] }[] = [];

beforeEach(() => {
	now = PAGE;
	conflicts = 0;
	sent = [];
	apiFetch.mockReset().mockImplementation(async (_event: unknown, path: string, init?: RequestInit) => {
		if (path === '/api/projects/p1/edits') {
			sent.push(JSON.parse(String(init?.body)));
			if (conflicts-- > 0) {
				now = KODAS;
				return new Response('{"error":"changed"}', { status: 409 });
			}
			return new Response('{"version":13,"before":12}');
		}
		if (path.endsWith('/files/src/routes/%2Bpage.svelte')) return new Response(now);
		return new Response('', { status: 404 });
	});
});

describe('saving what a person changed in the app', () => {
	it('sends the file with the fingerprint it was read with', async () => {
		const response = await post({ page: '/menu', edits: [change] });
		expect(await response.json()).toEqual({ version: 13, before: 12, saved: ['a'], refused: [] });
		expect(sent).toEqual([{ page: '/menu', files: [{ path: PATH, content: PAGE.replace('Menu', 'Menu kami'), expected: fingerprint(PAGE), what: ['the text "Menu" is now "Menu kami"'] }] }]);
	});

	it('reads the file again when Koda was faster, and keeps his change', async () => {
		conflicts = 1;
		const response = await post({ page: '/', edits: [change] });
		expect(response.status).toBe(200);
		expect(sent).toHaveLength(2);
		expect(sent[1].files[0]).toMatchObject({ expected: fingerprint(KODAS), content: KODAS.replace('Menu', 'Menu kami') });
	});

	it('gives up after three tries and says so', async () => {
		conflicts = 9;
		const response = await post({ page: '/', edits: [change] });
		expect(sent).toHaveLength(3);
		expect(await response.json()).toEqual({ version: null, before: null, saved: [], refused: [{ id: 'a', why: 'changed' }] });
	});

	it('a refused edit never loses the others', async () => {
		const response = await post({ page: '/', edits: [change, { id: 'b', at: place, tag: 'h1', change: { kind: 'style', set: { color: 'javascript:' }, screens: 'all' } }, { id: 'c', at: { path: '../secret.svelte', line: 1, column: 0 }, tag: 'h1', change: { kind: 'remove' } }] });
		expect(await response.json()).toMatchObject({ saved: ['a'], refused: [{ id: 'b', why: 'not_supported' }, { id: 'c', why: 'not_supported' }] });
	});

	it('takes nothing from another site, and nothing empty', async () => {
		expect((await post({ page: '/', edits: [change] }, 'https://evil.example')).status).toBe(403);
		expect((await post({ page: '/', edits: [] })).status).toBe(400);
		expect(apiFetch).not.toHaveBeenCalled();
	});

	it('says no the way the backend says no', async () => {
		apiFetch.mockImplementation(async (_event: unknown, path: string) => (path.endsWith('/edits') ? new Response('', { status: 402 }) : new Response(PAGE)));
		expect((await post({ page: '/', edits: [change] })).status).toBe(402);
	});
});
