import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

function event(reply: (call: BackendCall) => Response = () => json({ sections: [], can_manage: true })) {
	const api = fakeBackend(reply);
	return { api, event: fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never };
}

describe('configuration directory', () => {
	it('reads only the configuration overview', async () => {
		const sections = [{ name: 'smtp', fields: [] }];
		const { api, event: loading } = event(() => json({ sections, can_manage: true }));
		expect(await load(loading)).toEqual({
			configuration: { ok: true, data: { sections, can_manage: true } },
		});
		expect(api.calls.map((c) => c.url)).toEqual(['http://api.test/api/admin/configuration']);
	});

	it('throws 403 when forbidden and returns problem on server error', async () => {
		const forbidden = event(() => json({ error: 'forbidden' }, 403));
		expect(await thrown(() => load(forbidden.event))).toMatchObject({ status: 403 });

		const broken = event(() => json({ error: 'boom' }, 500));
		expect(await load(broken.event)).toMatchObject({ configuration: { ok: false, problem: { status: 500 } } });
	});
});
