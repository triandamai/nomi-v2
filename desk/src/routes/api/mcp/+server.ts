import { error, json } from '@sveltejs/kit';
import type { User } from '$lib/domain/types';
import { handleMcpMessage } from '$lib/server/mcp';
import type { RequestHandler } from './$types';

const UNAUTHORIZED = { 'www-authenticate': 'Bearer realm="nomi-portal"' };

export const POST: RequestHandler = async ({ request, locals, url }) => {
	if (!locals.agentTokenId || !locals.user) {
		return json({ jsonrpc: '2.0', id: null, error: { code: -32001, message: 'Send a Nomi Portal agent token: Authorization: Bearer npt_…' } }, { status: 401, headers: UNAUTHORIZED });
	}
	let payload: unknown;
	try {
		payload = await request.json();
	} catch {
		return json({ jsonrpc: '2.0', id: null, error: { code: -32700, message: 'Parse error' } }, { status: 400 });
	}
	const caller = { user: locals.user as User, agentName: locals.agentTokenName || 'Agent', origin: url.origin };
	const messages = Array.isArray(payload) ? payload : [payload];
	const responses = [];
	for (const m of messages) {
		const r = await handleMcpMessage((m ?? {}) as Parameters<typeof handleMcpMessage>[0], caller);
		if (r) responses.push(r);
	}
	if (!responses.length) return new Response(null, { status: 202 });
	return json(Array.isArray(payload) ? responses : responses[0]);
};

export const GET: RequestHandler = () => error(405, { message: 'This MCP server answers POST only; it opens no event stream.' });
export const DELETE: RequestHandler = () => error(405, { message: 'This MCP server keeps no sessions.' });
