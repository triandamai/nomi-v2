import { json } from '@sveltejs/kit';
import { readPlace } from '$lib/canvas/bridge';
import { lookOf } from '$lib/server/canvas/project';
import type { RequestHandler } from './$types';

const said = (value: unknown, most: number): string | null => (typeof value === 'string' ? value.slice(0, most) : null);

export const POST: RequestHandler = async (event) => {
	const body = (await event.request.json().catch(() => null)) as Record<string, unknown> | null;
	const at = readPlace(body?.at);
	const tag = said(body?.tag, 40);
	if (!body || !at || !tag) return new Response(null, { status: 400 });
	return json(await lookOf(event, event.params.id, { at, tag, text: said(body.text, 2000)?.replace(/\s+/g, ' ').trim() || null, href: said(body.href, 1000), src: said(body.src, 1000) }));
};
