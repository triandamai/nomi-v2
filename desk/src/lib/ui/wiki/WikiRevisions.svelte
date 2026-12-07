<script lang="ts">
	import { History, RotateCcw } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { WikiPage, WikiRevision } from '$lib/domain/types';
	import { api } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';

	let {
		slug,
		revisions,
		canEditWiki,
		onRestored,
		onClose,
	}: {
		slug: string;
		revisions: WikiRevision[];
		canEditWiki: boolean;
		onRestored: (page: WikiPage) => void;
		onClose: () => void;
	} = $props();

	let restoringId = $state<number | null>(null);
	const initialRevId = () => revisions[0]?.id ?? null;
	let selectedId = $state<number | null>(initialRevId());
	const selected = $derived(revisions.find((r) => r.id === selectedId) ?? revisions[0] ?? null);

	async function restore(rev: WikiRevision) {
		if (!confirm(`Restore "${rev.title}" to revision #${rev.id}?`)) return;
		restoringId = rev.id;
		try {
			const page = await api<WikiPage>('POST', `/api/wiki/${slug}/restore`, { revisionId: rev.id }, `Restored revision #${rev.id}`);
			onRestored(page);
		} finally {
			restoringId = null;
		}
	}
</script>

<section class="flex flex-col gap-4 rounded-md border border-border bg-surface p-4" aria-label="Revision history">
	<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
		<div class="flex items-center gap-2">
			<History size={16} strokeWidth={1.5} />
			<h2 class="text-body font-medium text-text">Revision history</h2>
			<span class="font-mono text-label text-text-3">{revisions.length} saved</span>
		</div>
		<Button variant="ghost" label="Close" onclick={onClose} />
	</div>

	{#if revisions.length}
		<div class="grid gap-4 md:grid-cols-[minmax(0,260px)_minmax(0,1fr)]">
			<div class="flex max-h-80 flex-col gap-1 overflow-y-auto pr-1">
				{#each revisions as rev (rev.id)}
					<button
						type="button"
						onclick={() => (selectedId = rev.id)}
						class={[
							'flex flex-col gap-0.5 rounded-sm border px-3 py-2 text-left transition-colors',
							selected?.id === rev.id ? 'border-accent bg-accent-bg' : 'border-border bg-bg hover:border-border-strong',
						]}
					>
						<div class="flex items-center justify-between gap-2">
							<span class="font-mono text-label text-text-3">#{rev.id}</span>
							<span class="text-caption text-text-3">{timeAgo(rev.createdAt)}</span>
						</div>
						<div class="truncate text-ui font-medium text-text">{rev.note || 'Saved edit'}</div>
						<div class="truncate text-caption text-text-2">{rev.editorName ?? 'System seed'}</div>
					</button>
				{/each}
			</div>

			{#if selected}
				<div class="flex min-w-0 flex-col gap-3 rounded-sm border border-border bg-bg p-3.5">
					<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-2.5">
						<div class="min-w-0">
							<div class="truncate text-ui font-semibold text-text">{selected.title}</div>
							<div class="text-caption text-text-3">{selected.editorName ?? 'System seed'} · {new Date(selected.createdAt).toLocaleString()}</div>
						</div>
						{#if canEditWiki}
							<Button
								variant="secondary"
								label="Restore this version"
								iconStart={RotateCcw}
								loading={restoringId === selected.id}
								onclick={() => restore(selected)}
							/>
						{/if}
					</div>
					<pre class="max-h-64 overflow-auto font-mono text-caption leading-code whitespace-pre-wrap text-text-2"><code>{selected.body}</code></pre>
				</div>
			{/if}
		</div>
	{:else}
		<p class="text-caption text-text-3">No revisions recorded yet.</p>
	{/if}
</section>
