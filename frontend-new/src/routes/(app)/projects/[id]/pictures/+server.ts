import { apiFetch, type ApiEvent } from '$lib/server/api';
import type { RequestHandler } from './$types';

const WORDS_MAX = 800;

const answer = (response: Response) => new Response(response.body, { status: response.status, headers: { 'content-type': 'application/json', 'cache-control': 'no-store' } });
const at = (event: ApiEvent & { params: { id: string } }) => `/api/projects/${encodeURIComponent(event.params.id)}/pictures`;

export const GET: RequestHandler = async (event) => answer(await apiFetch(event, at(event)));

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = (await event.request.json().catch(() => null)) as { shows?: unknown; like?: unknown; change?: unknown } | null;
	const shows = typeof body?.shows === 'string' ? body.shows.trim().slice(0, WORDS_MAX) : '';
	if (!shows) return new Response(null, { status: 400 });
	const like = typeof body?.like === 'string' ? body.like : null;
	return answer(await apiFetch(event, at(event), { method: 'POST', body: JSON.stringify({ shows, like, change: body?.change === true }) }));
};
