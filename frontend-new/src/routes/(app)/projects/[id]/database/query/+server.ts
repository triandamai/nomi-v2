import { json } from '@sveltejs/kit';
import { runDatabaseQuery } from '$lib/server/workspace';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const body = (await event.request.json().catch(() => null)) as { sql?: unknown; source?: unknown } | null;
	const sql = typeof body?.sql === 'string' ? body.sql.trim() : '';
	if (!sql) return json({ error: 'Write a SQL query first.' }, { status: 400 });
	const source = body?.source === 'production' ? 'production' : 'development';
	const outcome = await runDatabaseQuery(event, event.params.id, source, sql);
	return outcome.ok ? json(outcome.result) : json({ error: outcome.message }, { status: outcome.status });
};
