import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/forms', () => ({ deserialize: JSON.parse }));

const { settingsAction } = await import('./action');

const answer = (body: unknown) => vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(body))));

describe('sending a settings change', () => {
	afterEach(() => vi.unstubAllGlobals());

	it('posts the fields to the page’s action and returns what it answered', async () => {
		answer({ type: 'success', status: 200, data: { saved: true } });
		expect(await settingsAction('/settings/crew', 'model', { crew: 'sora' })).toEqual({ ok: true, data: { saved: true } });
		const [url, init] = vi.mocked(fetch).mock.calls[0];
		expect(url).toBe('/settings/crew?/model');
		expect((init!.body as FormData).get('crew')).toBe('sora');
	});

	it('returns the problem and its field', async () => {
		answer({ type: 'failure', status: 400, data: { field: 'name', message: 'Give it a name.' } });
		expect(await settingsAction('/settings/crew', 'model')).toMatchObject({ ok: false, problem: { field: 'name', message: 'Give it a name.' } });
	});

	it('leaves for another site when the action sends the person there', async () => {
		const assign = vi.fn();
		vi.stubGlobal('location', { assign });
		answer({ type: 'redirect', status: 303, location: 'https://github.com/login' });
		expect(await settingsAction('/settings/connections', 'github')).toEqual({ ok: false, left: true });
		expect(assign).toHaveBeenCalledWith('https://github.com/login');
	});

	it('says it failed when the server can’t be reached', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new Error('offline'))));
		expect(await settingsAction('/settings/crew', 'model')).toMatchObject({ ok: false, problem: { message: expect.any(String) } });
	});
});
