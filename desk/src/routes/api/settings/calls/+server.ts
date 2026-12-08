import { json } from '@sveltejs/kit';
import { requireAdmin } from '$lib/server/api';
import { meetConfigured, meetPublicUrl } from '$lib/server/meet';
import { issuerFor, oidcConfig } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ locals, url }) => {
	requireAdmin(locals);
	const oidc = oidcConfig();
	return json({
		meet: meetConfigured(),
		meetUrl: meetPublicUrl(),
		signIn: !!oidc,
		issuer: issuerFor(url.origin),
		redirectUris: oidc?.redirectUris ?? [],
	});
};
