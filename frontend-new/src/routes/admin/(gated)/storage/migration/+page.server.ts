import type { MigrationStatusResponse } from '$lib/admin/storageMigration';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const status = mustLoad(await getJson<MigrationStatusResponse>(event, '/api/admin/storage/migration/status'));
	return { status };
};
