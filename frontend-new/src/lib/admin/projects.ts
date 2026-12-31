import { m } from '$lib/paraglide/messages';
import type { AdminProject, SandboxPhase } from './api';

// Admin → Projects and Sandboxes (admin_projects.rs): how a sandbox's phase and a project's
// counts read.

const PHASES: Record<SandboxPhase, () => string> = {
	running: m.admin_sandbox_phase_running,
	waking: m.admin_sandbox_phase_waking,
	stopping: m.admin_sandbox_phase_stopping,
	stopped: m.admin_sandbox_phase_stopped,
	idle: m.admin_sandbox_phase_idle,
	error: m.admin_sandbox_phase_error,
};

export const phaseLabel = (phase: SandboxPhase): string => (PHASES[phase] ?? PHASES.idle)();

const PROVIDERS: Record<string, string> = { fly: 'Fly.io Sprites', boat: 'boat.dev', nirvana: 'Nirvana' };

export const providerLabel = (provider: string): string => PROVIDERS[provider] ?? provider;

/** A sandbox counts as active while it runs or is on its way up. */
const ACTIVE: SandboxPhase[] = ['running', 'waking'];

export function sandboxSummary(project: Pick<AdminProject, 'sandbox_phase' | 'sandbox_records'>): string {
	if (project.sandbox_records === 0) return project.sandbox_phase ? phaseLabel(project.sandbox_phase) : m.admin_projects_no_sandbox();
	const active = project.sandbox_phase && ACTIVE.includes(project.sandbox_phase) ? 1 : 0;
	return project.sandbox_records === 1 ? m.admin_projects_sandbox_one({ active: String(active) }) : m.admin_projects_sandbox_many({ active: String(active), count: String(project.sandbox_records) });
}

export function issueSummary(project: Pick<AdminProject, 'open_issues' | 'issues'>): string {
	if (project.issues === 0) return m.admin_projects_issues_none();
	if (project.open_issues === 0) return m.admin_projects_issues_none_open();
	return project.open_issues === 1 ? m.admin_projects_issues_open_one() : m.admin_projects_issues_open({ count: String(project.open_issues) });
}

/** One project's page: its four logs, then its issues. */
export const PROJECT_TABS = ['sandbox', 'crew', 'builds', 'deployments', 'issues'] as const;
export type ProjectTab = (typeof PROJECT_TABS)[number];
export type ProjectLogTab = Exclude<ProjectTab, 'issues'>;

/** Which Observability log each tab narrows to the project. */
export const PROJECT_LOGS: Record<ProjectLogTab, 'sandboxes' | 'turns' | 'builds' | 'deployments'> = { sandbox: 'sandboxes', crew: 'turns', builds: 'builds', deployments: 'deployments' };

const TAB_LABELS: Record<ProjectTab, () => string> = {
	sandbox: m.admin_project_tab_sandbox,
	crew: m.admin_project_tab_crew,
	builds: m.admin_project_tab_builds,
	deployments: m.admin_project_tab_deployments,
	issues: m.admin_project_tab_issues,
};

/** The tabs someone can open: the logs only with Observability. */
export function projectTabs(logs: boolean): { id: ProjectTab; label: string }[] {
	return PROJECT_TABS.filter((id) => logs || id === 'issues').map((id) => ({ id, label: TAB_LABELS[id]() }));
}

export function projectTab(asked: string | null, logs: boolean): ProjectTab {
	const open = projectTabs(logs).map((tab) => tab.id);
	return open.find((id) => id === asked) ?? open[0];
}
