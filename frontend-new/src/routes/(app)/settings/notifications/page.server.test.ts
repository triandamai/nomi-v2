import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const settings = { groups: [{ key: 'news', types: [{ key: 'news', push: false, email: false, web: true, locked: [], channels: ['push', 'email', 'web'] }] }], quiet_hours: null };
const event = (backend: ReturnType<typeof fakeBackend>, form?: Record<string, string>) => fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' }, form }) as never;

describe('Settings › Notifications', () => {
	it('loads every type and quiet hours', async () => {
		const data = (await load({ ...(event(fakeBackend(() => json(settings))) as object), depends: () => {} } as never)) as Record<string, unknown>;
		expect(data).toMatchObject({ title: 'Notifications', settings });
	});

	it('switches one channel of one type', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		expect(await actions.channel(event(api, { category: 'deploy_ready', channel: 'email', enabled: 'true' }))).toEqual({ ok: true });
		expect(api.calls[0]).toMatchObject({ method: 'PUT', body: { category: 'deploy_ready', channel: 'email', enabled: true } });
	});

	it('refuses a channel that isn’t one before asking, and passes on the backend’s refusal', async () => {
		const api = fakeBackend(() => new Response(JSON.stringify({ error: 'this one always reaches you' }), { status: 409 }));
		expect(await actions.channel(event(api, { category: 'news', channel: 'fax', enabled: 'true' }))).toMatchObject({ status: 400 });
		expect(api.calls).toHaveLength(0);
		expect(await actions.channel(event(api, { category: 'billing', channel: 'email', enabled: 'false' }))).toMatchObject({ status: 409 });
	});

	it('sets quiet hours, or turns them off', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		await actions.quiet(event(api, { quiet: '22:00-06:00' }));
		await actions.quiet(event(api, { quiet: 'off' }));
		expect(api.calls.map((call) => call.body)).toEqual([{ quiet_hours: { start: '22:00', end: '06:00' } }, { quiet_hours: null }]);
		expect(await actions.quiet(event(api, { quiet: 'later' }))).toMatchObject({ status: 400 });
	});
});
