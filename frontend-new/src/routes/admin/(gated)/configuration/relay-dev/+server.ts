import { json } from '@sveltejs/kit';
import type { SharedDevRelayStatus } from '$lib/admin/api';
import { getJson } from '$lib/server/admin';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const res = await getJson<SharedDevRelayStatus>(event, '/api/admin/configuration/relay/dev');
	if (!res.ok) {
		return json({ error: res.problem.message }, { status: res.problem.status >= 400 ? res.problem.status : 500 });
	}
	return json(res.data);
};
