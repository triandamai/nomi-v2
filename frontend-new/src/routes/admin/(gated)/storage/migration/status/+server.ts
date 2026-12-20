import { json } from '@sveltejs/kit';
import type { MigrationStatusResponse } from '$lib/admin/storageMigration';
import { getJson } from '$lib/server/admin';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const res = await getJson<MigrationStatusResponse>(event, '/api/admin/storage/migration/status');
	if (!res.ok) {
		const status = res.problem.status >= 400 ? res.problem.status : 500;
		return json({ error: res.problem.message }, { status });
	}
	return json(res.data);
};
