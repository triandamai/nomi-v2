import { describe, expect, it } from 'vitest';
import { isBetaClosedAllowedPath } from './betaGuard';

describe('isBetaClosedAllowedPath', () => {
	it('allows the beta download portal, project and account exports, auth, legal, and public routes', () => {
		for (const path of [
			'/beta-closed',
			'/projects/proj-123/export',
			'/settings/legal/export',
			'/sign-out',
			'/sign-in',
			'/verify',
			'/auth/google/callback',
			'/waitlist',
			'/waitlist/joined',
			'/manifesto',
			'/legal',
			'/legal/privasi',
			'/legal/ketentuan',
			'/terms',
			'/privacy',
			'/admin',
			'/admin/waitlist',
			'/preferences/theme',
			'/health',
			'/hooks/sites/proj-123/media/media-456/demo.mp4',
		]) {
			expect(isBetaClosedAllowedPath(path), path).toBe(true);
		}
	});

	it('blocks all app routes, onboarding, playground, and non-export project/settings endpoints', () => {
		for (const path of [
			'/',
			'/chat/new',
			'/chat/abc-123',
			'/chats',
			'/projects',
			'/projects/proj-123',
			'/projects/proj-123/file',
			'/projects/proj-123/deploy',
			'/projects/proj-123/export/summary',
			'/inbox',
			'/settings',
			'/settings/general',
			'/settings/legal',
			'/first-run',
			'/play',
			'/attachments',
			'/profile/avatar',
		]) {
			expect(isBetaClosedAllowedPath(path), path).toBe(false);
		}
	});
});
