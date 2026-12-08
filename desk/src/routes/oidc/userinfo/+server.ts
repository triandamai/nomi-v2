import { json } from '@sveltejs/kit';
import { OidcError, userinfo } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

const handler: RequestHandler = async ({ request }) => {
	try {
		return json(await userinfo(request.headers.get('authorization')), { headers: { 'cache-control': 'no-store' } });
	} catch (e) {
		if (e instanceof OidcError) return json({ error: e.code, error_description: e.description }, { status: e.status, headers: { 'www-authenticate': `Bearer error="${e.code}"` } });
		throw e;
	}
};

export const GET = handler;
export const POST = handler;
