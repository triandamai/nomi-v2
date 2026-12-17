import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export const DELETE: RequestHandler = async (event) => {
	const raw = await event.request.json().catch(() => null);
	if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
		return json({ error: 'invalid' }, { status: 400 });
	}
	const sessionId = typeof (raw as { session_id?: unknown }).session_id === 'string' ? (raw as { session_id: string }).session_id : '';
	const shareId = typeof (raw as { share_id?: unknown }).share_id === 'string' ? (raw as { share_id: string }).share_id : '';
	if (!UUID.test(sessionId) || !UUID.test(shareId)) {
		return json({ error: 'invalid' }, { status: 400 });
	}
	let response: Response;
	try {
		response = await apiFetch(
			event,
			`/api/sessions/${encodeURIComponent(sessionId)}/shares/${encodeURIComponent(shareId)}`,
			{ method: 'DELETE' },
			{ signedOut: 'return' },
		);
	} catch {
		return json({ error: 'unreachable' }, { status: 503 });
	}
	if (response.status === 204 || response.ok) return new Response(null, { status: 204 });
	if (response.status === 401) return json({ error: 'sign_in' }, { status: 401 });
	if (response.status === 404) return json({ error: 'gone' }, { status: 404 });
	return json({ error: 'failed' }, { status: response.status >= 500 ? 502 : response.status });
};
