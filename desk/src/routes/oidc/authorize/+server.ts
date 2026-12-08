import { redirect, text } from '@sveltejs/kit';
import { authorize } from '$lib/server/oidc';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url, locals }) => {
	const result = await authorize(url.searchParams, locals.user?.id ?? null);
	if (result.kind === 'login') redirect(303, `/login?next=${encodeURIComponent(url.pathname + url.search)}`);
	if (result.kind === 'error') return text(result.message, { status: result.status, headers: { 'cache-control': 'no-store' } });
	redirect(302, result.location);
};
