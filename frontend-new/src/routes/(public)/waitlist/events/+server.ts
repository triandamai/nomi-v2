import { apiUrl } from '$lib/server/api';
import { dailyVisitorId } from '$lib/server/visitor';
import type { RequestHandler } from './$types';

const MAX_BODY = 2048;
const OLD_VISITOR_COOKIE = 'nm_vid';

function oneEvent(body: string): Record<string, unknown> | null {
	try {
		const event: unknown = JSON.parse(body);
		return event && typeof event === 'object' && !Array.isArray(event) ? (event as Record<string, unknown>) : null;
	} catch {
		return null;
	}
}

function addressOf(getClientAddress: () => string): string {
	try {
		return getClientAddress();
	} catch {
		return '';
	}
}

const optedOut = (headers: Headers) => headers.get('sec-gpc') === '1' || headers.get('dnt') === '1';

export const POST: RequestHandler = async ({ request, fetch, cookies, getClientAddress }) => {
	if (cookies.get(OLD_VISITOR_COOKIE)) cookies.delete(OLD_VISITOR_COOKIE, { path: '/', httpOnly: false });
	const body = await request.text();
	if (body.length > MAX_BODY) return new Response(null, { status: 413 });
	const event = oneEvent(body);
	if (!event) return new Response(null, { status: 400 });
	if (optedOut(request.headers)) return new Response(null, { status: 204 });
	const visitor_id = dailyVisitorId(addressOf(getClientAddress), request.headers.get('user-agent') ?? '');
	const response = await fetch(apiUrl('/api/waitlist/events'), {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify({ ...event, visitor_id }),
	}).catch(() => null);
	return new Response(null, { status: response?.status === 400 ? 400 : 204 });
};
