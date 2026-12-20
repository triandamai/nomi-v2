import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const pageMod = await import('./+page.server');
const statusMod = await import('./status/+server');
const runMod = await import('./run/+server');

describe('admin storage migration server routes', () => {
	it('loads migration status for the page', async () => {
		const payload = {
			can_manage: true,
			current_s3: { configured: true, bucket: 'new-bucket', region: 'us-east-1', endpoint_url: null, public_url_base: null },
			job: null,
		};
		const api = fakeBackend(() => json(payload));
		const event = fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } });

		const loaded = await pageMod.load(event as never);
		expect(loaded).toEqual({ status: { ok: true, data: payload } });
		expect(api.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/admin/storage/migration/status' });
	});

	it('proxies GET /status and forwards errors cleanly', async () => {
		const okApi = fakeBackend(() => json({ can_manage: false, current_s3: { configured: false, bucket: null, region: null, endpoint_url: null, public_url_base: null }, job: null }));
		const okRes = await statusMod.GET(fakeEvent({ fetch: okApi.fetch, locals: { accessToken: 't' } }) as never);
		expect(okRes.status).toBe(200);

		const errApi = fakeBackend(() => json({ error: 'service busy' }, 503));
		const errRes = await statusMod.GET(fakeEvent({ fetch: errApi.fetch, locals: { accessToken: 't' } }) as never);
		expect(errRes.status).toBe(503);
		expect(await errRes.json()).toEqual({ error: 'service busy' });
	});

	it('dispatches whitelisted migration ops and rejects unknown ops with 400', async () => {
		for (const op of ['test', 'scan', 'start', 'cancel', 'clear'] as const) {
			const api = fakeBackend(() => json({ ok: true, op }, op === 'start' ? 202 : 200));
			const base = fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } });
			const request = new Request('http://localhost/admin/storage/migration/run', {
				method: 'POST',
				body: JSON.stringify({ op, payload: { marker: op } }),
			});
			const res = await runMod.POST({ ...base, request } as never);
			expect(res.status).toBe(op === 'start' ? 202 : 200);
			expect(api.calls[0]).toMatchObject({
				method: 'POST',
				url: `http://api.test/api/admin/storage/migration/${op}`,
				body: { marker: op },
			});
		}

		const evilApi = fakeBackend(() => json({}));
		const base = fakeEvent({ fetch: evilApi.fetch, locals: { accessToken: 't' } });
		const request = new Request('http://localhost/admin/storage/migration/run', {
			method: 'POST',
			body: JSON.stringify({ op: '../configuration', payload: {} }),
		});
		const badRes = await runMod.POST({ ...base, request } as never);
		expect(badRes.status).toBe(400);
		expect(evilApi.calls).toEqual([]);
	});

	it('forwards backend validation errors from run POST', async () => {
		const api = fakeBackend(() => new Response('Source and destination must differ.', { status: 422 }));
		const base = fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } });
		const request = new Request('http://localhost/admin/storage/migration/run', {
			method: 'POST',
			body: JSON.stringify({ op: 'scan', payload: {} }),
		});
		const res = await runMod.POST({ ...base, request } as never);
		expect(res.status).toBe(422);
		expect(await res.json()).toEqual({ error: 'Source and destination must differ.' });
	});
});
