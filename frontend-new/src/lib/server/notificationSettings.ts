import { apiFetch, type ApiEvent } from './api';
import { readApiError } from './apiError';

// Settings › Notifications: every notification type with how it reaches the person (push, email,
// the in-app inbox), and quiet hours (`/api/notifications/settings`).

export type NotificationChannel = 'push' | 'email' | 'web';

export type NotificationType = {
	key: string;
	push: boolean;
	email: boolean;
	web: boolean;
	/** Channels that can't be switched off. */
	locked: NotificationChannel[];
	/** Channels this type has (chat replies and reminders are pushes only). */
	channels: NotificationChannel[];
};

export type NotificationSettings = {
	groups: { key: string; types: NotificationType[] }[];
	quiet_hours: { start: string; end: string } | null;
};

export type SettingChange = { category: string; channel: NotificationChannel; enabled: boolean } | { quiet_hours: { start: string; end: string } | null };

/** The person's notification settings, or null when they couldn't be read. */
export async function loadNotificationSettings(event: ApiEvent): Promise<NotificationSettings | null> {
	try {
		const response = await apiFetch(event, '/api/notifications/settings');
		return response.ok ? ((await response.json()) as NotificationSettings) : null;
	} catch {
		return null;
	}
}

/** Saves one change; when refused, the backend's status and reason. */
export async function saveNotificationSetting(event: ApiEvent, change: SettingChange): Promise<{ ok: true } | { ok: false; status: number; message: string }> {
	try {
		const response = await apiFetch(event, '/api/notifications/settings', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(change) });
		if (response.ok) return { ok: true };
		const said = await readApiError(response);
		return { ok: false, status: said.status, message: said.message };
	} catch {
		return { ok: false, status: 503, message: '' };
	}
}
