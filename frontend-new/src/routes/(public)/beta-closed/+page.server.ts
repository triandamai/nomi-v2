import { fail, redirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { apiFetch, SIGN_IN_PATH } from '$lib/server/api';
import { getAccess, LAUNCH_DATE } from '$lib/server/platform';
import type { PageSeo } from '$lib/seo/seo';
import type { Actions, PageServerLoad } from './$types';

export type DataExport = { kind: 'none' } | { kind: 'preparing' } | { kind: 'ready'; sizeBytes: number } | { kind: 'failed' } | { kind: 'unavailable' };
export type ExportableProject = { id: string; name: string; workspace?: string };

type ExportStatus = { status: 'pending' | 'building' | 'ready' | 'failed'; size_bytes: number | null; expires_at: string | null } | null;
type ProjectList = { projects: { id: string; name: string }[] };
type OrgItem = { id: string; name: string };
type OrgList = OrgItem[] | { orgs: OrgItem[] };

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

async function fetchProjectsForOrg(event: Parameters<PageServerLoad>[0], org?: OrgItem): Promise<ExportableProject[] | null> {
	const path = org ? `/api/projects?org_id=${encodeURIComponent(org.id)}` : '/api/projects';
	const response = await apiFetch(event, path).catch(() => null);
	if (!response?.ok) return null;
	const body = (await response.json()) as ProjectList;
	return (body.projects ?? []).map(({ id, name }) => ({ id, name, ...(org ? { workspace: org.name } : {}) }));
}

async function loadProjects(event: Parameters<PageServerLoad>[0]): Promise<ExportableProject[] | null> {
	try {
		const orgRes = await apiFetch(event, '/api/orgs').catch(() => null);
		if (orgRes?.ok) {
			const raw = (await orgRes.json()) as OrgList;
			const orgs = Array.isArray(raw) ? raw : (raw.orgs ?? []);
			if (orgs.length > 0) {
				const lists = await Promise.all(orgs.map((org) => fetchProjectsForOrg(event, orgs.length > 1 ? org : undefined)));
				if (lists.every((list) => list === null)) return null;
				const seen = new Set<string>();
				const merged: ExportableProject[] = [];
				for (const list of lists) {
					for (const item of list ?? []) {
						if (!seen.has(item.id)) {
							seen.add(item.id);
							merged.push(item);
						}
					}
				}
				return merged;
			}
		}
		return await fetchProjectsForOrg(event);
	} catch {
		return null;
	}
}

export const load: PageServerLoad = async (event) => {
	if (!event.locals.accessToken) redirect(303, `${SIGN_IN_PATH}?redirect_to=${encodeURIComponent('/beta-closed')}`);
	const access = await getAccess(event);
	if (access && !access.blocked) redirect(303, '/');
	const [projects, dataExport] = await Promise.all([loadProjects(event), loadExport(event)]);
	const seo: PageSeo = { title: m.beta_closed_title(), robots: 'noindex' };
	return { launchDate: access?.launchDate ?? LAUNCH_DATE, story: access?.story ?? null, projects, dataExport, now: Date.now(), seo };
};

export const actions: Actions = {
	requestExport: async (event) => {
		const response = await apiFetch(event, '/api/account/export', { method: 'POST' }).catch(() => null);
		if (response?.ok) return { requested: true as const };
		return fail(502, { requested: false as const });
	},
};
