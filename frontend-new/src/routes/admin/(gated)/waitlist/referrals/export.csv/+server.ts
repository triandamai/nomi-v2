import { error } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const params = new URLSearchParams();
	const q = (event.url.searchParams.get('q') ?? '').trim();
	const status = (event.url.searchParams.get('status') ?? '').trim();
	if (q) params.set('q', q);
	if (status === 'eligible' || status === 'disqualified') params.set('status', status);
	const query = params.toString();
	const response = await apiFetch(event, `/api/admin/waitlist/referrals.csv${query ? `?${query}` : ''}`);
	if (!response.ok) error(response.status === 403 ? 403 : 502, { message: 'export_failed' });
	return new Response(response.body, {
		headers: {
			'content-type': response.headers.get('content-type') ?? 'text/csv; charset=utf-8',
			'content-disposition': response.headers.get('content-disposition') ?? 'attachment; filename="nomi-waitlist-referrals.csv"',
			'cache-control': 'no-store',
		},
	});
};
