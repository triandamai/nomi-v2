import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const MAX_BYTES = 16 * 1024;
const MAX_EVENTS = 30;

export const POST: RequestHandler = async (event) => {
	if (!event.locals.accessToken) return new Response(null, { status: 401 });
	const raw = await event.request.text().catch(() => '');
	if (!raw || raw.length > MAX_BYTES) return new Response(null, { status: 400 });
	let parsed: unknown;
	try {
		parsed = JSON.parse(raw);
	} catch {
		return new Response(null, { status: 400 });
	}
	const events = (parsed as { events?: unknown })?.events;
	if (!Array.isArray(events) || events.length === 0 || events.length > MAX_EVENTS) {
		return new Response(null, { status: 400 });
	}
	try {
		const res = await apiFetch(event, '/api/analytics/events', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: raw,
		});
		if (res.status === 429) return new Response(null, { status: 429 });
		return new Response(null, { status: 204 });
	} catch {
		return new Response(null, { status: 204 });
	}
};
