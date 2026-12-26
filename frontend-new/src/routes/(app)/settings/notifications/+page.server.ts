import { fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { parseQuiet } from '$lib/settings/general';
import { loadNotificationSettings, saveNotificationSetting, type NotificationChannel } from '$lib/server/notificationSettings';
import type { Actions, PageServerLoad } from './$types';

/**
 * Settings › Notifications (App / Settings / Notifications Efu1r, light Q8TDMs; phone m8Dfj and its
 * sheet o0cjn5): each notification type with how it reaches the person (push, email, Inbox), some
 * always on, and quiet hours. Each change saves on its own, as on General.
 */
export const load: PageServerLoad = async (event) => {
	event.depends('app:notification-settings');
	return { title: m.settings_notifications(), v4: true, settings: await loadNotificationSettings(event) };
};

const CHANNELS: NotificationChannel[] = ['push', 'email', 'web'];

export const actions: Actions = {
	/** One channel of one type: `category`, `channel`, `enabled` ("true" or "false"). */
	channel: async (event) => {
		const form = await event.request.formData();
		const category = String(form.get('category') ?? '');
		const channel = String(form.get('channel') ?? '') as NotificationChannel;
		if (!category || !CHANNELS.includes(channel)) return fail(400, { message: m.action_failed() });
		const done = await saveNotificationSetting(event, { category, channel, enabled: form.get('enabled') === 'true' });
		return done.ok ? { ok: true } : fail(done.status >= 400 ? done.status : 502, { message: done.message || m.action_failed() });
	},
	/** Quiet hours: "22:00-06:00", or "off". */
	quiet: async (event) => {
		const quiet = String((await event.request.formData()).get('quiet') ?? '');
		const hours = quiet === 'off' ? null : parseQuiet(quiet);
		if (quiet !== 'off' && !hours) return fail(400, { message: m.action_failed() });
		const done = await saveNotificationSetting(event, { quiet_hours: hours });
		return done.ok ? { ok: true } : fail(done.status >= 400 ? done.status : 502, { message: done.message || m.action_failed() });
	},
};
