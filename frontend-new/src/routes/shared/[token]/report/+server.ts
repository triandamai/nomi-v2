import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const REASONS = new Set(['spam', 'abuse', 'personal_info', 'illegal', 'other']);

export const POST: RequestHandler = async (event) => {
	const raw = await event.request.json().catch(() => null);
	if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
		return json({ error: 'invalid' }, { status: 400 });
	}
	const reason = typeof (raw as { reason?: unknown }).reason === 'string' ? (raw as { reason: string }).reason : '';
	if (!REASONS.has(reason)) {
		return json({ error: 'invalid_reason' }, { status: 400 });
	}
	const noteRaw = (raw as { note?: unknown }).note;
	const note = typeof noteRaw === 'string' ? noteRaw.trim().slice(0, 1000) : '';
	let response: Response;
	try {
		response = await apiFetch(
			event,
			`/api/shared/${encodeURIComponent(event.params.token)}/report`,
			{
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ reason, ...(note ? { note } : {}) }),
			},
			{ signedOut: 'return' },
		);
	} catch {
		return json({ error: 'unreachable' }, { status: 503 });
	}
	if (response.status === 201 || response.ok) return json({ ok: true }, { status: 201 });
	if (response.status === 429) return json({ error: 'rate_limited' }, { status: 429 });
	if (response.status === 401) return json({ error: 'sign_in' }, { status: 401 });
	if (response.status === 404) return json({ error: 'gone' }, { status: 404 });
	return json({ error: 'failed' }, { status: response.status >= 500 ? 502 : response.status });
};
