import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const PAGE = 20;

export const GET: RequestHandler = async (event) => {
	const before = Number(event.url.searchParams.get('before') ?? NaN);
	const older = Number.isInteger(before) ? `&before=${before}` : '';
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/versions?limit=${PAGE}${older}`);
	return new Response(response.ok ? response.body : null, { status: response.status, headers: { 'content-type': 'application/json' } });
};
