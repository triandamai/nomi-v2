import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Cookies } from '@sveltejs/kit';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { apiFetch, authenticate, SIGN_IN_PATH } = await import('./api');

function jwt(exp: number): string {
	const part = (value: object) => Buffer.from(JSON.stringify(value)).toString('base64url');
	return `${part({ alg: 'HS256' })}.${part({ exp })}.sig`;
}

/** Cookies as SvelteKit keeps them for one request. */
function cookieJar(initial: Record<string, string>) {
	const jar = new Map(Object.entries(initial));
	const cookies = {
		get: (name: string) => jar.get(name),
		set: (name: string, value: string) => void jar.set(name, value),
		delete: (name: string) => void jar.delete(name),
	} as unknown as Cookies;
	return { jar, cookies };
}

type Call = { url: string; authorization: string | null; body?: string };

/** A fake backend: accepts `validToken`, refreshes to `refreshTo` (or 401s when null). */
function backend(options: { validToken: string; refreshTo: string | null }) {
	const calls: Call[] = [];
	const fetchFn = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
		const url = String(input);
		const headers = new Headers(init?.headers);
		calls.push({ url, authorization: headers.get('authorization'), body: init?.body as string | undefined });
		if (url.endsWith('/api/auth/refresh')) {
			return options.refreshTo
				? Response.json({ access_token: options.refreshTo })
				: new Response(null, { status: 401 });
		}
		await new Promise((resolve) => setTimeout(resolve, 5));
		return headers.get('authorization') === `Bearer ${options.validToken}` ? Response.json({ ok: true }) : new Response(null, { status: 401 });
	});
	return { calls, fetch: fetchFn as unknown as typeof fetch };
}

let soon: number;
beforeEach(() => {
	soon = Math.floor(Date.now() / 1000) + 3600;
});

describe('apiFetch', () => {
	it('calls the backend as the person, with JSON', async () => {
		const api = backend({ validToken: 'a1', refreshTo: null });
		const { cookies } = cookieJar({ access_token: 'a1' });
		const response = await apiFetch({ fetch: api.fetch, cookies, locals: { accessToken: 'a1' } }, '/api/profile');
		expect(response.status).toBe(200);
		expect(api.calls).toEqual([{ url: 'http://api.test/api/profile', authorization: 'Bearer a1', body: undefined }]);
	});

	it('refreshes an expired token once and retries', async () => {
		const api = backend({ validToken: 'a2', refreshTo: 'a2' });
		const { jar, cookies } = cookieJar({ access_token: 'a1', refresh_token: 'r1' });
		const response = await apiFetch({ fetch: api.fetch, cookies, locals: { accessToken: 'a1' } }, '/api/profile');
		expect(response.status).toBe(200);
		expect(api.calls.map((call) => [call.url, call.authorization])).toEqual([
			['http://api.test/api/profile', 'Bearer a1'],
			['http://api.test/api/auth/refresh', null],
			['http://api.test/api/profile', 'Bearer a2'],
		]);
		expect(jar.get('access_token')).toBe('a2');
		expect(jar.get('refresh_token')).toBe('r1');
	});

	it('refreshes only once when a page load makes several calls at the same time', async () => {
		const api = backend({ validToken: 'a2', refreshTo: 'a2' });
		const { cookies } = cookieJar({ access_token: 'a1', refresh_token: 'r1' });
		const event = { fetch: api.fetch, cookies, locals: { accessToken: 'a1' } };
		const responses = await Promise.all(['/api/profile', '/api/preferences', '/api/agents', '/api/usage/brief', '/api/notifications/unread'].map((path) => apiFetch(event, path)));
		expect(responses.map((response) => response.status)).toEqual([200, 200, 200, 200, 200]);
		expect(api.calls.filter((call) => call.url.endsWith('/api/auth/refresh'))).toHaveLength(1);
	});

	it('signs the person out when the refresh token is refused too', async () => {
		const api = backend({ validToken: 'never', refreshTo: null });
		const { jar, cookies } = cookieJar({ access_token: 'a1', refresh_token: 'r1' });
		await expect(apiFetch({ fetch: api.fetch, cookies, locals: { accessToken: 'a1' } }, '/api/profile')).rejects.toMatchObject({
			status: 303,
			location: SIGN_IN_PATH,
		});
		expect(jar.has('access_token')).toBe(false);
		expect(jar.has('refresh_token')).toBe(false);
	});

	it('preserves Headers instances and lowercase content-type without duplicating application/json', async () => {
		const seen: Headers[] = [];
		const fetchFn = vi.fn(async (_input: RequestInfo | URL, init?: RequestInit) => {
			seen.push(new Headers(init?.headers));
			return Response.json({ ok: true });
		}) as unknown as typeof fetch;
		const { cookies } = cookieJar({ access_token: 'a1' });

		await apiFetch(
			{ fetch: fetchFn, cookies, locals: { accessToken: 'a1' } },
			'/api/projects/p1/media/upload',
			{
				method: 'POST',
				headers: new Headers({ 'content-type': 'image/png', 'x-file-name': 'a.png', 'x-folder-path': 'photos' }),
				body: new Uint8Array([1, 2, 3]),
			},
		);
		expect(seen[0].get('content-type')).toBe('image/png');
		expect(seen[0].get('x-file-name')).toBe('a.png');
		expect(seen[0].get('x-folder-path')).toBe('photos');
		expect(seen[0].get('authorization')).toBe('Bearer a1');

		await apiFetch(
			{ fetch: fetchFn, cookies, locals: { accessToken: 'a1' } },
			'/api/projects/p1/media/upload',
			{
				method: 'POST',
				headers: { 'content-type': 'image/webp' },
				body: new Uint8Array([4, 5, 6]),
			},
		);
		expect(seen[1].get('content-type')).toBe('image/webp');
	});
});

