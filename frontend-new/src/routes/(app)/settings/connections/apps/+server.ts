import { json } from '@sveltejs/kit';
import { browseApps, myApps } from '$lib/server/connections';
import { APPS_MORE } from '$lib/settings/apps';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const params = event.url.searchParams;
	if (params.has('mine')) return json({ apps: await myApps(event) });
	const offset = Math.max(0, Math.trunc(Number(params.get('offset')) || 0));
	return json(await browseApps(event, { q: params.get('q')?.slice(0, 80), category: params.get('category') ?? undefined, offset }, APPS_MORE));
};
