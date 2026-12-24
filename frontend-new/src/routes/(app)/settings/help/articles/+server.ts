import { json } from '@sveltejs/kit';
import { getLocale } from '$lib/paraglide/runtime';
import { listDocs } from '$lib/server/docs';
import type { RequestHandler } from './$types';

const SHOWN = 3;
const MOST_QUERY = 200;

export const GET: RequestHandler = async ({ url, fetch }) => {
	const query = (url.searchParams.get('q') ?? '').trim().slice(0, MOST_QUERY);
	const found = query ? await listDocs(fetch, getLocale(), query) : [];
	return json((found ?? []).slice(0, SHOWN));
};
