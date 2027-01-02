import { json } from '@sveltejs/kit';
import type { GoogleSetupStatus } from '$lib/admin/api';
import { getJson, send } from '$lib/server/admin';
import type { RequestHandler } from './$types';

const PATH = '/api/admin/configuration/hosting/google';

const refused = (problem: { status: number; message: string }) => json({ error: problem.message }, { status: problem.status >= 400 ? problem.status : 500 });

export const GET: RequestHandler = async (event) => {
	const status = await getJson<GoogleSetupStatus>(event, PATH);
	return status.ok ? json(status.data) : refused(status.problem);
};

export const POST: RequestHandler = async (event) => {
	const asked = (await event.request.json().catch(() => ({}))) as { database?: unknown; registry_key?: unknown };
	const body = {
		database: asked.database === 'standard' ? 'standard' : 'small',
		...(typeof asked.registry_key === 'string' && asked.registry_key.trim() && { registry_key: asked.registry_key.trim() }),
	};
	const started = await send<GoogleSetupStatus>(event, `${PATH}/setup`, 'POST', body);
	return started.ok ? json(started.data) : refused(started.problem);
};
