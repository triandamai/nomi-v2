import { error, json } from '@sveltejs/kit';
import { renderMarkdown } from '$lib/server/markdown';
import type { RequestHandler } from './$types';

/** Admin › Legal's Preview tab: the draft's markdown as the public page renders it. Signed in only. */
export const POST: RequestHandler = async ({ request, locals }) => {
	if (!locals.accessToken) error(401, { message: 'sign in' });
	const { markdown } = (await request.json().catch(() => ({}))) as { markdown?: unknown };
	return json({ html: await renderMarkdown(typeof markdown === 'string' ? markdown.slice(0, 200_000) : '') });
};
