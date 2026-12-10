import { afterEach, describe, expect, it } from 'vitest';
import { buildGoogleAuthUrl } from './google-drive';

describe('google-drive personal Gmail OAuth', () => {
	const prevClientId = process.env.GOOGLE_CLIENT_ID;
	const prevHd = process.env.GOOGLE_OAUTH_HD;

	afterEach(() => {
		if (prevClientId === undefined) delete process.env.GOOGLE_CLIENT_ID;
		else process.env.GOOGLE_CLIENT_ID = prevClientId;
		if (prevHd === undefined) delete process.env.GOOGLE_OAUTH_HD;
		else process.env.GOOGLE_OAUTH_HD = prevHd;
	});

	it('does not restrict OAuth to a Workspace hd domain so personal Gmail accounts work', () => {
		process.env.GOOGLE_CLIENT_ID = 'test-client-id.apps.googleusercontent.com';
		delete process.env.GOOGLE_OAUTH_HD;

		const url = new URL(buildGoogleAuthUrl('https://portal.nomi.build', 'state123'));
		expect(url.searchParams.get('hd')).toBeNull();
		expect(url.searchParams.get('redirect_uri')).toBe('https://portal.nomi.build/api/auth/google/callback');
		expect(url.searchParams.get('scope')).toContain('drive.file');
	});

	it('applies hd only when GOOGLE_OAUTH_HD is explicitly configured', () => {
		process.env.GOOGLE_CLIENT_ID = 'test-client-id.apps.googleusercontent.com';
		process.env.GOOGLE_OAUTH_HD = 'nomi.build';

		const url = new URL(buildGoogleAuthUrl('https://portal.nomi.build', 'state123'));
		expect(url.searchParams.get('hd')).toBe('nomi.build');
	});
});
