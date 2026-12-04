import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { loadNotificationSettings, saveNotificationSetting } = await import('./notificationSettings');

const page = {
	groups: [{ key: 'projects', types: [{ key: 'deploy_ready', push: true, email: false, web: true, locked: [], channels: ['push', 'email', 'web'] }] }],
	quiet_hours: { start: '22:00', end: '06:00' },
};

describe('notification settings on the server', () => {
	it('loads the types and quiet hours', async () => {
		const api = fakeBackend(() => json(page));
		expect(await loadNotificationSettings(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never)).toEqual(page);
		expect(api.calls[0].url).toBe('http://api.test/api/notifications/settings');
	});

	it('says it couldn’t load rather than guessing', async () => {
		const api = fakeBackend(() => new Response('down', { status: 500 }));
		expect(await loadNotificationSettings(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never)).toBeNull();
	});

	it('saves one channel, or quiet hours, and passes on why a save was refused', async () => {
		const api = fakeBackend((call) => (call.body && (call.body as { category?: string }).category === 'billing' ? new Response(JSON.stringify({ error: 'this one always reaches you' }), { status: 409 }) : new Response(null, { status: 204 })));
		const event = fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never;
		expect(await saveNotificationSetting(event, { category: 'deploy_ready', channel: 'email', enabled: true })).toEqual({ ok: true });
		expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/notifications/settings', method: 'PUT', body: { category: 'deploy_ready', channel: 'email', enabled: true } });
		expect(await saveNotificationSetting(event, { quiet_hours: null })).toEqual({ ok: true });
		expect(api.calls[1].body).toEqual({ quiet_hours: null });
		expect(await saveNotificationSetting(event, { category: 'billing', channel: 'email', enabled: false })).toMatchObject({ ok: false, status: 409 });
	});
});
