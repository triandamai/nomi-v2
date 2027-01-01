import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET, POST } = await import('./+server');

const status = { state: 'creating', can_provision: true, url: null };

function asking(reply: () => Response) {
	const api = fakeBackend(reply);
	return { api, event: fakeEvent({ fetch: api.fetch }) as unknown as Parameters<typeof GET>[0] };
}

describe('the Relay published apps share at Google', () => {
	it('answers how it stands and starts setting it up', async () => {
		const reading = asking(() => json(status));
		expect(await (await GET(reading.event)).json()).toEqual(status);
		expect(reading.api.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/admin/configuration/relay/production' });

		const starting = asking(() => json(status, 202));
		expect(await (await POST(starting.event)).json()).toEqual(status);
		expect(starting.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/admin/configuration/relay/production/provision' });
	});

	it('passes a refusal on', async () => {
		const refused = asking(() => new Response('Set Google Cloud Run first.', { status: 422 }));
		const answer = await POST(refused.event);
		expect(answer.status).toBe(422);
		expect(await answer.json()).toEqual({ error: 'Set Google Cloud Run first.' });
	});
});
