<script lang="ts">
	import type { Snippet } from 'svelte';
	import { X } from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';

	// A Notion-style side peek: the page stays visible on the left while one thing is edited on the right.
	type Props = { open: boolean; title: string; meta?: Snippet; children: Snippet; footer?: Snippet; onclose: () => void };
	let { open, title, meta, children, footer, onclose }: Props = $props();

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}
</script>

{#if open}
	<dialog
		use:modal
		aria-label={title}
		onclose={onclose}
		onclick={(e) => e.target === e.currentTarget && onclose()}
		class="m-0 ml-auto h-full max-h-full w-full max-w-140 bg-transparent p-0 text-text backdrop:bg-overlay"
	>
		<div class="flex h-full flex-col border-l border-border-strong bg-surface shadow-float">
			<div class="flex h-12 shrink-0 items-center gap-2 border-b border-border px-4">
				<div class="flex min-w-0 flex-1 items-center gap-2 text-caption text-text-3">{@render meta?.()}</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={onclose} />
			</div>
			<div class="min-h-0 flex-1 overflow-y-auto px-6 py-5">{@render children()}</div>
			{#if footer}<div class="flex shrink-0 flex-wrap items-center gap-2 border-t border-border px-4 py-3">{@render footer()}</div>{/if}
		</div>
	</dialog>
{/if}
