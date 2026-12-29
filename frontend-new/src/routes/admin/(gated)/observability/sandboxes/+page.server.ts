import type { SandboxEntry } from '$lib/admin/api';
import { loadLog } from '$lib/server/adminLogs';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = (event) => loadLog<SandboxEntry>(event, 'sandboxes');
