import { json } from '@sveltejs/kit';
import { discovery, issuerFor, oidcConfig } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) => {
	if (!oidcConfig()) return json({ error: 'not_configured' }, { status: 404 });
	return json(discovery(issuerFor(url.origin)), { headers: { 'cache-control': 'public, max-age=300' } });
};
