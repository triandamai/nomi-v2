import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { LogFeed, SandboxEntry, SandboxProject } from '$lib/admin/api';
import { getJson } from '$lib/server/admin';
import { loadLog } from '$lib/server/adminLogs';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const id = event.params.project;
	const [about, log] = await Promise.all([
		getJson<LogFeed<SandboxProject>>(event, `/api/admin/logs/sandboxes/projects?project=${encodeURIComponent(id)}`),
		loadLog<SandboxEntry>(event, 'sandboxes', id),
	]);
	const project = about.ok ? about.data.entries[0] : undefined;
	if (about.ok && !project) error(404, { message: m.admin_project_missing() });
	return { ...log, id, title: project?.project_name ?? m.admin_page_sandbox_log() };
};
