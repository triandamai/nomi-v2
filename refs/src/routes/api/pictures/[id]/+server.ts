import { json } from '@sveltejs/kit';
import { agentFrom, NEEDS_KEY } from '$server/agent-keys';
import { pictureTag } from '$server/refs';
import { sendPicture } from '$server/send-picture';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params: { id }, request }) => {
	if (!(await agentFrom(request))) return json({ message: NEEDS_KEY }, { status: 401, headers: { 'WWW-Authenticate': 'Bearer realm="sora-refs"' } });
	return sendPicture(request, id, 'large', await pictureTag(id));
};
