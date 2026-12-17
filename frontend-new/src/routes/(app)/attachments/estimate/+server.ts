import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const raw = await event.request.json().catch(() => null);
	if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
		return json({ error: 'invalid' }, { status: 400 });
	}
	const ids = (raw as { attachment_ids?: unknown }).attachment_ids;
	const modelKey = (raw as { model_key?: unknown }).model_key;
	if (!Array.isArray(ids) || ids.length === 0 || !ids.every((id) => typeof id === 'string') || typeof modelKey !== 'string' || !modelKey) {
		return json({ error: 'invalid' }, { status: 400 });
	}
	let response: Response;
	try {
		response = await apiFetch(
			event,
			'/api/attachments/estimate',
			{
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ attachment_ids: ids, model_key: modelKey }),
			},
			{ signedOut: 'return' },
		);
	} catch {
		return json({ error: 'unreachable' }, { status: 503 });
	}
	const body = await response.json().catch(() => null);
	if (!response.ok || !body) {
		return json({ error: 'estimate_failed' }, { status: response.ok ? 502 : response.status });
	}
	return json(body);
};
