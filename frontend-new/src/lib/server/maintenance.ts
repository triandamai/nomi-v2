import { apiUrl } from './api';
import { cachedPublic, withTimeout } from './publicCache';

export type Maintenance = { message: string | null; until: string | null };

const MAINTENANCE_TTL_MS = 30_000;
const MAINTENANCE_TIMEOUT_MS = 800;

/**
 * Whether Nomi is down for maintenance (the public `GET /api/maintenance`). A check that fails
 * lets people in: the backend being briefly unreachable isn't maintenance.
 */
export async function getMaintenance(fetchFn: typeof fetch): Promise<Maintenance | null> {
	return cachedPublic<Maintenance | null>({ key: 'maintenance', ttlMs: MAINTENANCE_TTL_MS, fallback: null }, async () => {
		const response = await fetchFn(apiUrl('/api/maintenance'), withTimeout(undefined, MAINTENANCE_TIMEOUT_MS));
		if (!response.ok) return { ok: false };
		const state = (await response.json()) as { enabled?: boolean; message?: string | null; until?: string | null };
		return { ok: true, value: state.enabled ? { message: state.message ?? null, until: state.until ?? null } : null };
	});
}
