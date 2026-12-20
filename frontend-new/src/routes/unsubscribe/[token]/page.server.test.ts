import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));
vi.mock('$env/dynamic/public', () => ({ env: {} }));

const { load, actions } = await import('./+page.server');

const TOKEN = 'b'.repeat(64);

const unsubscribe = async (answer: Response | 'unreachable', token = TOKEN) => {
	const api = fakeBackend(() => answer);
	const result = await actions.default(fakeEvent({ params: { token }, fetch: api.fetch, form: {} }) as never);
	return { api, result };
};

describe('unsubscribing from news and offers (Legal / Unsubscribe)', () => {
	it('asks first: opening the link changes nothing', async () => {
		const api = fakeBackend(() => new Response(JSON.stringify({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' }), { status: 200 }));
		expect(await load(fakeEvent({ params: { token: TOKEN }, fetch: api.fetch }) as never)).toMatchObject({
			valid: true,
			notifications: '/settings/general',
			waitlistActive: false,
		});
		expect(api.calls.filter((call) => call.method !== 'GET')).toEqual([]);
	});

	it('reports waitlistActive when waitlist mode is active', async () => {
		const api = fakeBackend(() => new Response(JSON.stringify({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' }), { status: 200 }));
		expect(await load(fakeEvent({ params: { token: TOKEN }, fetch: api.fetch }) as never)).toMatchObject({
			valid: true,
			waitlist: '/waitlist',
			waitlistActive: true,
		});
	});

	it('says at once that a link without a real token doesn’t work', async () => {
		expect(await load(fakeEvent({ params: { token: 'nope' } }) as never)).toMatchObject({ valid: false });
		const { api, result } = await unsubscribe(new Response(null, { status: 204 }), 'nope');
		expect(result).toEqual({ outcome: 'invalid' });
		expect(api.calls).toEqual([]);
	});

	it('posts the token, signed in or not, and says it’s done', async () => {
		const { api, result } = await unsubscribe(new Response(null, { status: 204 }));
		expect(api.calls).toMatchObject([{ url: 'http://api.test/api/email/unsubscribe', method: 'POST', body: { token: TOKEN } }]);
		expect(result).toEqual({ outcome: 'done' });
	});

	it('says a token that belongs to no one doesn’t work, and a backend that failed, to try again', async () => {
		expect((await unsubscribe(new Response('not found', { status: 404 }))).result).toEqual({ outcome: 'invalid' });
		expect((await unsubscribe(new Response('oops', { status: 500 }))).result).toEqual({ outcome: 'failed' });
		expect((await unsubscribe('unreachable')).result).toEqual({ outcome: 'failed' });
	});
});
