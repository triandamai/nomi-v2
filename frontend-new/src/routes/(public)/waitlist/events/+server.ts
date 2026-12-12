import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

const MAX_BODY = 2048;

export const POST: RequestHandler = async ({ request, fetch }) => {
	const body = await request.text();
	if (body.length > MAX_BODY) return new Response(null, { status: 413 });
	const response = await fetch(apiUrl('/api/waitlist/events'), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body }).catch(() => null);
	return new Response(null, { status: response?.status === 400 ? 400 : 204 });
};