function cutOff(contentType: string) {
	return new Response(
		new ReadableStream({
			start(controller) {
				controller.enqueue(new TextEncoder().encode('{"projects":['));
				setTimeout(() => controller.error(new DOMException('The operation was aborted due to timeout', 'TimeoutError')), 5);
			},
		}),
		{ headers: { 'content-type': contentType } },
	);
}

describe('apiFetch when the answer stops halfway', () => {
	const event = (answer: Response) => ({ fetch: (async () => answer) as unknown as typeof fetch, cookies: cookieJar({ access_token: 'a1' }).cookies, locals: { accessToken: 'a1' } });

	it('fails the read itself, so a page can say it could not load', async () => {
		await expect(apiFetch(event(cutOff('application/json')), '/api/projects')).rejects.toMatchObject({ name: 'TimeoutError' });
	});

	it('hands a file over as it arrives, without waiting for the end', async () => {
		const response = await apiFetch(event(cutOff('application/zip')), '/api/projects/p1/export');
		expect(response.status).toBe(200);
		await expect(response.arrayBuffer()).rejects.toMatchObject({ name: 'TimeoutError' });
	});

	it('keeps the status and headers of a whole answer', async () => {
		const response = await apiFetch(event(Response.json({ projects: [] }, { status: 206, headers: { 'x-total': '3' } })), '/api/projects');
		expect([response.status, response.headers.get('x-total'), await response.json()]).toEqual([206, '3', { projects: [] }]);
	});
});

describe('apiFetch for things a signed-out visitor may load too', () => {
	it('hands the 401 back instead of sending them to sign in', async () => {
		const api = backend({ validToken: 'never', refreshTo: null });
		const { jar, cookies } = cookieJar({});
		const response = await apiFetch({ fetch: api.fetch, cookies, locals: {} }, '/api/avatars/u1/a.png', undefined, { signedOut: 'return' });
		expect(response.status).toBe(401);
		expect(jar.size).toBe(0);
	});
});

describe('authenticate', () => {
	it('uses a token that is still good, without asking the backend', async () => {
		const api = backend({ validToken: 'x', refreshTo: 'unused' });
		const token = jwt(soon);
		const { cookies } = cookieJar({ access_token: token, refresh_token: 'r1' });
		const locals: App.Locals = {};
		await authenticate({ fetch: api.fetch, cookies, locals });
		expect(locals.accessToken).toBe(token);
		expect(api.calls).toEqual([]);
	});

	it('refreshes a token about to expire (or gone) before the page loads', async () => {
		const api = backend({ validToken: 'x', refreshTo: 'fresh' });
		const sessions: Record<string, string>[] = [{ access_token: jwt(Math.floor(Date.now() / 1000) + 10), refresh_token: 'r1' }, { refresh_token: 'r1' }];
		for (const initial of sessions) {
			const { cookies } = cookieJar(initial);
			const locals: App.Locals = {};
			await authenticate({ fetch: api.fetch, cookies, locals });
			expect(locals.accessToken).toBe('fresh');
		}
	});

	it('leaves a signed-out visitor signed out', async () => {
		const api = backend({ validToken: 'x', refreshTo: 'unused' });
		const { cookies } = cookieJar({});
		const locals: App.Locals = {};
		await authenticate({ fetch: api.fetch, cookies, locals });
		expect(locals.accessToken).toBeUndefined();
		expect(api.calls).toEqual([]);
	});
});

