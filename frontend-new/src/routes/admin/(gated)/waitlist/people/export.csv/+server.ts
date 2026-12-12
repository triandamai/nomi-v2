import { error } from '@sveltejs/kit';
import { audienceFrom, audienceQuery } from '$lib/admin/waitlist';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const query = audienceQuery({ ...audienceFrom(event.url.searchParams), limit: undefined });
	const response = await apiFetch(event, `/api/admin/waitlist/entries.csv${query ? `?${query}` : ''}`);
	if (!response.ok) error(response.status === 403 ? 403 : 502, { message: 'export_failed' });
	return new Response(response.body, {
		headers: {
			'content-type': response.headers.get('content-type') ?? 'text/csv; charset=utf-8',
			'content-disposition': response.headers.get('content-disposition') ?? 'attachment; filename="nomi-waitlist.csv"',
			'cache-control': 'no-store',
		},
	});
};
