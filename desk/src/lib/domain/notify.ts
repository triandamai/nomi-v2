import type { ChatChannelKind, ChatNotificationPrefs, ChatNotifyLevel } from './types';

export const DEFAULT_NOTIFY_PREFS: ChatNotificationPrefs = {
	soundEnabled: true,
	soundPreset: 'knock',
	notifyScope: 'all',
	muteActiveChannel: true,
	dndStart: null,
	dndEnd: null,
};

export const SOUND_PRESETS = [
	{ id: 'knock', label: 'Knock', description: 'Warm Slack-style double woodblock tap' },
	{ id: 'chime', label: 'Chime', description: 'Soft two-note harmonic bell' },
	{ id: 'pop', label: 'Pop', description: 'Crisp single bubble pop' },
	{ id: 'off', label: 'Off', description: 'Silent — visual alerts only' },
] as const;

const HHMM_RE = /^([01]\d|2[0-3]):([0-5]\d)$/;

export function isValidHhMm(v: string | null | undefined): v is string {
	return typeof v === 'string' && HHMM_RE.test(v.trim());
}

function toMinutes(hhmm: string): number {
	const [h, m] = hhmm.split(':').map(Number);
	return h * 60 + m;
}

export function jakartaHhMm(date = new Date()): string {
	return new Intl.DateTimeFormat('en-GB', {
		hour: '2-digit',
		minute: '2-digit',
		hour12: false,
		timeZone: 'Asia/Jakarta',
	}).format(date);
}

export function isInQuietHours(dndStart: string | null | undefined, dndEnd: string | null | undefined, nowHhMm = jakartaHhMm()): boolean {
	if (!isValidHhMm(dndStart) || !isValidHhMm(dndEnd) || !isValidHhMm(nowHhMm)) return false;
	const start = toMinutes(dndStart);
	const end = toMinutes(dndEnd);
	const cur = toMinutes(nowHhMm);
	if (start === end) return false;
	if (start < end) return cur >= start && cur < end;
	// Overnight window (e.g. 22:00 -> 08:00)
	return cur >= start || cur < end;
}

export function hasNomiMention(body: string): boolean {
	return /(^|[\s(])@nomi\b/i.test(body);
}

export function evaluateMessageAlert(opts: {
	prefs: ChatNotificationPrefs;
	channelNotifyLevel: ChatNotifyLevel;
	channelKind: ChatChannelKind;
	isMentioned: boolean;
	isThreadReply: boolean;
	isSelf: boolean;
	isViewingActiveChannel: boolean;
	nowHhMm?: string;
}): { playSound: boolean; showToast: boolean; sendPush: boolean } {
	if (opts.isSelf) return { playSound: false, showToast: false, sendPush: false };
	if (opts.channelNotifyLevel === 'muted') return { playSound: false, showToast: false, sendPush: false };
	if (opts.prefs.notifyScope === 'nothing') return { playSound: false, showToast: false, sendPush: false };
	if (isInQuietHours(opts.prefs.dndStart, opts.prefs.dndEnd, opts.nowHhMm)) {
		return { playSound: false, showToast: false, sendPush: false };
	}

	const isDirectOrPriority = opts.channelKind === 'dm' || opts.channelKind === 'group_dm' || opts.isMentioned || opts.isThreadReply;
	if (opts.channelNotifyLevel === 'mentions' && !isDirectOrPriority) {
		return { playSound: false, showToast: false, sendPush: false };
	}
	if (opts.prefs.notifyScope === 'mentions_dms' && !isDirectOrPriority) {
		return { playSound: false, showToast: false, sendPush: false };
	}

	const soundAllowed = opts.prefs.soundEnabled && opts.prefs.soundPreset !== 'off';
	const playSound = soundAllowed && !(opts.isViewingActiveChannel && opts.prefs.muteActiveChannel);
	const showToast = !opts.isViewingActiveChannel;
	const sendPush = true;

	return { playSound, showToast, sendPush };
}
