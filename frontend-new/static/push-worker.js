self.addEventListener('push', (event) => {
	const said = event.data ? event.data.json() : {};
	event.waitUntil(
		self.registration.showNotification(said.title || 'Nomi', {
			body: said.body || '',
			icon: '/icon-192.png',
			badge: '/icon-192.png',
			tag: said.data?.message_id || said.data?.link,
			data: said.data || {},
		}),
	);
});

function placeOf(data) {
	if (data.session_id) return `/chat/${encodeURIComponent(data.session_id)}`;
	return typeof data.link === 'string' && /^\/(?![/\\])/.test(data.link) ? data.link : '/inbox';
}

self.addEventListener('notificationclick', (event) => {
	event.notification.close();
	const target = new URL(placeOf(event.notification.data || {}), self.location.origin).href;
	event.waitUntil(
		self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then(async (windows) => {
			const open = windows.find((one) => one.url === target);
			return open ? open.focus() : self.clients.openWindow(target);
		}),
	);
});
