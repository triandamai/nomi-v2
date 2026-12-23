const WORKER = '/push-worker.js';
const KEY = '/settings/notifications/push';

export type PushState = 'unavailable' | 'off' | 'on' | 'blocked';

const supported = () => 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window;

export function bytesOf(base64url: string): Uint8Array<ArrayBuffer> {
	const base64 = base64url.replaceAll('-', '+').replaceAll('_', '/');
	const text = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, '='));
	return Uint8Array.from(text, (one) => one.charCodeAt(0));
}

const worker = () => navigator.serviceWorker.getRegistration(WORKER);
const subscription = async () => (await worker())?.pushManager.getSubscription() ?? null;

async function publicKey(): Promise<string | null> {
	const response = await fetch(KEY).catch(() => null);
	return response?.ok ? ((await response.json()) as { public_key: string }).public_key : null;
}

export async function browserPush(): Promise<PushState> {
	if (!supported() || !(await publicKey())) return 'unavailable';
	if (Notification.permission === 'denied') return 'blocked';
	return Notification.permission === 'granted' && (await subscription()) ? 'on' : 'off';
}

export async function startBrowserPush(): Promise<PushState> {
	const allowed = await Notification.requestPermission();
	if (allowed === 'denied') return 'blocked';
	if (allowed !== 'granted') return 'off';
	const key = await publicKey();
	if (!key) return 'unavailable';
	await navigator.serviceWorker.register(WORKER);
	const { pushManager } = await navigator.serviceWorker.ready;
	const made = await pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: bytesOf(key) });
	const saved = await fetch(KEY, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(made) }).catch(() => null);
	if (saved?.ok) return 'on';
	await made.unsubscribe();
	throw new Error('The subscription was not saved');
}

export async function stopBrowserPush(): Promise<void> {
	if (!supported()) return;
	const registration = await worker();
	await (await registration?.pushManager.getSubscription())?.unsubscribe();
	await registration?.unregister();
}
