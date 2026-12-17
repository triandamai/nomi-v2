import { json } from '@sveltejs/kit';
import { readRelay, retryRelaySetup } from '$lib/server/workspace';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const source = event.url.searchParams.get('source') === 'production' ? 'production' : 'development';
	const view = await readRelay(event, event.params.id, source);
	return 'error' in view ? json(view, { status: view.status }) : json(view);
};

export const POST: RequestHandler = async (event) => {
	const source = event.url.searchParams.get('source') === 'production' ? 'production' : 'development';
	const outcome = await retryRelaySetup(event, event.params.id, source);
	return outcome.ok ? json({ ok: true }, { status: 202 }) : json({ error: outcome.message }, { status: outcome.status });
};
