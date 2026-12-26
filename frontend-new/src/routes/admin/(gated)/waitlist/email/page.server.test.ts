import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { actions } = await import('./+page.server');

const run = (name: 'draft' | 'send', fields: Record<string, string>, answer: Parameters<typeof fakeBackend>[0]) => {
	const api = fakeBackend(answer);
	const event = fakeEvent({ url: 'http://localhost/admin/waitlist/email', form: fields, fetch: api.fetch, locals: { accessToken: 't' } });
	return { api, result: () => actions[name](event as never) };
};

describe('a wave from the waitlist', () => {
	it('lets its people in only when that was switched on', async () => {
		const words = { subject: 'Nomi udah kebuka buat kamu', body: 'Masuk pake email ini.' };
		const open = run('draft', { ...words, opens_nomi: 'on' }, () => json({ id: 'w1', wave: 1, reach: 20 }));
		await open.result();
		expect(open.api.calls[0].body).toMatchObject({ ...words, opens_nomi: true });
		const news = run('draft', words, () => json({ id: 'w2', wave: 2, reach: 20 }));
		await news.result();
		expect(news.api.calls[0].body).toMatchObject({ opens_nomi: false });
	});

	it('says how many more people fit today when a wave is too big', async () => {
		const { result } = run('send', { id: 'w1' }, () => json({ error: 'too_many_today', people: 80, room: 30 }, 409));
		expect(await result()).toMatchObject({ status: 409, data: { action: 'send', ok: false, problem: { code: 'too_many_today', room: 30 } } });
	});
});
