<script lang="ts">
	import { Upload, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { parseJiraCsv } from '$lib/domain/projects';
	import type { Project } from '$lib/domain/types';
	import { api } from '$lib/ui/client.svelte';

	let { open, project, onclose }: { open: boolean; project: Project; onclose: () => void } = $props();

	let csv = $state('');
	let importing = $state(false);
	const preview = $derived(parseJiraCsv(csv));
	const counts = $derived({
		total: preview.length,
		epics: preview.filter((r) => r.type === 'epic').length,
		tasks: preview.filter((r) => r.type === 'task' || r.type === 'bug').length,
		subtasks: preview.filter((r) => r.type === 'subtask').length,
	});

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function onFileUpload(e: Event) {
		const f = (e.currentTarget as HTMLInputElement).files?.[0];
		if (!f) return;
		csv = await f.text();
	}

	async function submit() {
		if (!preview.length || importing) return;
		importing = true;
		try {
			const res = await api<{ imported: number; skipped: number }>(
				'POST',
				`/api/projects/${project.id}/import-jira`,
				{ csv },
				'Jira CSV imported',
			);
			csv = '';
			onclose();
		} finally {
			importing = false;
		}
	}
</script>

{#if open}
	<dialog
		use:modal
		aria-label="Import Jira CSV"
		onclose={onclose}
		onclick={(e) => e.target === e.currentTarget && onclose()}
		class="m-auto w-[min(640px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<div class="flex items-center justify-between border-b border-border px-4 py-3">
			<h2 class="text-ui font-semibold">Import Jira CSV into {project.key} · {project.name}</h2>
			<IconButton icon={X} label="Close" variant="ghost" onclick={onclose} />
		</div>
		<div class="flex flex-col gap-4 p-5">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<p class="text-caption text-text-2">Upload or paste a Jira CSV export. Epics, Tasks, Subtasks, parent links, and due dates are preserved automatically (duplicates skipped).</p>
				<label class="inline-flex cursor-pointer items-center gap-1.5 rounded-sm border border-border bg-bg px-2.5 py-1.5 text-caption text-text-2 hover:border-border-strong hover:text-text">
					<Upload size={13} /> Choose .csv file
					<input type="file" accept=".csv,text/csv" class="hidden" onchange={onFileUpload} />
				</label>
			</div>

			<textarea
				bind:value={csv}
				rows="7"
				placeholder="Summary,Issue key,Issue id,Issue Type,Status,..."
				class="w-full rounded-sm border border-border bg-bg p-3 font-mono text-label outline-none focus:border-accent"
			></textarea>

			{#if counts.total > 0}
				<div class="flex flex-wrap items-center gap-3 rounded-sm border border-border bg-bg px-3.5 py-2.5 text-caption">
					<span class="font-semibold text-accent">{counts.total} issues detected</span>
					<span class="text-text-3">·</span>
					<span class="text-text-2">{counts.epics} Epics</span>
					<span class="text-text-2">{counts.tasks} Tasks</span>
					<span class="text-text-2">{counts.subtasks} Subtasks</span>
				</div>
			{/if}
		</div>
		<div class="flex items-center justify-end gap-2 border-t border-border px-4 py-3">
			<Button variant="ghost" label="Cancel" onclick={onclose} />
			<Button label={importing ? 'Importing…' : `Import ${counts.total || ''} issues`} disabled={!counts.total || importing} onclick={submit} />
		</div>
	</dialog>
{/if}
