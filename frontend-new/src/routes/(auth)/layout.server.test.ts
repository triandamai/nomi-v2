import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/public', () => ({ env: { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' } }));

const { load } = await import('./+layout.server');

describe('the sign-in screens’ frame', () => {
	it('opens light unless the person chose dark, and links home to the landing page', async () => {
		const openBackend = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' }));
		const event = fakeEvent({ url: 'https://app.nomi.build/sign-in', fetch: openBackend.fetch });
		expect(await load(event as never)).toEqual({ theme: 'light', home: 'https://nomi.build/' });
		event.jar.set('nm_theme', 'dark');
		expect(await load(event as never)).toMatchObject({ theme: 'dark' });
	});

	it('keeps home on the same-origin waitlist route while the beta is closed', async () => {
		const { clearPublicCache } = await import('$lib/server/publicCache');
		clearPublicCache();
		const closedBackend = fakeBackend(() => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' }));
		const event = fakeEvent({ url: 'https://app.nomi.build/sign-in', fetch: closedBackend.fetch });
		expect(await load(event as never)).toEqual({ theme: 'light', home: '/waitlist' });
		clearPublicCache();
	});
});
