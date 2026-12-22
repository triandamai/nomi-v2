import { error } from '@sveltejs/kit';
import { pictureKey, pictureStore, type PictureSize } from '$server/pictures';
import { pictureTag } from '$server/refs';
import type { RequestHandler } from './$types';

const isSize = (size: string): size is PictureSize => size === 'small' || size === 'large';

export const GET: RequestHandler = async ({ params: { id, size }, request }) => {
	const tag = isSize(size) ? await pictureTag(id) : null;
	if (!tag || !isSize(size)) error(404, 'There is no picture here.');
	const headers = { 'cache-control': 'private, no-cache', etag: `"${tag}-${size}"` };
	if (request.headers.get('if-none-match') === headers.etag) return new Response(null, { status: 304, headers });
	const picture = await pictureStore(process.env).read(pictureKey(id, size));
	if (!picture) error(404, 'There is no picture here.');
	return new Response(picture, { headers: { ...headers, 'content-type': 'image/webp' } });
};
