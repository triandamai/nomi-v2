import { error } from '@sveltejs/kit';
import { idParam } from '$lib/server/api';
import { getMemberAvatar } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params, url }) => {
	const avatar = await getMemberAvatar(idParam(params.id));
	if (!avatar) error(404, { message: 'No picture.' });
	const versioned = url.searchParams.get('v') === avatar.sha256.slice(0, 10);
	return new Response(Buffer.from(avatar.data), {
		headers: {
			'content-type': avatar.mimeType,
			'cache-control': versioned ? 'private, max-age=31536000, immutable' : 'private, no-cache',
			'content-security-policy': "default-src 'none'",
		},
	});
};
