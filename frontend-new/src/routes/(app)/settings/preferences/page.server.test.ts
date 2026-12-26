import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

const visit = (answer: Parameters<typeof fakeBackend>[0]) =>
	Promise.resolve(load({ ...fakeEvent({ url: 'http://localhost/settings/preferences', locals: { accessToken: 'a1' }, fetch: fakeBackend(answer).fetch }), depends: () => {} } as never));

describe('Settings › Preferences', () => {
	it('shows what the person saved', async () => {
		await expect(visit(() => json({ language: 'id' }))).resolves.toMatchObject({ preferences: { language: 'id' } });
	});

	it('says it could not load when the backend takes too long', async () => {
		await expect(visit(() => 'unreachable')).rejects.toMatchObject({ status: 503 });
	});
});
