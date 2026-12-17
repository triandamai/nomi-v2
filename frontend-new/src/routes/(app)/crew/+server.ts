import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, '/api/agents/templates').catch(() => null);
	if (!response || !response.ok) {
		return json({ templates: [] });
	}
	const data = await response.json().catch(() => ({ templates: [] }));
	return json(data);
};

export const POST: RequestHandler = async (event) => {
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object') {
		return json({ error: 'Please fill in your crew details and try again.' }, { status: 400 });
	}
	const response = await apiFetch(event, '/api/agents', {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify(body),
	}).catch(() => null);

	if (!response) {
		return json({ error: "Couldn't reach Nomi right now. Please try again." }, { status: 503 });
	}
	if (response.ok) {
		const data = await response.json().catch(() => null);
		return json(data, { status: 201 });
	}
	if (response.status === 409) {
		return json({ error: 'You already have a crew with that name. Pick a different name.' }, { status: 409 });
	}
	if (response.status === 402) {
		return json({ error: 'Upgrade your plan to add more custom crew.' }, { status: 402 });
	}
	if (response.status === 400) {
		return json({ error: 'Give your crew both a name and a short job description.' }, { status: 400 });
	}
	return json({ error: "Couldn't create that crew right now. Please try again." }, { status: 500 });
};
