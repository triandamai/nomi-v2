self.addEventListener('install', () => {
	self.skipWaiting();
});

self.addEventListener('activate', (event) => {
	event.waitUntil(self.clients.claim());
});

self.addEventListener('push', (event) => {
	if (!event.data) return;
	let payload = { title: 'Nomi Portal', body: 'New message', url: '/chat', tag: 'nomi-msg', channelId: null };
	try {
		payload = { ...payload, ...event.data.json() };
	} catch {
		payload.body = event.data.text();
	}

	event.waitUntil(
		(async () => {
			const allClients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
			const focusedSameChannel = allClients.some((c) => {
				if (c.visibilityState !== 'visible' || !c.focused) return false;
				if (!payload.channelId) return false;
				try {
					const u = new URL(c.url);
					return u.pathname === `/chat/${payload.channelId}`;
				} catch {
					return false;
				}
			});
			if (focusedSameChannel) return;

			await self.registration.showNotification(payload.title, {
				body: payload.body,
				icon: '/favicon.svg',
				badge: '/favicon.svg',
				tag: payload.tag || 'nomi-msg',
				renotify: true,
				data: { url: payload.url || '/chat' },
			});
		})(),
	);
});

self.addEventListener('notificationclick', (event) => {
	event.notification.close();
	const targetUrl = (event.notification.data && event.notification.data.url) || '/chat';

	event.waitUntil(
		(async () => {
			const allClients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
			for (const client of allClients) {
				try {
					const u = new URL(client.url);
					if (u.origin === self.location.origin) {
						await client.focus();
						if ('navigate' in client) await client.navigate(targetUrl);
						return;
					}
				} catch {}
			}
			await self.clients.openWindow(targetUrl);
		})(),
	);
});
