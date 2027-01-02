import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET, POST } = await import('./+server');

const status = { state: 'running', step: 'database', error: null };

function asking(reply: () => Response, body: unknown = {}) {
	const api = fakeBackend(reply);
	const request = new Request('http://nomi.test/', { method: 'POST', body: JSON.stringify(body) });
	return { api, event: { ...fakeEvent({ fetch: api.fetch }), request } as unknown as Parameters<typeof GET>[0] };
}

describe('setting Google Cloud up', () => {
	it('answers how it stands', async () => {
		const reading = asking(() => json(status));
		expect(await (await GET(reading.event)).json()).toEqual(status);
		expect(reading.api.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/admin/configuration/hosting/google' });
	});

	it('starts with the size and key that were given, and nothing else', async () => {
		const starting = asking(() => json(status, 202), { database: 'standard', registry_key: ' key ', provider: 'fly' });
		expect(await (await POST(starting.event)).json()).toEqual(status);
		expect(starting.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/configuration/hosting/google/setup' });
		expect(starting.api.calls[0].body).toEqual({ database: 'standard', registry_key: 'key' });
	});

	it('takes the small server when none is named', async () => {
		const starting = asking(() => json(status, 202), { registry_key: '' });
		await POST(starting.event);
		expect(starting.api.calls[0].body).toEqual({ database: 'small' });
	});

	it('passes a refusal on', async () => {
		const refused = asking(() => new Response('Paste the registry’s key.', { status: 422 }));
		const answer = await POST(refused.event);
		expect([answer.status, await answer.json()]).toEqual([422, { error: 'Paste the registry’s key.' }]);
	});
});
