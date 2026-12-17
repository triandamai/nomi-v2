import { afterEach, describe, expect, it, vi } from 'vitest';
import { fakeEvent } from '$lib/server/testing/fakeEvent';

const publicEnv: Record<string, string | undefined> = {
	PUBLIC_LANDING_HOST: 'nomi.build',
	PUBLIC_APP_HOST: 'app.nomi.build',
};

vi.mock('$env/dynamic/public', () => ({ env: publicEnv }));
vi.mock('$lib/server/platform', () => ({
	getPlatformStatus: async () => ({ open: true, closedMessage: '', launchDate: '2027-02-07', beta: 'closed' as const }),
}));

const { load } = await import('./+layout.server');

afterEach(() => {
	delete publicEnv.PUBLIC_SHOW_DEMO;
});

describe('public layout', () => {
	it('hides the demo nav link until PUBLIC_SHOW_DEMO is enabled', async () => {
		const hidden = await load(fakeEvent({ url: 'https://nomi.build/waitlist' }) as never);
		expect(hidden).toMatchObject({ play: null });

		publicEnv.PUBLIC_SHOW_DEMO = '1';
		const visible = await load(fakeEvent({ url: 'https://nomi.build/waitlist' }) as never);
		expect(visible).toMatchObject({ play: 'https://app.nomi.build/play' });
	});
});
