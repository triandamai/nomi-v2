import { describe, expect, it, vi } from 'vitest';
import type { Cookies } from '@sveltejs/kit';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const routes = {
	init: (await import('./init/+server')).POST,
	part: (await import('./part/+server')).POST,
	complete: (await import('./complete/+server')).POST,
	abort: (await import('./abort/+server')).POST,
};

const projectId = '11111111-2222-3333-4444-555555555555';
type Sent = { url: string; auth: string | null; headers: Headers; bytes: Uint8Array };

function call(step: keyof typeof routes, init: RequestInit & { origin?: string }, answer = () => Response.json({ ok: true })) {
	const sent: Sent[] = [];
	const fetchFn = vi.fn(async (input: RequestInfo | URL, request?: RequestInit) => {
		const headers = new Headers(request?.headers);
		sent.push({ url: String(input), auth: headers.get('authorization'), headers, bytes: new Uint8Array(await new Response(request?.body as BodyInit).arrayBuffer()) });
		return answer();
	}) as unknown as typeof fetch;
	const url = `https://app.nomi.test/projects/${projectId}/media/upload/${step}`;
	const request = new Request(url, { method: 'POST', ...init, headers: { origin: init.origin ?? 'https://app.nomi.test', ...(init.headers as Record<string, string>) } });
	const cookies = { get: () => undefined, set: () => {}, delete: () => {} } as unknown as Cookies;
	const response = routes[step]({ params: { id: projectId }, request, cookies, fetch: fetchFn, url: new URL(url), locals: { accessToken: 'tok' } } as never);
	return { sent, response };
}

describe('the routes that send a project file in parts', () => {
	it.each(['init', 'complete', 'abort'] as const)('passes the %s step’s JSON to the backend', async (step) => {
		const body = JSON.stringify({ upload_id: 'up-1', media_id: 'm-1', name: 'promo.mp4' });
		const { sent, response } = call(step, { headers: { 'content-type': 'application/json' }, body });
		expect((await response).status).toBe(200);
		expect(sent[0].url).toBe(`http://api.test/api/projects/${projectId}/media/upload/${step}`);
		expect(sent[0].auth).toBe('Bearer tok');
		expect(sent[0].headers.get('content-type')).toBe('application/json');
		expect(new TextDecoder().decode(sent[0].bytes)).toBe(body);
	});

	it('passes a part’s bytes and upload headers to the backend', async () => {
		const { sent, response } = call('part', {
			headers: { 'content-type': 'application/octet-stream', 'x-upload-id': 'up-1', 'x-part-number': '2', 'x-media-id': 'm-1', 'x-file-name': 'promo%20video.mp4' },
			body: new Uint8Array([1, 2, 3]),
		});
		expect((await response).status).toBe(200);
		expect(sent[0].url).toBe(`http://api.test/api/projects/${projectId}/media/upload/part`);
		expect(['x-upload-id', 'x-part-number', 'x-media-id', 'x-file-name'].map((name) => sent[0].headers.get(name))).toEqual(['up-1', '2', 'm-1', 'promo%20video.mp4']);
		expect(Array.from(sent[0].bytes)).toEqual([1, 2, 3]);
	});

	it('keeps the backend’s answer, a refusal included', async () => {
		const { response } = call('init', { body: '{}' }, () => new Response('files can be at most 500 MB', { status: 413 }));
		expect((await response).status).toBe(413);
	});

	it('refuses a request from another site', async () => {
		const { sent, response } = call('part', { origin: 'https://evil.test', body: new Uint8Array([1]) });
		expect((await response).status).toBe(403);
		expect(sent).toHaveLength(0);
	});
});
