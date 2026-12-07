<script lang="ts">
	import { RotateCcw, Trash2 } from '@lucide/svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import { api, openIssue } from '$lib/ui/client.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';

	let { data } = $props();
	const pm = $derived(data.pm);

	const archivedProjects = $derived(pm.projects.filter((p) => p.archived));
	const archivedIssues = $derived(pm.issues.filter((i) => i.archived));
</script>

<PageHeader title="Archive" sub="Archived projects and issues can be restored at any time or permanently deleted." />

<div class="flex flex-col gap-8">
	<section>
		<h2 class="mb-3 text-ui font-semibold">Archived projects ({archivedProjects.length})</h2>
		<div class="divide-y divide-border rounded-md border border-border bg-surface">
			{#each archivedProjects as p (p.id)}
				<div class="flex items-center gap-3 px-4 py-3">
					<ProjectIcon icon={p.icon} color={p.color} size="sm" />
					<div class="min-w-0 flex-1">
						<p class="truncate text-ui font-medium">{p.name} <span class="font-mono text-label text-text-3">{p.key}</span></p>
						<p class="truncate text-caption text-text-3">{p.description}</p>
					</div>
					<button
						type="button"
						onclick={() => api('PATCH', `/api/projects/${p.id}`, { archived: false }, `Restored ${p.key}`)}
						class="inline-flex h-7 items-center gap-1 rounded-xs border border-border px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
					>
						<RotateCcw size={12} /> Restore
					</button>
					<button
						type="button"
						onclick={() => api('DELETE', `/api/projects/${p.id}`, undefined, `Deleted ${p.key}`)}
						class="inline-flex size-7 items-center justify-center rounded-xs text-text-3 hover:bg-danger-bg hover:text-danger"
						aria-label="Delete project permanently"
					>
						<Trash2 size={13} />
					</button>
				</div>
			{:else}
				<p class="px-4 py-8 text-center text-caption text-text-3">No archived projects.</p>
			{/each}
		</div>
	</section>

	<section>
		<h2 class="mb-3 text-ui font-semibold">Archived issues ({archivedIssues.length})</h2>
		<div class="divide-y divide-border rounded-md border border-border bg-surface">
			{#each archivedIssues as i (i.id)}
				<div class="flex items-center gap-3 px-4 py-2.5">
					<StatusIcon status={i.status} size={14} />
					<span class="font-mono text-caption text-text-3 whitespace-nowrap">{i.key}</span>
					<button type="button" onclick={() => openIssue(i.id)} class="min-w-0 flex-1 truncate text-left text-ui hover:underline">{i.title}</button>
					<button
						type="button"
						onclick={() => api('PATCH', `/api/issues/${i.id}`, { archived: false }, `Restored ${i.key}`)}
						class="inline-flex h-7 items-center gap-1 rounded-xs border border-border px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
					>
						<RotateCcw size={12} /> Restore
					</button>
					<button
						type="button"
						onclick={() => api('DELETE', `/api/issues/${i.id}`, undefined, `Deleted ${i.key}`)}
						class="inline-flex size-7 items-center justify-center rounded-xs text-text-3 hover:bg-danger-bg hover:text-danger"
						aria-label="Delete issue permanently"
					>
						<Trash2 size={13} />
					</button>
				</div>
			{:else}
				<p class="px-4 py-8 text-center text-caption text-text-3">No archived issues.</p>
			{/each}
		</div>
	</section>
</div>
