import { error } from '@sveltejs/kit';
import type { PictureSize } from '$server/pictures';
import { pictureTag } from '$server/refs';
import { sendPicture } from '$server/send-picture';
import type { RequestHandler } from './$types';

const isSize = (size: string): size is PictureSize => size === 'small' || size === 'large';

export const GET: RequestHandler = async ({ params: { id, size }, request }) => {
	if (!isSize(size)) error(404, 'There is no picture here.');
	return sendPicture(request, id, size, await pictureTag(id));
};
