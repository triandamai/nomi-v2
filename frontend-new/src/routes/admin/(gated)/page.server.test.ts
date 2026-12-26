import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

const dashboard = { total_users: 3, tokens_today: 150, tokens_all_time: 425, running_agents: 1, sandbox: { running: 2, starting: 3, error: 1, minutes_this_month: 90 } };
const now = { first_word_seconds: { half: 3.4, slowest: 9 }, waiting: [{ lane: 'chat', people: 0, longest_seconds: 0 }, { lane: 'build', people: 2, longest_seconds: 41 }], refused: [{ provider: 'anthropic', refused: 5 }], sandboxes: { free: 4, in_use: 2, waiting: 0 }, connections: { in_use: 38, most: 400 } };
const run = (answer: Parameters<typeof fakeBackend>[0]) => {
	const api = fakeBackend(answer);
	return { api, result: () => load(fakeEvent({ url: 'http://localhost/admin', fetch: api.fetch, locals: { accessToken: 't' } }) as never) };
};

describe('the overview', () => {
	it('shows the dashboard’s numbers, sandboxes included', async () => {
		const { api, result } = run((call) => json(call.url.endsWith('/metrics') ? now : dashboard));
		expect(await result()).toEqual({ dashboard: { ok: true, data: dashboard }, now });
		expect(api.calls.map((call) => call.url)).toEqual(['http://api.test/api/admin/dashboard', 'http://api.test/api/admin/metrics']);
	});

	it('still opens when how busy Nomi is can’t be read', async () => {
		const { result } = run((call) => (call.url.endsWith('/metrics') ? new Response('metrics_failed', { status: 500 }) : json(dashboard)));
		expect(await result()).toEqual({ dashboard: { ok: true, data: dashboard }, now: null });
	});

	it('says when the numbers couldn’t be read, with the backend’s reason, instead of showing zeros', async () => {
		const { result } = run(() => new Response('failed to count sandboxes', { status: 500 }));
		expect(await result()).toMatchObject({ dashboard: { ok: false, problem: { status: 500, message: 'failed to count sandboxes' } } });
	});

	it('shows the no-access page when the backend refuses the area', async () => {
		const { result } = run(() => new Response("you don't have access to this part of the admin console", { status: 403 }));
		expect(await thrown(result)).toMatchObject({ status: 403 });
	});
});
