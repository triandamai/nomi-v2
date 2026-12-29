import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const route = await import('./+server');
const check = await import('./check/+server');

const overview = {
	available: true,
	role: 'admin',
	url: 'https://warung-kopi.apps.nomi.build',
	publishes: [],
	backend_setup: null,
	unpublished_changes: 1,
};

const cancelledPublish = {
	id: '550e8400-e29b-41d4-a716-446655440000',
	environment: 'production',
	status: 'cancelled',
	url: null,
	error: null,
	version: 4,
	rollback_of: null,
	rollback_of_version: null,
	can_roll_back: false,
	created_by: 'Mario',
	started_by_agent: null,
	created_at: '2026-12-18T10:00:00Z',
	finished_at: '2026-12-18T10:00:12Z',
	is_live: false,
};

const asking = (body: unknown, origin = 'http://localhost') => new Request('http://localhost/projects/p1/deploy', { method: 'POST', headers: { origin, 'content-type': 'application/json' }, body: JSON.stringify(body) });
const from = (api: ReturnType<typeof fakeBackend>, request?: Request) => ({ ...fakeEvent({ url: 'http://localhost/projects/p1/deploy', params: { id: 'p1' }, locals: { accessToken: 'tok' }, fetch: api.fetch }), ...(request && { request }) }) as never;

