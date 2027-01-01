import type { RequestEvent } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';

export type PartStep = 'init' | 'part' | 'complete' | 'abort';

const PART_HEADERS = ['content-type', 'x-upload-id', 'x-part-number', 'x-media-id', 'x-file-name'];

export async function forwardMediaPart(event: RequestEvent<{ id: string }>, step: PartStep): Promise<Response> {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const headers = new Headers();
	if (step === 'part') {
		for (const name of PART_HEADERS) {
			const value = event.request.headers.get(name);
			if (value) headers.set(name, value);
		}
	} else {
		headers.set('content-type', 'application/json');
	}
	const body = step === 'part' ? await event.request.arrayBuffer() : await event.request.text();
	const upstream = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/media/upload/${step}`, { method: 'POST', headers, body }, { signedOut: 'return' });
	return new Response(upstream.body, { status: upstream.status, headers: { 'content-type': upstream.headers.get('content-type') ?? 'application/json' } });
}
