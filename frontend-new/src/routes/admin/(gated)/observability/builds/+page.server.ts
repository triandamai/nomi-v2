import type { BuildEntry } from '$lib/admin/api';
import { loadLog } from '$lib/server/adminLogs';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = (event) => loadLog<BuildEntry>(event, 'builds');
