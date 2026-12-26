import { json } from '@sveltejs/kit';
import { addPicture } from '$lib/server/canvas/picture';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const form = await event.request.formData().catch(() => null);
	const [file, media, from] = [form?.get('file'), form?.get('media'), form?.get('from')];
	const picture = file instanceof File ? file : typeof media === 'string' ? media : null;
	if (!picture) return new Response(null, { status: 400 });
	const added = await addPicture(event, event.params.id, picture, typeof from === 'string' ? from : '');
	return 'src' in added ? json(added) : new Response(null, { status: added.status });
};
