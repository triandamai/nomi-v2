<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import IssueTable from '$lib/admin/ui/IssueTable.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	// Projects → a project's issues (projects: view), read only.
	let { data } = $props();

	const back = { href: '/admin/projects', label: m.admin_projects_back() };
</script>

{#if data.issues.ok}
	{@const issues = data.issues.data.issues}
	<PageHeader title={data.title} intro={m.admin_project_issues_intro()} meta={m.admin_project_issues_meta({ count: String(issues.length) })} {back} />
	<IssueTable {issues} />
{:else}
	<PageHeader title={m.admin_page_projects()} {back} />
	<LoadFailed title={m.admin_project_issues_failed()} problem={data.issues.problem} />
{/if}
