import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const list = { timezone: 'Asia/Jakarta', routines: [] };
const read = async (url: string, answer: Parameters<typeof fakeBackend>[0]) => {
	const api = fakeBackend(answer);
	const data = await load(fakeEvent({ url, fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
	return { data, paths: api.calls.map((call) => call.url.replace('http://api.test', '')) };
};
const run = async (name: keyof typeof actions, form: Record<string, string>, answer: Parameters<typeof fakeBackend>[0] = () => new Response(null, { status: 204 })) => {
	const api = fakeBackend(answer);
	const result = await actions[name](fakeEvent({ url: 'http://localhost/schedule', form, fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
	return { api, result };
};
const draft = { id: '', name: 'Unpaid invoices', instruction: 'List them.', agent: 'money', repeat: 'weekly', weekday: '1', time: '08:00', quiet: 'true', timezone: 'Asia/Jakarta' };

describe('the Routines page', () => {
	it('lists the crew’s work for the days asked, with what waits for an answer', async () => {
		const shown = await read('http://localhost/schedule?view=month&date=2026-12-23', () => json(list));
		expect(shown.data).toMatchObject({ v4: true, list, opened: null, view: 'month', date: '2026-12-23' });
		expect(shown.paths).toEqual(['/api/routines', '/api/inbox/requests', '/api/routines/schedule?from=2026-11-30&to=2027-01-03']);
	});

	it('opens one routine beside them', async () => {
		expect((await read('http://localhost/schedule?open=a', () => json(list))).paths).toContain('/api/routines/a');
	});

	it('starts on this week when the address says nothing', async () => {
		const { data } = await read('http://localhost/schedule', () => json(list));
		expect(data).toMatchObject({ view: 'week', crewOpened: null });
		expect((data as { date: string; today: string }).date).toBe((data as { today: string }).today);
	});

	it('still draws itself when the list can’t load', async () => {
		expect((await read('http://localhost/schedule', () => new Response('', { status: 503 }))).data).toMatchObject({ list: null, schedule: null });
	});

	it('makes a new routine and saves an existing one', async () => {
		const made = await run('save', draft);
		expect(made.api.calls[0]).toMatchObject({ url: 'http://api.test/api/routines', method: 'POST' });
		expect(made.api.calls[0].body).toMatchObject({ name: 'Unpaid invoices', repeat: 'weekly', weekday: 1, quiet: true, timezone: 'Asia/Jakarta' });
		expect((await run('save', { ...draft, id: 'a' })).api.calls[0]).toMatchObject({ url: 'http://api.test/api/routines/a', method: 'PUT' });
	});

	it('says which field to fix', async () => {
		const refuse = (field: string, error: string) => () => new Response(JSON.stringify({ field, error }), { status: 400 });
		expect((await run('save', draft, refuse('name', 'required'))).result).toMatchObject({ status: 400, data: { field: 'name', message: 'Give it a name.' } });
		expect((await run('save', draft, refuse('date', 'past'))).result).toMatchObject({ data: { field: 'date', message: 'That time has already passed. Pick a later one.' } });
	});

	it('pauses, resumes, tests and deletes', async () => {
		for (const name of ['pause', 'resume', 'test'] as const) expect((await run(name, { id: 'a' })).api.calls[0]).toMatchObject({ url: `http://api.test/api/routines/a/${name}`, method: 'POST' });
		expect((await run('delete', { id: 'a' })).api.calls[0]).toMatchObject({ url: 'http://api.test/api/routines/a', method: 'DELETE' });
		expect((await run('test', { id: 'a' }, () => new Response('', { status: 409 }))).result).toMatchObject({ data: { message: 'It’s already running.' } });
	});
});
