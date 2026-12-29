import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { loadLog } = await import('./adminLogs');
const feed = { entries: [], page: 1, more: false };
const ask = async (search: string) => {
	const api = fakeBackend(() => json(feed));
	const loaded = await loadLog(fakeEvent({ url: `http://localhost/admin/observability/turns${search}`, fetch: api.fetch, locals: { accessToken: 't' } }) as never, 'turns');
	return { url: api.calls[0].url, loaded };
};

describe('a log', () => {
	it('opens on everything', async () => {
		const { url, loaded } = await ask('');
		expect(url).toBe('http://api.test/api/admin/logs/turns');
		expect(loaded).toEqual({ query: '', problems: false, feed: { ok: true, data: feed } });
	});

	it('passes on the search, the filter and the page', async () => {
		const { url, loaded } = await ask('?query=roti%20%26%20kopi&problems=true&page=3');
		expect(url).toBe('http://api.test/api/admin/logs/turns?q=roti+%26+kopi&problems=true&page=3');
		expect(loaded.query).toBe('roti & kopi');
		expect(loaded.problems).toBe(true);
	});

	it('ignores a page that is not one', async () => {
		expect((await ask('?page=-2')).url).toBe('http://api.test/api/admin/logs/turns');
		expect((await ask('?page=abc')).url).toBe('http://api.test/api/admin/logs/turns');
	});
});
