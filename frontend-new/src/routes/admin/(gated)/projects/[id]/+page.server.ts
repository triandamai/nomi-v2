import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { can } from '$lib/admin/access';
import type { AdminProject, AdminProjectIssues, LogEntry } from '$lib/admin/api';
import { PROJECT_LOGS, projectTab } from '$lib/admin/projects';
import { getJson, mustLoad } from '$lib/server/admin';
import { loadLog } from '$lib/server/adminLogs';
import type { PageServerLoad } from './$types';

/** One project (projects: view): its sandbox, crew, build and deployment logs (observability: view) and its issues. */
export const load: PageServerLoad = async (event) => {
	const { access } = await event.parent();
	const id = event.params.id;
	const logs = can(access, 'observability', 'view');
	const tab = projectTab(event.url.searchParams.get('tab'), logs);
	const log = tab === 'issues' ? null : PROJECT_LOGS[tab];
	const [project, shown] = await Promise.all([
		getJson<AdminProject>(event, `/api/admin/projects/${encodeURIComponent(id)}`),
		log ? loadLog<LogEntry>(event, log, id) : getJson<AdminProjectIssues>(event, `/api/admin/projects/${encodeURIComponent(id)}/issues`),
	]);
	if (!project.ok && project.problem.status === 404) error(404, { message: m.admin_project_missing() });
	return {
		title: project.ok ? project.data.name : m.admin_page_projects(),
		tab,
		logs,
		project: mustLoad(project),
		...('feed' in shown ? shown : { issues: mustLoad(shown) }),
	};
};
