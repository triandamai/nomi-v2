import { error, json } from '@sveltejs/kit';
import { isSafeSlug } from '$lib/domain/sora-labs';
import { getSoraReferenceDetail } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const slug = params.slug;
	if (!isSafeSlug(slug)) {
		return json({ ok: false, error: 'Invalid reference slug.' }, { status: 400 });
	}
	const modules = url.searchParams
		.getAll('modules')
		.flatMap((part) => part.split(','))
		.map((part) => part.trim())
		.filter(Boolean);
	const detail = await getSoraReferenceDetail(slug, modules.length > 0 ? { modules } : undefined);
	if (!detail) {
		return json({ ok: false, error: `Reference "${slug}" not found.` }, { status: 404 });
	}
	return json(detail);
};
