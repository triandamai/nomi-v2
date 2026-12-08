import { json } from '@sveltejs/kit';
import { jwks, oidcConfig } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = () => {
	if (!oidcConfig()) return json({ error: 'not_configured' }, { status: 404 });
	return json(jwks(), { headers: { 'cache-control': 'public, max-age=300' } });
};