describe('apiFetch for a file', () => {
	const event = (answer: (signal: AbortSignal | undefined) => Promise<Response>) => ({
		fetch: ((_: unknown, init?: RequestInit) => answer(init?.signal ?? undefined)) as unknown as typeof fetch,
		cookies: cookieJar({ access_token: 'a1' }).cookies,
		locals: { accessToken: 'a1' },
	});
	const whenStopped = (signal: AbortSignal | undefined) => new Promise<Response>((_, reject) => signal?.addEventListener('abort', () => reject(signal.reason)));

	beforeEach(() => {
		vi.useFakeTimers();
		vi.spyOn(AbortSignal, 'timeout').mockImplementation((ms) => {
			const stop = new AbortController();
			setTimeout(() => stop.abort(new DOMException('The operation was aborted due to timeout', 'TimeoutError')), ms);
			return stop.signal;
		});
	});
	afterEach(() => {
		vi.restoreAllMocks();
		vi.useRealTimers();
	});

	it('waits for a slow file past the limit a page read has, and never cuts off its download', async () => {
		let sent: AbortSignal | undefined;
		const asked = apiFetch(
			event(async (signal) => {
				sent = signal;
				await new Promise((resolve) => setTimeout(resolve, 20_000));
				return new Response('video', { headers: { 'content-type': 'video/mp4' } });
			}),
			'/api/attachments/f1/content',
			undefined,
			{ file: true },
		);
		await vi.advanceTimersByTimeAsync(20_000);
		const response = await asked;
		await vi.advanceTimersByTimeAsync(600_000);
		expect(sent?.aborted).toBe(false);
		expect(await response.text()).toBe('video');
	});

	it('answers that the file took too long, with the reason in the log, when it never starts', async () => {
		const log = vi.spyOn(console, 'error').mockImplementation(() => {});
		const asked = apiFetch(event(whenStopped), '/api/attachments/f1/content', undefined, { file: true });
		await vi.advanceTimersByTimeAsync(60_000);
		expect((await asked).status).toBe(504);
		expect(log).toHaveBeenCalledExactlyOnceWith(expect.stringContaining('/api/attachments/f1/content'));
		log.mockRestore();
	});

	it('still reports any other failure as it was', async () => {
		await expect(apiFetch(event(async () => Promise.reject(new TypeError('fetch failed'))), '/api/attachments/f1/content', undefined, { file: true })).rejects.toThrow('fetch failed');
	});
});

