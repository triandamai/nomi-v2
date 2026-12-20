import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiFetchMock = vi.fn();

vi.mock('$lib/server/api', () => ({
	apiFetch: apiFetchMock,
}));

const makeEvent = (params: Record<string, string>, init: { method?: string; body?: unknown; headers?: Record<string, string>; origin?: string } = {}) => {
	const url = new URL('https://app.nomi.local/projects/proj-1/comments');
	const headers = new Headers(init.headers);
	if (init.origin) headers.set('origin', init.origin);
	const request = new Request(url, {
		method: init.method ?? 'GET',
		headers,
		body: init.body !== undefined ? JSON.stringify(init.body) : undefined,
	});
	return {
		params,
		request,
		url,
		fetch: vi.fn(),
		cookies: { get: vi.fn(), set: vi.fn(), delete: vi.fn(), getAll: vi.fn(), serialize: vi.fn() },
		locals: {},
	} as unknown as Parameters<typeof import('./comments/+server').GET>[0];
};

describe('preview comments proxy routes', () => {
	beforeEach(() => {
		apiFetchMock.mockReset();
	});

	it('GET /comments proxies to /api/projects/:id/comments', async () => {
		const { GET } = await import('./comments/+server');
		apiFetchMock.mockResolvedValueOnce(
			new Response(JSON.stringify({ comments: [{ id: 'c1', body: 'Fix spacing' }] }), {
				status: 200,
				headers: { 'content-type': 'application/json' },
			}),
		);
		const res = await GET(makeEvent({ id: 'proj 1' }));
		expect(res.status).toBe(200);
		expect(apiFetchMock).toHaveBeenCalledWith(expect.anything(), '/api/projects/proj%201/comments');
		expect(await res.json()).toEqual({ comments: [{ id: 'c1', body: 'Fix spacing' }] });
	});

	it('POST /comments validates body, rejects cross-origin, and forwards payload', async () => {
		const { POST } = await import('./comments/+server');

		const badOrigin = await POST(
			makeEvent({ id: 'proj-1' }, { method: 'POST', body: { body: 'Hi' }, origin: 'https://evil.example' }),
		);
		expect(badOrigin.status).toBe(403);

		const emptyBody = await POST(
			makeEvent({ id: 'proj-1' }, { method: 'POST', body: { body: '   ' }, origin: 'https://app.nomi.local' }),
		);
		expect(emptyBody.status).toBe(400);

		apiFetchMock.mockResolvedValueOnce(
			new Response(JSON.stringify({ id: 'c2', body: 'Move CTA' }), {
				status: 201,
				headers: { 'content-type': 'application/json' },
			}),
		);
		const ok = await POST(
			makeEvent(
				{ id: 'proj-1' },
				{
					method: 'POST',
					origin: 'https://app.nomi.local',
					body: { route_path: '/home', x_pct: 25, y_pct: 50, body: 'Move CTA' },
				},
			),
		);
		expect(ok.status).toBe(201);
		expect(apiFetchMock).toHaveBeenCalledWith(
			expect.anything(),
			'/api/projects/proj-1/comments',
			expect.objectContaining({ method: 'POST' }),
		);
		const sentBody = JSON.parse(String(apiFetchMock.mock.calls[0][2].body));
		expect(sentBody).toEqual({ route_path: '/home', x_pct: 25, y_pct: 50, body: 'Move CTA' });
	});

	it('PATCH and DELETE /comments/[commentId] validate status and proxy cleanly', async () => {
		const { PATCH, DELETE } = await import('./comments/[commentId]/+server');

		const invalidStatus = await PATCH(
			makeEvent({ id: 'proj-1', commentId: 'c1' }, { method: 'PATCH', body: { status: 'closed' } }) as never,
		);
		expect(invalidStatus.status).toBe(400);

		apiFetchMock.mockResolvedValueOnce(
			new Response(JSON.stringify({ id: 'c1', status: 'resolved' }), {
				status: 200,
				headers: { 'content-type': 'application/json' },
			}),
		);
		const patched = await PATCH(
			makeEvent({ id: 'proj-1', commentId: 'c 1' }, { method: 'PATCH', body: { status: 'resolved' } }) as never,
		);
		expect(patched.status).toBe(200);
		expect(apiFetchMock).toHaveBeenCalledWith(
			expect.anything(),
			'/api/projects/proj-1/comments/c%201',
			expect.objectContaining({ method: 'PATCH' }),
		);

		apiFetchMock.mockResolvedValueOnce(new Response(null, { status: 204 }));
		const deleted = await DELETE(makeEvent({ id: 'proj-1', commentId: 'c 1' }, { method: 'DELETE' }) as never);
		expect(deleted.status).toBe(204);
		expect(apiFetchMock).toHaveBeenCalledWith(
			expect.anything(),
			'/api/projects/proj-1/comments/c%201',
			expect.objectContaining({ method: 'DELETE' }),
		);
	});

	it('POST /preview-screenshot streams image/png with no-store', async () => {
		const { POST } = await import('./preview-screenshot/+server');
		const pngBytes = new Uint8Array([137, 80, 78, 71]);
		apiFetchMock.mockResolvedValueOnce(
			new Response(pngBytes, {
				status: 200,
				headers: { 'content-type': 'image/png' },
			}),
		);
		const res = await POST(
			makeEvent({ id: 'proj-1' }, { method: 'POST', body: { route_path: '/pricing', viewport: 'mobile' } }) as never,
		);
		expect(res.status).toBe(200);
		expect(res.headers.get('content-type')).toBe('image/png');
		expect(res.headers.get('cache-control')).toBe('no-store');
		expect(apiFetchMock).toHaveBeenCalledWith(
			expect.anything(),
			'/api/projects/proj-1/preview-screenshot',
			expect.objectContaining({ method: 'POST' }),
		);
		expect(new Uint8Array(await res.arrayBuffer())).toEqual(pngBytes);
	});
});
