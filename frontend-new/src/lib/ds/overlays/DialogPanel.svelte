<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { id: string; title: string; description?: string; wide?: boolean; children?: Snippet; actions?: Snippet };
	let { id, title, description, wide = false, children, actions }: Props = $props();
</script>

<div class={['flex max-w-full flex-col overflow-hidden rounded-lg bg-surface text-text shadow-dialog', wide ? 'w-110' : 'w-105']}>
	<div class="flex flex-col gap-2.5 p-6">
		<h2 id="{id}-title" class="m-0 text-heading font-semibold text-balance text-text">{title}</h2>
		{#if description}<p id="{id}-description" class="m-0 text-ui leading-normal text-pretty text-text-2">{description}</p>{/if}
		{@render children?.()}
	</div>
	{#if actions}
		<div class="flex flex-wrap items-center justify-end gap-2 border-t border-border-subtle bg-surface-subtle px-6 py-3.5">{@render actions()}</div>
	{/if}
</div>
