import { describe, expect, it } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

const { load } = await import('./+page.server');

const status = () => fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' }));

describe('the welcome after joining', () => {
	it('greets the visitor who just joined with what they told us', async () => {
		const event = fakeEvent({
			url: 'http://localhost/waitlist/joined',
			cookies: { nm_wl_joined: JSON.stringify({ email: 'sari@warungkopi.id', building: 'Rekap stok gudang' }) },
			fetch: status().fetch,
		});
		expect(await load(event as never)).toMatchObject({
			email: 'sari@warungkopi.id',
			building: 'Rekap stok gudang',
			origin: 'http://localhost',
			status: { launchDate: '2027-02-07' },
		});
	});

	it('sends anyone who hasn’t joined back to the form', async () => {
		const event = fakeEvent({ url: 'http://localhost/waitlist/joined', fetch: status().fetch });
		expect(await thrown(() => load(event as never))).toMatchObject({ status: 307, location: '/waitlist' });
	});

	it('treats a cookie it can’t read as not joined', async () => {
		const event = fakeEvent({ url: 'http://localhost/waitlist/joined', cookies: { nm_wl_joined: 'budi' }, fetch: status().fetch });
		expect(await thrown(() => load(event as never))).toMatchObject({ status: 307, location: '/waitlist' });
	});
});
