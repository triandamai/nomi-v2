import { describe, expect, it } from 'vitest';
import { DEFAULT_NOTIFY_PREFS, evaluateMessageAlert, hasNomiMention, isInQuietHours } from './notify';

describe('chat notification rules', () => {
	it('evaluates overnight and daytime quiet hours accurately', () => {
		expect(isInQuietHours('22:00', '08:00', '23:30')).toBe(true);
		expect(isInQuietHours('22:00', '08:00', '07:59')).toBe(true);
		expect(isInQuietHours('22:00', '08:00', '08:00')).toBe(false);
		expect(isInQuietHours('22:00', '08:00', '14:00')).toBe(false);
		expect(isInQuietHours('12:00', '13:00', '12:30')).toBe(true);
		expect(isInQuietHours(null, null, '23:00')).toBe(false);
	});

	it('respects self, muted, scope, active channel, and DND rules', () => {
		expect(
			evaluateMessageAlert({
				prefs: DEFAULT_NOTIFY_PREFS,
				channelNotifyLevel: 'all',
				channelKind: 'public',
				isMentioned: false,
				isThreadReply: false,
				isSelf: true,
				isViewingActiveChannel: false,
				nowHhMm: '14:00',
			}),
		).toEqual({ playSound: false, showToast: false, sendPush: false });

		// Viewing same channel with muteActiveChannel=true suppresses sound & toast
		expect(
			evaluateMessageAlert({
				prefs: DEFAULT_NOTIFY_PREFS,
				channelNotifyLevel: 'all',
				channelKind: 'public',
				isMentioned: false,
				isThreadReply: false,
				isSelf: false,
				isViewingActiveChannel: true,
				nowHhMm: '14:00',
			}),
		).toEqual({ playSound: false, showToast: false, sendPush: true });

		// Different channel or Work mode plays sound & shows toast
		expect(
			evaluateMessageAlert({
				prefs: DEFAULT_NOTIFY_PREFS,
				channelNotifyLevel: 'all',
				channelKind: 'public',
				isMentioned: false,
				isThreadReply: false,
				isSelf: false,
				isViewingActiveChannel: false,
				nowHhMm: '14:00',
			}),
		).toEqual({ playSound: true, showToast: true, sendPush: true });

		// mentions_dms scope ignores unmentioned public messages but alerts on DMs
		const mentionsOnly = { ...DEFAULT_NOTIFY_PREFS, notifyScope: 'mentions_dms' as const };
		expect(
			evaluateMessageAlert({
				prefs: mentionsOnly,
				channelNotifyLevel: 'all',
				channelKind: 'public',
				isMentioned: false,
				isThreadReply: false,
				isSelf: false,
				isViewingActiveChannel: false,
				nowHhMm: '14:00',
			}).playSound,
		).toBe(false);
		expect(
			evaluateMessageAlert({
				prefs: mentionsOnly,
				channelNotifyLevel: 'all',
				channelKind: 'dm',
				isMentioned: false,
				isThreadReply: false,
				isSelf: false,
				isViewingActiveChannel: false,
				nowHhMm: '14:00',
			}).playSound,
		).toBe(true);
	});

	it('detects @nomi mentions without matching emails', () => {
		expect(hasNomiMention('@nomi summarize this thread')).toBe(true);
		expect(hasNomiMention('Hey @Nomi, check KAN-44')).toBe(true);
		expect(hasNomiMention('mario@nomi.build')).toBe(false);
		expect(hasNomiMention('hello team')).toBe(false);
	});
});