describe('project deploy proxy (/projects/[id]/deploy)', () => {
	describe('POST', () => {
		it('publishes with the chosen tables, and passes on what the backend says', async () => {
			const check = { ready: false, items: [], data: { first_publish: true, tables: [] } };
			const api = fakeBackend(() => json({ error: 'check_failed', check, fixing: true }, 409));
			const response = await route.POST(from(api, asking({ data_tables: ['menu', 7], other: 1 })));
			expect(api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/projects/p1/deploy/publish', body: { data_tables: ['menu'] } });
			expect(response.status).toBe(409);
			expect(await response.json()).toEqual({ error: 'check_failed', check, fixing: true });
		});

		it('turns a plain refusal into something the page can read', async () => {
			const api = fakeBackend(() => new Response("there's nothing to publish yet", { status: 422 }));
			const response = await route.POST(from(api, asking(null)));
			expect([response.status, await response.json()]).toEqual([422, { error: "there's nothing to publish yet" }]);
		});

		it.each(['<!DOCTYPE html><html><title>nomi.build | 524: A timeout occurred</title></html>', '<html><head><title>503 Service Temporarily Unavailable</title></head></html>', 'error code: 524'])('never passes on a page from the network in between: %s', async (page) => {
			const api = fakeBackend(() => new Response(page, { status: 524 }));
			const response = await route.POST(from(api, asking(null)));
			expect(await response.json()).toEqual({ error: '' });
			expect(response.status).toBe(502);
		});

		it('refuses another site', async () => {
			const api = fakeBackend(() => json({}));
			expect((await route.POST(from(api, asking({}, 'https://evil.test')))).status).toBe(403);
			expect(api.calls).toHaveLength(0);
		});
	});

	describe('GET check', () => {
		it('passes the check on, whatever it says', async () => {
			const api = fakeBackend(() => json({ ready: true }, 200));
			expect(await (await check.GET(from(api))).json()).toEqual({ ready: true });
			expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/deploy/check');
			expect((await check.GET(from(fakeBackend(() => new Response('no answer', { status: 502 }))))).status).toBe(502);
		});
	});

	describe('GET', () => {
		it('returns the deploy overview from the backend', async () => {
			const api = fakeBackend(() => json(overview));
			const response = await route.GET(
				fakeEvent({
					url: 'http://localhost/projects/p1/deploy',
					params: { id: 'p1' },
					locals: { accessToken: 'tok' },
					fetch: api.fetch,
				}) as never,
			);
			expect(response.status).toBe(200);
			expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/deploy');
			expect(await response.json()).toEqual(overview);
		});

		it('returns 503 when the deploy overview cannot be loaded', async () => {
			const api = fakeBackend(() => 'unreachable');
			const response = await route.GET(
				fakeEvent({
					url: 'http://localhost/projects/p1/deploy',
					params: { id: 'p1' },
					locals: { accessToken: 'tok' },
					fetch: api.fetch,
				}) as never,
			);
			expect(response.status).toBe(503);
		});
	});

	describe('DELETE', () => {
		it('cancels a running publish via publishId query parameter', async () => {
			const api = fakeBackend(() => json(cancelledPublish, 200));
			const base = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: api.fetch,
			});
			const response = await route.DELETE({
				...base,
				request: new Request(base.url, { method: 'DELETE' }),
			} as never);

			expect(response.status).toBe(200);
			expect(api.calls).toHaveLength(1);
			expect(api.calls[0].method).toBe('DELETE');
			expect(api.calls[0].url).toBe(
				`http://api.test/api/projects/p1/deploy/publishes/${cancelledPublish.id}`,
			);
			expect(await response.json()).toEqual(cancelledPublish);
		});

		it('accepts publishId from JSON body and passes through 204', async () => {
			const api = fakeBackend(() => new Response(null, { status: 204 }));
			const base = fakeEvent({
				url: 'http://localhost/projects/p1/deploy',
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: api.fetch,
			});
			const response = await route.DELETE({
				...base,
				request: new Request(base.url, {
					method: 'DELETE',
					headers: { 'content-type': 'application/json' },
					body: JSON.stringify({ publishId: 'pub-42' }),
				}),
			} as never);

			expect(response.status).toBe(204);
			expect(api.calls[0].method).toBe('DELETE');
			expect(api.calls[0].url).toBe('http://api.test/api/projects/p1/deploy/publishes/pub-42');
		});

		it('returns 400 when publishId is missing or invalid without calling backend', async () => {
			const api = fakeBackend(() => json(cancelledPublish, 200));

			for (const url of [
				'http://localhost/projects/p1/deploy',
				'http://localhost/projects/p1/deploy?publishId=',
				'http://localhost/projects/p1/deploy?publishId=..%2Fother',
				'http://localhost/projects/p1/deploy?publishId=a%2Fb',
				'http://localhost/projects/p1/deploy?publishId=bad%20id',
			]) {
				const base = fakeEvent({
					url,
					params: { id: 'p1' },
					locals: { accessToken: 'tok' },
					fetch: api.fetch,
				});
				const response = await route.DELETE({
					...base,
					request: new Request(base.url, { method: 'DELETE' }),
				} as never);

				expect(response.status).toBe(400);
				const body = (await response.json()) as { error?: string };
				expect(body.error).toBeTruthy();
				expect(body.error).not.toMatch(/\b400\b/);
			}

			expect(api.calls).toHaveLength(0);
		});

		it('returns a clean 409 error when backend says the publish already finished', async () => {
			const api = fakeBackend(() => new Response('the publish already finished', { status: 409 }));
			const base = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: api.fetch,
			});
			const response = await route.DELETE({
				...base,
				request: new Request(base.url, { method: 'DELETE' }),
			} as never);

			expect(response.status).toBe(409);
			const body = (await response.json()) as { error?: string };
			expect(body.error).toBe('This publish already finished.');
		});

		it('returns clean human errors for 403 and 404 refusals', async () => {
			const forbiddenApi = fakeBackend(() => new Response('only admins', { status: 403 }));
			const forbiddenBase = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: forbiddenApi.fetch,
			});
			const forbiddenRes = await route.DELETE({
				...forbiddenBase,
				request: new Request(forbiddenBase.url, { method: 'DELETE' }),
			} as never);
			expect(forbiddenRes.status).toBe(403);
			expect((await forbiddenRes.json()).error).toBe('Only a project admin can stop a publish.');

			const missingApi = fakeBackend(() => new Response('publish not found', { status: 404 }));
			const missingBase = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: missingApi.fetch,
			});
			const missingRes = await route.DELETE({
				...missingBase,
				request: new Request(missingBase.url, { method: 'DELETE' }),
			} as never);
			expect(missingRes.status).toBe(404);
			expect((await missingRes.json()).error).toBe("We couldn't find that publish.");
		});

		it('returns 502 with a clean error when the backend cannot be reached', async () => {
			const api = fakeBackend(() => 'unreachable');
			const base = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: api.fetch,
			});
			const response = await route.DELETE({
				...base,
				request: new Request(base.url, { method: 'DELETE' }),
			} as never);

			expect(response.status).toBe(502);
			const body = (await response.json()) as { error?: string };
			expect(body.error).toBe("Couldn't reach Nomi to stop this publish. Try again in a moment.");
		});

		it('returns a clean human message without raw backend text on 500 errors', async () => {
			const api = fakeBackend(() => new Response('sqlx::Error: connection pool timed out', { status: 500 }));
			const base = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'tok' },
				fetch: api.fetch,
			});
			const response = await route.DELETE({
				...base,
				request: new Request(base.url, { method: 'DELETE' }),
			} as never);

			expect(response.status).toBe(500);
			const body = (await response.json()) as { error?: string };
			expect(body.error).toBe("Couldn't stop this publish right now. Try again in a moment.");
			expect(body.error).not.toContain('sqlx');
		});

		it('rethrows sign-in redirects when the session cannot be renewed', async () => {
			const api = fakeBackend(() => new Response('unauthorized', { status: 401 }));
			const base = fakeEvent({
				url: `http://localhost/projects/p1/deploy?publishId=${cancelledPublish.id}`,
				params: { id: 'p1' },
				locals: { accessToken: 'expired' },
				fetch: api.fetch,
			});
			const err = await thrown(() =>
				route.DELETE({
					...base,
					request: new Request(base.url, { method: 'DELETE' }),
				} as never),
			);
			expect(err).toMatchObject({ status: 303, location: '/sign-in' });
		});
	});
});
