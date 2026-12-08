import { json } from '@sveltejs/kit';
import { exchangeCode, issuerFor, OidcError } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

const noStore = { 'cache-control': 'no-store', pragma: 'no-cache' };

export const POST: RequestHandler = async ({ request, url }) => {
	const form = new URLSearchParams(await request.text());
	try {
		return json(await exchangeCode({ form, authorization: request.headers.get('authorization'), issuer: issuerFor(url.origin) }), { headers: noStore });
	} catch (e) {
		if (e instanceof OidcError) return json({ error: e.code, error_description: e.description }, { status: e.status, headers: noStore });
		throw e;
	}
};
