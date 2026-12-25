import { json } from '@sveltejs/kit';
import { agentFrom, NEEDS_KEY } from '$server/agent-keys';
import { notesForAgents } from '$server/notes';
import { hashOf } from '$server/pictures';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ request }) => {
	if (!(await agentFrom(request))) return json({ message: NEEDS_KEY }, { status: 401, headers: { 'WWW-Authenticate': 'Bearer realm="sora-refs"' } });
	const body = JSON.stringify({ designs: await notesForAgents() });
	const etag = `"${hashOf(new TextEncoder().encode(body))}"`;
	const headers = { ETag: etag, 'Cache-Control': 'private, no-cache' };
	if (request.headers.get('if-none-match')?.includes(etag)) return new Response(null, { status: 304, headers });
	return new Response(body, { headers: { ...headers, 'Content-Type': 'application/json' } });
};
