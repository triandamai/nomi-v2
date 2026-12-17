import { describe, expect, it, vi } from 'vitest';
import { fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/public', () => ({ env: { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' } }));

const { load } = await import('./+layout.server');

describe('the sign-in screens’ frame', () => {
	it('opens light unless the person chose dark, and links home to the landing page', async () => {
		const event = fakeEvent({ url: 'https://app.nomi.build/sign-in' });
		expect(await load(event as never)).toEqual({ theme: 'light', home: 'https://nomi.build/' });
		event.jar.set('nm_theme', 'dark');
		expect(await load(event as never)).toMatchObject({ theme: 'dark' });
	});
});
