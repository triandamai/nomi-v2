import { error, json } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { ChatError, storeChatMedia } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });

	let form: FormData;
	try {
		form = await request.formData();
	} catch {
		error(400, { message: 'Expected multipart form data.' });
	}

	const channelId = Number(form.get('channelId'));
	const file = form.get('file');
	if (!Number.isInteger(channelId) || channelId <= 0) error(400, { message: 'Invalid channelId.' });
	if (!(file instanceof File)) error(400, { message: 'Missing image file.' });

	const width = form.get('width') ? Number(form.get('width')) : null;
	const height = form.get('height') ? Number(form.get('height')) : null;
	const originalBytes = form.get('originalBytes') ? Number(form.get('originalBytes')) : null;
	const bytes = new Uint8Array(await file.arrayBuffer());

	try {
		const media = await storeChatMedia(channelId, memberId, {
			filename: file.name || 'image.webp',
			bytes,
			width: width && Number.isFinite(width) ? width : null,
			height: height && Number.isFinite(height) ? height : null,
			originalBytes: originalBytes && Number.isFinite(originalBytes) ? originalBytes : null,
		});
		return json({ media }, { status: 201 });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
