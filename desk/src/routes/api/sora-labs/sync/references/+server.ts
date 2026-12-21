import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { SoraLabsError, upsertSoraReference } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const payload = await body(request);

	const items: Array<Record<string, unknown>> = [];
	if (Array.isArray(payload.references)) {
		for (const entry of payload.references) {
			if (entry && typeof entry === 'object' && !Array.isArray(entry)) {
				items.push(entry as Record<string, unknown>);
			}
		}
	} else if (payload.reference && typeof payload.reference === 'object' && !Array.isArray(payload.reference)) {
		items.push(payload.reference as Record<string, unknown>);
	} else if (typeof payload.slug === 'string') {
		items.push(payload);
	}

	if (items.length === 0) {
		return json({ ok: false, error: 'Provide { reference } or { references: [...] }.' }, { status: 400 });
	}

	try {
		const results: Array<{ slug: string; hero_sha256: string | null }> = [];
		for (const item of items) {
			results.push(await upsertSoraReference(item, locals.user.id));
		}
		return json({ ok: true, count: results.length, references: results });
	} catch (err) {
		if (err instanceof SoraLabsError) {
			return json({ ok: false, error: err.message }, { status: err.status });
		}
		throw err;
	}
};