describe('apiFetch per-request deduplication and concurrency', () => {
	it('deduplicates concurrent GET reads for the same path within one request', async () => {
		const api = backend({ validToken: 'a1', refreshTo: null });
		const { cookies } = cookieJar({ access_token: 'a1' });
		const event = { fetch: api.fetch, cookies, locals: { accessToken: 'a1' } };

		const [first, second] = await Promise.all([apiFetch(event, '/api/projects'), apiFetch(event, '/api/projects')]);
		expect(await first.json()).toEqual({ ok: true });
		expect(await second.json()).toEqual({ ok: true });
		expect(api.calls.filter((call) => call.url.endsWith('/api/projects'))).toHaveLength(1);
	});

	it('clears cached GETs on the same request after a mutation, does not cache non-ok answers, and allows sequential /api/projects re-reads', async () => {
		let onboardingCount = 0;
		let projectsCount = 0;
		const fetchFn = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = String(input);
			if ((init?.method ?? 'GET') === 'POST') return Response.json({ saved: true });
			if (url.endsWith('/api/projects')) {
				projectsCount += 1;
				return Response.json({ version: projectsCount });
			}
			onboardingCount += 1;
			if (onboardingCount === 1) return new Response('', { status: 503 });
			return Response.json({ version: onboardingCount });
		}) as unknown as typeof fetch;
		const { cookies } = cookieJar({ access_token: 'a1' });
		const event = { fetch: fetchFn, cookies, locals: { accessToken: 'a1' } };

		expect((await apiFetch(event, '/api/onboarding')).status).toBe(503);
		expect(await (await apiFetch(event, '/api/onboarding')).json()).toEqual({ version: 2 });
		expect(await (await apiFetch(event, '/api/onboarding')).json()).toEqual({ version: 2 });

		await apiFetch(event, '/api/onboarding', { method: 'POST', body: '{}' });
		expect(await (await apiFetch(event, '/api/onboarding')).json()).toEqual({ version: 3 });

		expect(await (await apiFetch(event, '/api/projects')).json()).toEqual({ version: 1 });
		expect(await (await apiFetch(event, '/api/projects')).json()).toEqual({ version: 2 });
	});

	it('caps concurrent outbound fetches per request at 6 and runs high-priority reads ahead of normal queued ones', async () => {
		let inFlight = 0;
		let peak = 0;
		const started: string[] = [];
		const releases: Array<() => void> = [];
		const fetchFn = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			started.push(new URL(url).pathname);
			inFlight += 1;
			peak = Math.max(peak, inFlight);
			await new Promise<void>((resolve) => releases.push(resolve));
			inFlight -= 1;
			return Response.json({ ok: true });
		}) as unknown as typeof fetch;
		const { cookies } = cookieJar({ access_token: 'a1' });
		const event = { fetch: fetchFn, cookies, locals: { accessToken: 'a1' } };

		const batch = [
			apiFetch(event, '/api/r1'),
			apiFetch(event, '/api/r2'),
			apiFetch(event, '/api/r3'),
			apiFetch(event, '/api/r4'),
			apiFetch(event, '/api/r5'),
			apiFetch(event, '/api/r6'),
			apiFetch(event, '/api/normal-queued'),
			apiFetch(event, '/api/high-queued', undefined, { priority: 'high' }),
		];

		const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
		await flush();
		expect(peak).toBe(6);
		expect(started).toHaveLength(6);

		releases.shift()?.();
		await flush();
		expect(started[6]).toBe('/api/high-queued');

		while (releases.length > 0) {
			releases.shift()?.();
			await flush();
		}
		await Promise.all(batch);
		expect(peak).toBe(6);
		expect(started).toContain('/api/normal-queued');
	});

	it('starts the SSR read timeout only after a queued request acquires a connection slot', async () => {
		vi.useFakeTimers();
		vi.spyOn(AbortSignal, 'timeout').mockImplementation((ms) => {
			const stop = new AbortController();
			setTimeout(() => stop.abort(new DOMException('The operation was aborted due to timeout', 'TimeoutError')), ms);
			return stop.signal;
		});
		try {
			const fetchFn = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
				const path = new URL(String(input)).pathname;
				const delay = path === '/api/queued' ? 5_000 : 5_000;
				return await new Promise<Response>((resolve, reject) => {
					const onAbort = () => reject(init?.signal?.reason);
					if (init?.signal?.aborted) return onAbort();
					init?.signal?.addEventListener('abort', onAbort, { once: true });
					setTimeout(() => {
						init?.signal?.removeEventListener('abort', onAbort);
						resolve(Response.json({ path }));
					}, delay);
				});
			}) as unknown as typeof fetch;
			const { cookies } = cookieJar({ access_token: 'a1' });
			const event = { fetch: fetchFn, cookies, locals: { accessToken: 'a1' } };

			const calls = [
				apiFetch(event, '/api/s1'),
				apiFetch(event, '/api/s2'),
				apiFetch(event, '/api/s3'),
				apiFetch(event, '/api/s4'),
				apiFetch(event, '/api/s5'),
				apiFetch(event, '/api/s6'),
				apiFetch(event, '/api/queued'),
			];

			await vi.advanceTimersByTimeAsync(10_500);
			const responses = await Promise.all(calls);
			expect(responses.map((r) => r.status)).toEqual([200, 200, 200, 200, 200, 200, 200]);
		} finally {
			vi.restoreAllMocks();
			vi.useRealTimers();
		}
	});

	it('logs the failing path and reason when an SSR read returns 5xx or times out', async () => {
		const log = vi.spyOn(console, 'error').mockImplementation(() => {});
		try {
			const { cookies } = cookieJar({ access_token: 'a1' });
			const fail503 = { fetch: (async () => new Response('', { status: 503 })) as unknown as typeof fetch, cookies, locals: { accessToken: 'a1' } };
			await apiFetch(fail503, '/api/sessions/s1/messages?limit=50');
			expect(log).toHaveBeenCalledWith(expect.stringContaining('/api/sessions/s1/messages'));
			expect(log).toHaveBeenCalledWith(expect.stringContaining('503'));
			expect(log.mock.calls[0]?.[0]).not.toContain('limit=50');

			log.mockClear();
			const failTimeout = {
				fetch: (async () => Promise.reject(new DOMException('timed out', 'TimeoutError'))) as unknown as typeof fetch,
				cookies,
				locals: { accessToken: 'a1' },
			};
			await expect(apiFetch(failTimeout, '/api/projects/p1')).rejects.toMatchObject({ name: 'TimeoutError' });
			expect(log).toHaveBeenCalledWith(expect.stringContaining('/api/projects/p1'));
			expect(log).toHaveBeenCalledWith(expect.stringContaining('TimeoutError'));
		} finally {
			log.mockRestore();
		}
	});
});

