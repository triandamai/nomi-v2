import { parseRange, parseSection, parseViewport } from '$lib/admin/analytics';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	if (!event.locals.accessToken) return new Response(null, { status: 401 });
	const section = parseSection(event.url.searchParams.get('section'));
	const range = parseRange(event.url.searchParams.get('range'));
	const viewport = parseViewport(event.url.searchParams.get('viewport'));
	const path = `/api/admin/analytics/export?section=${section}&range=${range}&viewport=${viewport}`;

	try {
		const upstream = await apiFetch(event, path);
		if (!upstream.ok) {
			return new Response(null, { status: upstream.status === 403 ? 403 : 503 });
		}
		const csv = await upstream.text();
		const disposition =
			upstream.headers.get('content-disposition') ??
			`attachment; filename="nomi-analytics-${section}-${range}.csv"`;
		return new Response(csv, {
			status: 200,
			headers: {
				'content-type': 'text/csv; charset=utf-8',
				'content-disposition': disposition,
				'cache-control': 'no-store',
			},
		});
	} catch {
		return new Response(null, { status: 503 });
	}
};
