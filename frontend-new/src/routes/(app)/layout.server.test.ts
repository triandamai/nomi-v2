import { afterEach, describe, expect, it, vi } from 'vitest';
import { fakeEvent, thrown } from '$lib/server/testing/fakeEvent';

const publicEnv: Record<string, string | undefined> = {};
vi.mock('$env/dynamic/public', () => ({ env: publicEnv }));
vi.mock('$lib/server/maintenance', () => ({ getMaintenance: async () => false }));
vi.mock('$lib/server/shell', () => ({ loadShell: async () => ({ person: { name: 'Siti' } }) }));
const legalStatus = vi.fn(async () => null as unknown);
vi.mock('$lib/server/legal', () => ({ loadLegalStatus: () => legalStatus() }));

const platform = { beta: 'open' as 'open' | 'closed', blocked: false, playground: false };
vi.mock('$lib/server/platform', () => ({
	getPlatformStatus: async () => ({ open: true, closedMessage: '', launchDate: '2027-02-07', beta: platform.beta }),
	getAccess: async () => ({ beta: platform.beta, blocked: platform.blocked, playground: platform.playground, launchDate: '2027-02-07', story: null }),
}));

const { load } = await import('./+layout.server');

afterEach(() => {
	delete publicEnv.PUBLIC_LANDING_HOST;
	delete publicEnv.PUBLIC_APP_HOST;
});

const visit = (url: string, locals: Partial<App.Locals> = {}) => {
	const event = fakeEvent({ url, locals }) as unknown as Record<string, unknown>;
	return load({ ...event, depends: () => {}, untrack: <T>(run: () => T) => run() } as never);
};

describe('the app’s front door', () => {
	it('shows a signed-out visitor at the bare root the landing page, as nomi.build’s old app does', async () => {
		expect(await thrown(() => visit('http://localhost/'))).toMatchObject({ status: 303, location: '/welcome' });
	});

	it('still sends anyone signed out going somewhere in particular to sign in, and back after', async () => {
		expect(await thrown(() => visit('http://localhost/?from=email'))).toMatchObject({ status: 303, location: '/sign-in?redirect_to=%2F%3Ffrom%3Demail' });
		expect(await thrown(() => visit('http://localhost/chats'))).toMatchObject({ status: 303, location: '/sign-in?redirect_to=%2Fchats' });
	});

	it('opens Home for someone signed in', async () => {
		expect(await visit('http://localhost/', { accessToken: 't' })).toMatchObject({ person: { name: 'Siti' } });
	});

	it('says whether the person owes an agreement to the Terms and Privacy Policy, for the consent gate', async () => {
		legalStatus.mockResolvedValueOnce({ outdated: true, welcome: true, documents: [] });
		expect(await visit('http://localhost/chats', { accessToken: 't' })).toMatchObject({ legal: { outdated: true, welcome: true } });
	});

	it('lets the person in when that can’t be told', async () => {
		legalStatus.mockResolvedValueOnce(null);
		expect(await visit('http://localhost/chats', { accessToken: 't' })).toMatchObject({ legal: null });
	});

	it('sends a signed-out visitor at the bare root to the waiting list while the public beta is closed', async () => {
		platform.beta = 'closed';
		expect(await thrown(() => visit('http://localhost/'))).toMatchObject({ status: 303, location: '/waitlist' });
		expect(await thrown(() => visit('http://localhost/?ref=ALICE123'))).toMatchObject({ status: 303, location: '/waitlist?ref=ALICE123' });
		Object.assign(publicEnv, { PUBLIC_LANDING_HOST: 'nomi.build', PUBLIC_APP_HOST: 'app.nomi.build' });
		expect(await thrown(() => visit('https://app.nomi.build/'))).toMatchObject({ status: 303, location: 'https://nomi.build/' });
		expect(await thrown(() => visit('https://app.nomi.build/?ref=ALICE123'))).toMatchObject({ status: 303, location: 'https://nomi.build/?ref=ALICE123' });
		platform.beta = 'open';
	});

	it('gives someone the closed beta keeps out its letter and their exports, and lets staff in', async () => {
		platform.beta = 'closed';
		platform.blocked = true;
		expect(await thrown(() => visit('http://localhost/chats', { accessToken: 't' }))).toMatchObject({ status: 303, location: '/beta-closed' });
		platform.blocked = false;
		expect(await visit('http://localhost/chats', { accessToken: 't' })).toMatchObject({ person: { name: 'Siti' } });
		platform.beta = 'open';
	});

	it('sends a demo visitor back to the demo, wherever in the app they land', async () => {
		platform.playground = true;
		expect(await thrown(() => visit('http://localhost/projects', { accessToken: 't' }))).toMatchObject({ status: 303, location: '/play' });
		platform.playground = false;
	});
});
