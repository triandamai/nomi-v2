import { error } from '@sveltejs/kit';
import { idParam, me } from '$lib/server/api';
import { ChatError, getChatMedia } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const mediaId = idParam(params.id);

	try {
		const media = await getChatMedia(mediaId, memberId);
		if (!media) error(404, { message: 'Media not found.' });

		const etag = `"${media.sha256}"`;
		if (request.headers.get('if-none-match') === etag) {
			return new Response(null, { status: 304, headers: { etag, 'cache-control': 'private, max-age=31536000, immutable' } });
		}

		return new Response(Buffer.from(media.data), {
			status: 200,
			headers: {
				'content-type': media.mimeType,
				'content-disposition': `inline; filename="${media.filename.replace(/"/g, '')}"`,
				'cache-control': 'private, max-age=31536000, immutable',
				etag,
				'x-content-type-options': 'nosniff',
			},
		});
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
