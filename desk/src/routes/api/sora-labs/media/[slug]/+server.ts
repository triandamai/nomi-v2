import { error } from '@sveltejs/kit';
import { isSafeSlug } from '$lib/domain/sora-labs';
import { getSoraReferenceHero } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const slug = params.slug;
	if (!isSafeSlug(slug)) error(400, { message: 'Invalid reference slug.' });

	const hero = await getSoraReferenceHero(slug);
	if (!hero) error(404, { message: 'Hero image not found.' });

	const etag = `"${hero.sha256}"`;
	if (request.headers.get('if-none-match') === etag) {
		return new Response(null, {
			status: 304,
			headers: {
				etag,
				'cache-control': 'private, max-age=31536000, immutable',
				'x-content-type-options': 'nosniff',
			},
		});
	}

	return new Response(Buffer.from(hero.bytes), {
		status: 200,
		headers: {
			'content-type': hero.mimeType,
			'cache-control': 'private, max-age=31536000, immutable',
			etag,
			'x-content-type-options': 'nosniff',
		},
	});
};
