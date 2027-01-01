import type { AdminSandbox, SpareSandbox } from '$lib/admin/api';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

const UUID = /^[0-9a-f-]{36}$/i;

/** Every sandbox each project has had, and the ones made ahead (projects: view); `?project=` shows one project's. */
export const load: PageServerLoad = async (event) => {
	const wanted = event.url.searchParams.get('project');
	const project = wanted && UUID.test(wanted) ? wanted : null;
	const loaded = mustLoad(await getJson<{ sandboxes: AdminSandbox[]; spares?: SpareSandbox[] }>(event, `/api/admin/sandboxes${project ? `?project=${project}` : ''}`));
	const spares = loaded.ok ? (loaded.data?.spares ?? []) : [];
	return { project, ...(spares.length > 0 && { spares }), sandboxes: loaded.ok ? { ok: true as const, data: loaded.data?.sandboxes ?? [] } : loaded };
};
