import { describe, expect, it, vi } from 'vitest';

const PROJECT = '11111111-2222-3333-4444-555555555555';
const MEDIA = '22222222-3333-4444-5555-666666666666';

describe('public site media SvelteKit fallback route', () => {
	it('forwards Range on GET and preserves 206, Range, CORS, and CORP headers', async () => {
		const mod = await import('./+server');
		const fetch = vi.fn(async (_url: string | URL | Request, _init?: RequestInit) => new Response('0123', {
			status: 206,
			headers: {
				'content-type': 'video/mp4',
				'content-length': '4',
				'content-range': 'bytes 0-3/16',
				'accept-ranges': 'bytes',
				'access-control-allow-origin': '*',
				'cross-origin-resource-policy': 'cross-origin',
			},
		}));
		const res = await mod.GET({
			params: { projectId: PROJECT, mediaId: MEDIA, file: 'banner.mp4' },
			request: new Request(`http://localhost/hooks/sites/${PROJECT}/media/${MEDIA}/banner.mp4`, {
				headers: { range: 'bytes=0-3' },
			}),
			fetch,
		} as never);

		expect(res.status).toBe(206);
		expect(res.headers.get('content-range')).toBe('bytes 0-3/16');
		expect(res.headers.get('accept-ranges')).toBe('bytes');
		expect(res.headers.get('access-control-allow-origin')).toBe('*');
		expect(res.headers.get('cross-origin-resource-policy')).toBe('cross-origin');
		expect(await res.text()).toBe('0123');
		const [, init] = fetch.mock.calls[0];
		expect(new Headers(init?.headers).get('range')).toBe('bytes=0-3');
	});

	it('exports HEAD and returns empty body with headers', async () => {
		const mod = (await import('./+server')) as Record<string, (arg: never) => Promise<Response>>;
		expect(typeof mod.HEAD).toBe('function');
		const fetch = vi.fn(async (_url: string | URL | Request, _init?: RequestInit) => new Response(null, {
			status: 200,
			headers: {
				'content-type': 'video/mp4',
				'content-length': '16',
				'accept-ranges': 'bytes',
			},
		}));
		const res = await mod.HEAD({
			params: { projectId: PROJECT, mediaId: MEDIA, file: 'banner.mp4' },
			request: new Request(`http://localhost/hooks/sites/${PROJECT}/media/${MEDIA}/banner.mp4`, { method: 'HEAD' }),
			fetch,
		} as never);
		expect(res.status).toBe(200);
		expect(await res.text()).toBe('');
		expect(res.headers.get('content-length')).toBe('16');
		expect(res.headers.get('accept-ranges')).toBe('bytes');
		expect(res.headers.get('access-control-allow-origin')).toBe('*');
		expect(res.headers.get('cross-origin-resource-policy')).toBe('cross-origin');
		const [, init] = fetch.mock.calls[0];
		expect(init?.method).toBe('HEAD');
	});

	it('rejects invalid UUID params with 404', async () => {
		const mod = await import('./+server');
		const res = await mod.GET({
			params: { projectId: 'bad', mediaId: MEDIA, file: 'banner.mp4' },
			request: new Request('http://localhost/hooks/sites/bad/media/x/banner.mp4'),
			fetch: vi.fn(),
		} as never);
		expect(res.status).toBe(404);
	});
});
