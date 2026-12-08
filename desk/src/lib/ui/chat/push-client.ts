import { browser } from '$app/environment';

function urlBase64ToUint8Array(base64String: string): Uint8Array<ArrayBuffer> {
	const padding = '='.repeat((4 - (base64String.length % 4)) % 4);
	const base64 = (base64String + padding).replace(/-/g, '+').replace(/_/g, '/');
	const rawData = atob(base64);
	const buf = new ArrayBuffer(rawData.length);
	const outputArray = new Uint8Array(buf);
	for (let i = 0; i < rawData.length; ++i) {
		outputArray[i] = rawData.charCodeAt(i);
	}
	return outputArray;
}

export function isPushSupported(): boolean {
	return browser && 'Notification' in window && 'serviceWorker' in navigator && 'PushManager' in window;
}

export function getNotificationPermission(): NotificationPermission | 'unsupported' {
	if (!browser || !('Notification' in window)) return 'unsupported';
	return Notification.permission;
}

export async function registerPortalSw(): Promise<ServiceWorkerRegistration | null> {
	if (!browser || !('serviceWorker' in navigator)) return null;
	try {
		return await navigator.serviceWorker.register('/sw.js', { scope: '/' });
	} catch {
		return null;
	}
}

export async function getCurrentPushSubscription(): Promise<PushSubscription | null> {
	if (!isPushSupported()) return null;
	const reg = await registerPortalSw();
	if (!reg) return null;
	try {
		return await reg.pushManager.getSubscription();
	} catch {
		return null;
	}
}

export async function enableBrowserAndPushNotifications(vapidPublicKey: string | null): Promise<{
	permission: NotificationPermission | 'unsupported';
	subscribed: boolean;
	error?: string;
}> {
	if (!browser || !('Notification' in window)) {
		return { permission: 'unsupported', subscribed: false, error: 'Notifications are not supported in this browser.' };
	}

	const permission = await Notification.requestPermission();
	if (permission !== 'granted') {
		return { permission, subscribed: false, error: 'Browser notification permission was not granted.' };
	}

	if (!vapidPublicKey || !isPushSupported()) {
		return { permission, subscribed: false };
	}

	const reg = await registerPortalSw();
	if (!reg) return { permission, subscribed: false, error: 'Could not register service worker.' };

	try {
		let sub = await reg.pushManager.getSubscription();
		if (!sub) {
			sub = await reg.pushManager.subscribe({
				userVisibleOnly: true,
				applicationServerKey: urlBase64ToUint8Array(vapidPublicKey),
			});
		}
		const json = sub.toJSON();
		if (!json.endpoint || !json.keys?.p256dh || !json.keys?.auth) {
			return { permission, subscribed: false, error: 'Browser returned an incomplete push subscription.' };
		}
		const res = await fetch('/api/push/subscribe', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				endpoint: json.endpoint,
				keys: { p256dh: json.keys.p256dh, auth: json.keys.auth },
			}),
		});
		if (!res.ok) return { permission, subscribed: false, error: 'Could not save push subscription on server.' };
		return { permission, subscribed: true };
	} catch (e) {
		return { permission, subscribed: false, error: e instanceof Error ? e.message : 'Push subscription failed.' };
	}
}

export async function disablePushOnThisDevice(): Promise<boolean> {
	const sub = await getCurrentPushSubscription();
	if (!sub) return false;
	const endpoint = sub.endpoint;
	await sub.unsubscribe().catch(() => {});
	await fetch('/api/push/subscribe', {
		method: 'DELETE',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ endpoint }),
	}).catch(() => {});
	return true;
}

export function updateAppBadge(count: number) {
	if (!browser) return;
	const nav = navigator as Navigator & { setAppBadge?: (n: number) => Promise<void>; clearAppBadge?: () => Promise<void> };
	if (count > 0 && typeof nav.setAppBadge === 'function') {
		void nav.setAppBadge(count).catch(() => {});
	} else if (count <= 0 && typeof nav.clearAppBadge === 'function') {
		void nav.clearAppBadge().catch(() => {});
	}
}
