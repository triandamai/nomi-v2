import { m } from '$lib/paraglide/messages';
import type { NotificationChannel, NotificationSettings, NotificationType } from '$lib/server/notificationSettings';

// Settings › Notifications: the words for each type and group (the backend sends keys), the phone
// rows' channel line, and switching one channel ahead of the save.

const TYPES: Record<string, [() => string, () => string]> = {
	deploy_failures: [m.notif_type_deploy_failures, m.notif_type_deploy_failures_body],
	deploy_ready: [m.notif_type_deploy_ready, m.notif_type_deploy_ready_body],
	app_health: [m.notif_type_app_health, m.notif_type_app_health_body],
	publish_requests: [m.notif_type_publish_requests, m.notif_type_publish_requests_body],
	project_transfers: [m.notif_type_project_transfers, m.notif_type_project_transfers_body],
	billing: [m.notif_type_billing, m.notif_type_billing_body],
	usage: [m.notif_type_usage, m.notif_type_usage_body],
	team_and_account: [m.notif_type_team_and_account, m.notif_type_team_and_account_body],
	chat_replies: [m.notif_type_chat_replies, m.notif_type_chat_replies_body],
	reminders: [m.notif_type_reminders, m.notif_type_reminders_body],
	routines: [m.notif_type_routines, m.notif_type_routines_body],
	news: [m.notif_type_news, m.notif_type_news_body],
};

const GROUPS: Record<string, [() => string, () => string]> = {
	projects: [m.notif_group_projects, m.notif_group_projects_body],
	account: [m.notif_group_account, m.notif_group_account_body],
	crew: [m.notif_group_crew, m.notif_group_crew_body],
	news: [m.notif_group_news, m.notif_group_news_body],
};

const LOCKED: Record<string, () => string> = { billing: m.notif_locked_billing, team_and_account: m.notif_locked_team_and_account };

/** A type's name and line; a type this app doesn't know yet shows its key. */
export const typeText = (key: string) => ({ name: TYPES[key]?.[0]() ?? key, about: TYPES[key]?.[1]() ?? '' });

export const groupText = (key: string) => ({ name: GROUPS[key]?.[0]() ?? key, about: GROUPS[key]?.[1]() ?? '' });

/** Why some of a type's channels can't be switched off, when they can't. */
export const lockedReason = (key: string): string | undefined => LOCKED[key]?.();

export const channelName = (channel: NotificationChannel) => (channel === 'push' ? m.notif_col_push() : channel === 'email' ? m.notif_col_email() : m.notif_col_web());

/** The channels a type goes by ("Push · Web"), or that it's off. */
export function channelsLine(type: NotificationType): string {
	const on = type.channels.filter((channel) => type[channel]);
	return on.length ? on.map(channelName).join(' · ') : m.notif_off();
}

/** `settings` with one channel of one type switched. */
export function withChannel(settings: NotificationSettings, key: string, channel: NotificationChannel, on: boolean): NotificationSettings {
	return {
		...settings,
		groups: settings.groups.map((group) =>
			group.types.some((type) => type.key === key) ? { ...group, types: group.types.map((type) => (type.key === key ? { ...type, [channel]: on } : type)) } : group,
		),
	};
}

export type PendingQuiet = { active: boolean; hours: NotificationSettings['quiet_hours'] };

/** Overlays in-flight channel and quiet-hours edits so an earlier `invalidate` never resets a newer click. */
export function withPendingNotifications(
	settings: NotificationSettings | null,
	pendingChannels: Record<string, boolean>,
	pendingQuiet: PendingQuiet,
): NotificationSettings | null {
	if (!settings) return null;
	let next = settings;
	for (const [cell, on] of Object.entries(pendingChannels)) {
		const sep = cell.lastIndexOf(':');
		const key = cell.slice(0, sep);
		const channel = cell.slice(sep + 1) as NotificationChannel;
		next = withChannel(next, key, channel, on);
	}
	return pendingQuiet.active ? { ...next, quiet_hours: pendingQuiet.hours } : next;
}

/** Keeps only pending channel overrides whose own save is still in flight after a refresh settles. */
export function pruneSettledPending(pending: Record<string, boolean>, saving: Record<string, boolean>): Record<string, boolean> {
	const next: Record<string, boolean> = {};
	for (const [cell, on] of Object.entries(pending)) {
		if (saving[cell]) next[cell] = on;
	}
	return next;
}
