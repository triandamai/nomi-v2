import { json } from '@sveltejs/kit';
import { searchFrom } from '$server/read-search';
import { countMatches } from '$server/search';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url }) => json(await countMatches(searchFrom(url.searchParams)), { headers: { 'Cache-Control': 'private, no-store' } });
