import { proxyFile } from '$lib/server/fileProxy';
import type { RequestHandler } from './$types';

// An image Sora made for a chat (the chat's image block, linked as /design-images/:chat/:file), to
// the people who can open the chat; `?download` saves it under its own name.
export const GET: RequestHandler = async (event) => {
	const { sessionId, file } = event.params;
	const response = await proxyFile(event, `/api/sessions/${encodeURIComponent(sessionId)}/design/images/${encodeURIComponent(file)}`, { fallbackType: 'image/jpeg' });
	if (response.ok && event.url.searchParams.has('download')) response.headers.set('content-disposition', `attachment; filename="${file.replace(/[^\w.-]/g, '')}"`);
	return response;
};
