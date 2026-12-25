import { pictureTag } from '$server/refs';
import { sendPicture } from '$server/send-picture';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params: { id }, request }) => sendPicture(request, id, 'small', await pictureTag(id, 'removed'));
