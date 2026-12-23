import { apiFetch, type ApiEvent } from './api';

/** Where "Download my data" stands (`GET /api/account/export`). */
export type ExportJob = { kind: 'none' } | { kind: 'preparing' } | { kind: 'ready'; sizeBytes: number; expiresAt: string } | { kind: 'failed' } | { kind: 'unavailable' };

type ExportStatus = { status: 'pending' | 'building' | 'ready' | 'failed'; size_bytes: number | null; expires_at: string | null } | null;

export async function loadExport(event: ApiEvent): Promise<ExportJob> {
	try {
		const response = await apiFetch(event, '/api/account/export');
		if (!response.ok) return { kind: 'unavailable' };
		const job = (await response.json()) as ExportStatus;
		if (!job) return { kind: 'none' };
		if (job.status === 'ready' && job.expires_at) return { kind: 'ready', sizeBytes: job.size_bytes ?? 0, expiresAt: job.expires_at };
		if (job.status === 'failed') return { kind: 'failed' };
		return { kind: 'preparing' };
	} catch {
		return { kind: 'unavailable' };
	}
}
