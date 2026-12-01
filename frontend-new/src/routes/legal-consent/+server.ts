import { acceptLegal } from '$lib/server/legal';
import type { RequestHandler } from './$types';

/**
 * The consent gate's Agree (Legal / Acceptance gate, Welcome consent): `POST { marketing }` agrees
 * to the Terms and the Privacy Policy from the web, and turns news and offers on only when the
 * welcome's opt-in was ticked. 204, or the status that stopped it.
 */
export const POST: RequestHandler = async (event) => {
	if (!event.locals.accessToken) return new Response(null, { status: 401 });
	const body = (await event.request.json().catch(() => ({}))) as { marketing?: unknown };
	const result = await acceptLegal(event, { marketing: body?.marketing === true });
	return new Response(null, { status: result.ok ? 204 : result.status });
};
