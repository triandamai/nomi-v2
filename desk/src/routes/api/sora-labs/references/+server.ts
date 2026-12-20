import { error, json } from '@sveltejs/kit';
import { listSoraReferences } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const q = url.searchParams.get('q') ?? undefined;
	const vertical = url.searchParams.get('vertical') ?? undefined;
	const tier = url.searchParams.get('tier') ?? undefined;
	const mode = url.searchParams.get('mode') ?? undefined;
	const goldenOnly = url.searchParams.get('golden') === '1' || url.searchParams.get('golden') === 'true';
	const result = await listSoraReferences({ q, vertical, tier, mode, goldenOnly });
	return json(result);
};
