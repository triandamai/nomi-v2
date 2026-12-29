import type { TurnEntry } from '$lib/admin/api';
import { loadLog } from '$lib/server/adminLogs';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = (event) => loadLog<TurnEntry>(event, 'turns');
