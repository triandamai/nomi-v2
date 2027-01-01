<script lang="ts">
	import { Bot, Box, CircleDot, Hammer, Rocket } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { BuildEntry, DeploymentEntry, LogEntry, SandboxEntry, TurnEntry } from '$lib/admin/api';
	import { buildRow, deploymentRow, inProject, sandboxRow, turnRow, type LogRow } from '$lib/admin/logs';
	import { projectTabs, type ProjectLogTab, type ProjectTab } from '$lib/admin/projects';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import IssueTable from '$lib/admin/ui/IssueTable.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import LogView from '$lib/admin/ui/LogView.svelte';

	// Projects → one project (projects: view): its sandbox, crew, build and deployment logs, each the
	// Observability log narrowed to it (observability: view), and its issues.
	let { data } = $props();

	const language = getLocale();
	const back = { href: '/admin/projects', label: m.admin_projects_back() };
	const ICONS = { sandbox: Box, crew: Bot, builds: Hammer, deployments: Rocket, issues: CircleDot } as const;

	const ROWS: Record<ProjectLogTab, (entry: LogEntry) => LogRow> = {
		sandbox: (entry) => sandboxRow(entry as SandboxEntry, language),
		crew: (entry) => turnRow(entry as TurnEntry, language),
		builds: (entry) => buildRow(entry as BuildEntry, language),
		deployments: (entry) => deploymentRow(entry as DeploymentEntry, language),
	};
	const TITLES: Record<ProjectLogTab, () => string> = {
		sandbox: m.admin_page_sandbox_log,
		crew: m.admin_page_turn_log,
		builds: m.admin_page_build_log,
		deployments: m.admin_page_deployment_log,
	};
	const INTROS: Record<ProjectLogTab, () => string> = {
		sandbox: m.admin_project_logs_sandbox,
		crew: m.admin_project_logs_crew,
		builds: m.admin_project_logs_builds,
		deployments: m.admin_project_logs_deployments,
	};

	const tab = $derived(data.tab as ProjectTab);
	const tabs = $derived(projectTabs(data.logs));
	const href = (id: ProjectTab, project: string) => (id === tabs[0].id ? `/admin/projects/${project}` : `/admin/projects/${project}?tab=${id}`);
	const log = $derived.by(() => {
		if (tab === 'issues' || !data.feed) return null;
		const feed = data.feed;
		return feed.ok ? { rows: feed.data.entries.map((entry) => inProject(ROWS[tab](entry))), page: feed.data.page, more: feed.data.more } : { problem: feed.problem };
	});
</script>

{#if data.project.ok}
	{@const project = data.project.data}
	<PageHeader title={project.name} meta={m.admin_project_meta({ owner: project.owner_email ?? '—', workspace: project.workspace ?? '—' })} {back} />

	<nav aria-label={m.admin_project_sections()} class="flex flex-wrap items-center gap-1 border-b border-border pb-2">
		{#each tabs as item (item.id)}
			<a
				href={href(item.id, project.id)}
				aria-current={tab === item.id ? 'page' : undefined}
				class={[
					'inline-flex h-8.5 items-center gap-1.5 rounded-sm px-3 text-ui transition-colors',
					tab === item.id ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface hover:text-text',
				]}
			>
				<span class="inline-flex text-text-3"><Icon icon={ICONS[item.id]} size={14} /></span>
				<span>{item.label}</span>
			</a>
		{/each}
	</nav>

	{#if tab === 'issues'}
		{#if data.issues?.ok}
			<IssueTable issues={data.issues.data.issues} />
		{:else if data.issues}
			<LoadFailed title={m.admin_project_issues_failed()} problem={data.issues.problem} />
		{/if}
	{:else if log}
		<p class="text-caption text-text-2">{INTROS[tab]()}</p>
		<LogView heading="none" title={TITLES[tab]()} intro={INTROS[tab]()} path="/admin/projects/{project.id}" keep={tab === tabs[0].id ? {} : { tab }} query={data.query ?? ''} problems={data.problems ?? false} {...log} />
	{/if}
{:else}
	<PageHeader title={m.admin_page_projects()} {back} />
	<LoadFailed title={m.admin_project_failed()} problem={data.project.problem} />
{/if}
