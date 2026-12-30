import { describe, expect, it, vi } from 'vitest';
import type { Cookies } from '@sveltejs/kit';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { POST } = await import('./+server');

function cookieJar(initial: Record<string, string>) {
	const jar = new Map(Object.entries(initial));
	const cookies = {
		get: (name: string) => jar.get(name),
		set: (name: string, value: string) => void jar.set(name, value),
		delete: (name: string) => void jar.delete(name),
	} as unknown as Cookies;
	return { jar, cookies };
}

describe('POST /projects/[id]/media/upload', () => {
	const projectId = '11111111-2222-3333-4444-555555555555';

	it('buffers binary body, forwards headers, and retries with identical bytes after 401 refresh', async () => {
		const payload = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);
		const uploads: { auth: string | null; contentType: string | null; fileName: string | null; folder: string | null; bytes: Uint8Array }[] = [];
		const fetchFn = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = String(input);
			if (url.endsWith('/api/auth/refresh')) {
				return Response.json({ access_token: 'fresh-tok' });
			}
			const headers = new Headers(init?.headers);
			const bytes = new Uint8Array(await new Response(init?.body as BodyInit).arrayBuffer());
			uploads.push({
				auth: headers.get('authorization'),
				contentType: headers.get('content-type'),
				fileName: headers.get('x-file-name'),
				folder: headers.get('x-folder-path'),
				bytes,
			});
			if (uploads.length === 1) return new Response(null, { status: 401 });
			return Response.json({ id: 'm1' }, { status: 201 });
		}) as unknown as typeof fetch;

		const { jar, cookies } = cookieJar({ access_token: 'stale-tok', refresh_token: 'ref-1' });
		const request = new Request(`https://app.nomi.test/projects/${projectId}/media/upload`, {
			method: 'POST',
			headers: {
				origin: 'https://app.nomi.test',
				'content-type': 'image/png',
				'x-file-name': 'hero%20banner.png',
				'x-folder-path': 'photos',
			},
			body: payload,
		});
		const response = await POST({
			params: { id: projectId },
			request,
			cookies,
			fetch: fetchFn,
			url: new URL(request.url),
			locals: { accessToken: 'stale-tok' },
		} as Parameters<typeof POST>[0]);

		expect(response.status).toBe(201);
		expect(await response.json()).toEqual({ id: 'm1' });
		expect(uploads).toHaveLength(2);
		expect(uploads[0].auth).toBe('Bearer stale-tok');
		expect(uploads[1].auth).toBe('Bearer fresh-tok');
		expect(uploads[1].contentType).toBe('image/png');
		expect(uploads[1].fileName).toBe('hero%20banner.png');
		expect(uploads[1].folder).toBe('photos');
		expect(Array.from(uploads[0].bytes)).toEqual(Array.from(payload));
		expect(Array.from(uploads[1].bytes)).toEqual(Array.from(payload));
		expect(jar.get('access_token')).toBe('fresh-tok');
	});

	it('returns 403 for cross-origin requests and 401 without redirecting when signed out', async () => {
		const fetchFn = vi.fn(async () => new Response(null, { status: 401 })) as unknown as typeof fetch;
		const { cookies } = cookieJar({});

		const crossOrigin = new Request(`https://app.nomi.test/projects/${projectId}/media/upload`, {
			method: 'POST',
			headers: { origin: 'https://evil.test' },
			body: new Uint8Array([1, 2, 3]),
		});
		const forbidden = await POST({
			params: { id: projectId },
			request: crossOrigin,
			cookies,
			fetch: fetchFn,
			url: new URL(crossOrigin.url),
			locals: {},
		} as Parameters<typeof POST>[0]);
		expect(forbidden.status).toBe(403);

		const signedOut = new Request(`https://app.nomi.test/projects/${projectId}/media/upload`, {
			method: 'POST',
			headers: { origin: 'https://app.nomi.test', 'content-type': 'image/png' },
			body: new Uint8Array([1, 2, 3]),
		});
		const unauthorized = await POST({
			params: { id: projectId },
			request: signedOut,
			cookies,
			fetch: fetchFn,
			url: new URL(signedOut.url),
			locals: {},
		} as Parameters<typeof POST>[0]);
		expect(unauthorized.status).toBe(401);
	});
});
