import { describe, expect, it } from 'vitest';
import { channelsLine, groupText, lockedReason, pruneSettledPending, typeText, withChannel, withPendingNotifications } from './notifications';
import type { NotificationSettings } from '$lib/server/notificationSettings';

const settings: NotificationSettings = {
	groups: [
		{ key: 'projects', types: [{ key: 'deploy_ready', push: true, email: false, web: true, locked: [], channels: ['push', 'email', 'web'] }] },
		{ key: 'crew', types: [{ key: 'chat_replies', push: false, email: false, web: false, locked: [], channels: ['push'] }] },
	],
	quiet_hours: null,
};

describe('Settings › Notifications helpers', () => {
	it('switches one channel of one type and leaves the rest', () => {
		const next = withChannel(settings, 'deploy_ready', 'email', true);
		expect(next.groups[0].types[0]).toMatchObject({ push: true, email: true, web: true });
		expect(next.groups[1]).toBe(settings.groups[1]);
		expect(settings.groups[0].types[0].email).toBe(false);
	});

	it('keeps pending channel and quiet-hour edits across stale server refreshes', () => {
		expect(withPendingNotifications(null, { 'deploy_ready:email': true }, { active: false, hours: null })).toBeNull();
		const overlaid = withPendingNotifications(
			settings,
			{ 'deploy_ready:email': true, 'chat_replies:push': true },
			{ active: true, hours: { start: '22:00', end: '06:00' } },
		);
		expect(overlaid?.groups[0].types[0].email).toBe(true);
		expect(overlaid?.groups[1].types[0].push).toBe(true);
		expect(overlaid?.quiet_hours).toEqual({ start: '22:00', end: '06:00' });
		expect(pruneSettledPending({ 'deploy_ready:email': true, 'chat_replies:push': true }, { 'chat_replies:push': true })).toEqual({
			'chat_replies:push': true,
		});
	});

	it('names the channels a type goes by, or says it’s off', () => {
		expect(channelsLine(settings.groups[0].types[0])).toBe('Push · Inbox');
		expect(channelsLine(settings.groups[1].types[0])).toBe('Off');
	});

	it('has words for every type and group, and a reason for each lock', () => {
		expect(typeText('deploy_ready')).toEqual({ name: 'Deploy ready', about: 'A publish went live.' });
		expect(typeText('something_new')).toEqual({ name: 'something_new', about: '' });
		expect(groupText('projects').name).toBe('Projects');
		expect(lockedReason('billing')).toContain('Receipts');
		expect(lockedReason('usage')).toBeUndefined();
	});
});
