import { json } from '@sveltejs/kit';
import { autoconfigDevDatabase } from '$lib/server/workspace';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const outcome = await autoconfigDevDatabase(event, event.params.id);
	return outcome.ok
		? json({ connected: outcome.connected, already_connected: outcome.already_connected, url: outcome.url })
		: json({ error: outcome.message }, { status: outcome.status });
};
