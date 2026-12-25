import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const passed = (response: Response) => new Response(response.body, { status: response.status, headers: { 'content-type': response.headers.get('content-type') ?? 'text/plain' } });

export const GET: RequestHandler = async (event) => passed(await apiFetch(event, '/api/devices/web-push/key'));

export const POST: RequestHandler = async (event) => {
	const { endpoint, keys } = (await event.request.json()) as { endpoint: string; keys: { p256dh: string; auth: string } };
	return passed(await apiFetch(event, '/api/devices/web-push', { method: 'POST', body: JSON.stringify({ endpoint, keys }) }));
};
