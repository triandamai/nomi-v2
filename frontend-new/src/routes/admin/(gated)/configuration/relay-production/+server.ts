import { json } from '@sveltejs/kit';
import type { SharedProductionRelayStatus } from '$lib/admin/api';
import { getJson, send } from '$lib/server/admin';
import type { RequestHandler } from './$types';

const PATH = '/api/admin/configuration/relay/production';

const refused = (problem: { status: number; message: string }) => json({ error: problem.message }, { status: problem.status >= 400 ? problem.status : 500 });

export const GET: RequestHandler = async (event) => {
	const status = await getJson<SharedProductionRelayStatus>(event, PATH);
	return status.ok ? json(status.data) : refused(status.problem);
};

export const POST: RequestHandler = async (event) => {
	const started = await send<SharedProductionRelayStatus>(event, `${PATH}/provision`, 'POST');
	return started.ok ? json(started.data) : refused(started.problem);
};
