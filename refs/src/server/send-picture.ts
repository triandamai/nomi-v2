import { error } from '@sveltejs/kit';
import { pictureKey, pictureStore, type PictureSize } from './pictures';

export async function sendPicture(request: Request, id: string, size: PictureSize, tag: string | null): Promise<Response> {
	if (!tag) error(404, 'There is no picture here.');
	const headers = { 'cache-control': 'private, no-cache', etag: `"${tag}-${size}"` };
	if (request.headers.get('if-none-match') === headers.etag) return new Response(null, { status: 304, headers });
	const picture = await pictureStore(process.env).read(pictureKey(id, size));
	if (!picture) error(404, 'There is no picture here.');
	return new Response(picture, { headers: { ...headers, 'content-type': 'image/webp' } });
}
