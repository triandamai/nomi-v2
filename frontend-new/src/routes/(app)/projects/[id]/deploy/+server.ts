import { isRedirect, json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import { fromTheNetwork } from '$lib/server/apiError';
import { loadDeploy } from '$lib/server/workspace';
import type { RequestHandler } from './$types';

const PUBLISH_ID = /^[a-zA-Z0-9_-]{1,128}$/;

export const GET: RequestHandler = async (event) => {
	const overview = await loadDeploy(event, event.params.id);
	return overview ? json(overview) : new Response(null, { status: 503 });
};

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const asked = (await event.request.json().catch(() => null)) as { data_tables?: unknown } | null;
	const tables = Array.isArray(asked?.data_tables) ? asked.data_tables.filter((one) => typeof one === 'string') : [];
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/deploy/publish`, { method: 'POST', body: JSON.stringify({ data_tables: tables }) });
	const said = (await response.text()).trim();
	if (fromTheNetwork(said)) return json({ error: '' }, { status: 502 });
	const answer = said.startsWith('{') ? said : JSON.stringify({ error: said.slice(0, 300) });
	return new Response(answer, { status: response.status, headers: { 'content-type': 'application/json' } });
};

export const DELETE: RequestHandler = async (event) => {
	const fromQuery = event.url.searchParams.get('publishId');
	let publishId = '';
	if (fromQuery !== null) {
		publishId = fromQuery;
	} else {
		const body = (await event.request.json().catch(() => null)) as { publishId?: unknown } | null;
		publishId = typeof body?.publishId === 'string' ? body.publishId : '';
	}
	if (!PUBLISH_ID.test(publishId)) {
		return json({ error: 'Choose a running publish to stop.' }, { status: 400 });
	}
	let response: Response;
	try {
		response = await apiFetch(
			event,
			`/api/projects/${encodeURIComponent(event.params.id)}/deploy/publishes/${encodeURIComponent(publishId)}`,
			{ method: 'DELETE' },
		);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return json({ error: "Couldn't reach Nomi to stop this publish. Try again in a moment." }, { status: 502 });
	}
	if (response.status === 204) return new Response(null, { status: 204 });
	if (!response.ok) {
		const error =
			response.status === 409
				? 'This publish already finished.'
				: response.status === 403
					? 'Only a project admin can stop a publish.'
					: response.status === 404
						? "We couldn't find that publish."
						: "Couldn't stop this publish right now. Try again in a moment.";
		return json({ error }, { status: response.status });
	}
	const publish = await response.json().catch(() => null);
	return publish ? json(publish) : new Response(null, { status: 204 });
};
