import { error, json } from '@sveltejs/kit';
import { isSafeSlug } from '$lib/domain/sora-labs';
import { getSoraReferenceDetail } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const slug = params.slug;
	if (!isSafeSlug(slug)) {
		return json({ ok: false, error: 'Invalid reference slug.' }, { status: 400 });
	}
	const detail = await getSoraReferenceDetail(slug);
	if (!detail) {
		return json({ ok: false, error: `Reference "${slug}" not found.` }, { status: 404 });
	}
	return json(detail);
};
