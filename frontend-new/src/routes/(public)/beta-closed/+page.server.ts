import { fail, redirect } from '@sveltejs/kit';
import { apiFetch, SIGN_IN_PATH } from '$lib/server/api';
import { getAccess, LAUNCH_DATE } from '$lib/server/platform';
import type { Actions, PageServerLoad } from './$types';

export type DataExport = { kind: 'none' } | { kind: 'preparing' } | { kind: 'ready'; sizeBytes: number } | { kind: 'failed' } | { kind: 'unavailable' };

type ExportStatus = { status: 'pending' | 'building' | 'ready' | 'failed'; size_bytes: number | null; expires_at: string | null } | null;
type ProjectList = { projects: { id: string; name: string }[] };

async function loadExport(event: Parameters<PageServerLoad>[0]): Promise<DataExport> {
	try {
		const response = await apiFetch(event, '/api/account/export');
		if (!response.ok) return { kind: 'unavailable' };
		const job = (await response.json()) as ExportStatus;
		if (!job) return { kind: 'none' };
		if (job.status === 'ready' && job.expires_at) return { kind: 'ready', sizeBytes: job.size_bytes ?? 0 };
		return job.status === 'failed' ? { kind: 'failed' } : { kind: 'preparing' };
	} catch {
		return { kind: 'unavailable' };
	}
}

async function loadProjects(event: Parameters<PageServerLoad>[0]): Promise<{ id: string; name: string }[] | null> {
	try {
		const response = await apiFetch(event, '/api/projects');
		if (!response.ok) return null;
		return ((await response.json()) as ProjectList).projects.map(({ id, name }) => ({ id, name }));
	} catch {
		return null;
	}
}

export const load: PageServerLoad = async (event) => {
	if (!event.locals.accessToken) redirect(303, `${SIGN_IN_PATH}?redirect_to=${encodeURIComponent('/beta-closed')}`);
	const access = await getAccess(event);
	if (access && !access.blocked) redirect(303, '/');
	const [projects, dataExport] = await Promise.all([loadProjects(event), loadExport(event)]);
	return { launchDate: access?.launchDate ?? LAUNCH_DATE, story: access?.story ?? null, projects, dataExport, now: Date.now() };
};

export const actions: Actions = {
	requestExport: async (event) => {
		const response = await apiFetch(event, '/api/account/export', { method: 'POST' }).catch(() => null);
		if (response?.ok) return { requested: true as const };
		return fail(502, { requested: false as const });
	},
};
