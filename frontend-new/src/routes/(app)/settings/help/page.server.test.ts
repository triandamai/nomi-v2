import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { actions } = await import('./+page.server');

function event(form: Record<string, string>, reply: (call: BackendCall) => Response = () => json({ id: 't1' }, 201)) {
	const api = fakeBackend(reply);
	return { api, event: fakeEvent({ url: 'http://localhost/settings/help', form, fetch: api.fetch, locals: { accessToken: 't' } }) as never };
}

describe('Settings › Help', () => {
	it('sends what the person wrote, and what it is about', async () => {
		const sent = event({ kind: 'problem', body: ' Aplikasiku tidak bisa dibuka. ' });
		expect(await actions.ask(sent.event)).toEqual({ id: 't1' });
		expect(sent.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/help', body: { kind: 'problem', body: 'Aplikasiku tidak bisa dibuka.' } });
	});

	it('sends the project along when one is attached', async () => {
		const sent = event({ kind: 'problem', body: 'Belum jalan', project: 'p1' });
		await actions.ask(sent.event);
		expect(sent.api.calls[0]).toMatchObject({ body: { kind: 'problem', body: 'Belum jalan', project_id: 'p1' } });
	});

	it('says what is wrong without sending an empty message', async () => {
		const empty = event({ kind: 'question', body: '  ' });
		expect(await actions.ask(empty.event)).toMatchObject({ status: 400, data: { message: 'Write a message of up to 4,000 characters.' } });
		expect(empty.api.calls).toHaveLength(0);
	});

	it('replies in the same conversation, and says when there were too many', async () => {
		const reply = event({ id: 't1', body: 'Masih rusak' }, () => json({ error: 'too_many' }, 429));
		expect(await actions.reply(reply.event)).toMatchObject({ status: 429, data: { message: expect.stringContaining('a lot of messages') } });
		expect(reply.api.calls[0].url).toBe('http://api.test/api/help/t1/replies');
	});
});
