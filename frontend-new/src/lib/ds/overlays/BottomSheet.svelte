<script lang="ts">
	import type { Snippet } from 'svelte';
	import SheetHeader from '../mobile/SheetHeader.svelte';

	type Props = { open?: boolean; title: string; subtitle?: string; header?: Snippet<[() => void]>; children?: Snippet; lifted?: Snippet; onclose?: () => void };
	let { open = $bindable(false), title, subtitle, header, children, lifted, onclose }: Props = $props();

	let wasOpen = false;
	$effect(() => {
		if (wasOpen && !open) onclose?.();
		wasOpen = open;
	});

	function modal(dialog: HTMLDialogElement) {
		dialog.showModal();
		if (!dialog.querySelector('[autofocus]')) dialog.focus();
	}
</script>

{#if open}
	<dialog
		use:modal
		aria-label={title}
		tabindex="-1"
		onclose={() => (open = false)}
		onclick={(event) => {
			if (event.target === event.currentTarget) open = false;
		}}
		class="fixed inset-x-0 top-auto bottom-0 m-0 h-auto max-h-dvh w-full max-w-none bg-transparent p-0 text-text outline-none backdrop:bg-overlay"
	>
		{#if lifted}
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<div data-lifted class="flex justify-end px-4 pb-3" onclick={(event) => event.target === event.currentTarget && (open = false)}>{@render lifted()}</div>
		{/if}
		<div data-sheet class="sheet flex max-h-dvh flex-col overflow-y-auto rounded-t-sheet border-t border-border-subtle bg-surface shadow-dialog pb-safe">
			{#if header}{@render header(() => (open = false))}{:else}<SheetHeader {title} {subtitle} onclose={() => (open = false)} />{/if}
			<div class="flex flex-col pb-2">{@render children?.()}</div>
		</div>
	</dialog>
{/if}

<style>
	.sheet > :global(:first-child button) {
		position: relative;
	}
	.sheet > :global(:first-child button::after) {
		content: '';
		position: absolute;
		inset: -7px;
	}
</style>
