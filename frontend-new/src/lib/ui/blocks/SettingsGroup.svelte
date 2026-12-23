<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { title?: string; note?: string; action?: Snippet; children: Snippet };

	let { title, note, action, children }: Props = $props();
	const id = $props.id();
</script>

<section class="sg" aria-labelledby={title ? id : undefined}>
	{#if title}
		<div class="sg-head"><h2 {id}>{title}</h2>{@render action?.()}</div>
	{/if}
	<div class="sg-rows">{@render children()}</div>
	{#if note}<p>{note}</p>{/if}
</section>

<style>
	.sg {
		display: flex;
		flex-direction: column;
	}

	.sg-head {
		display: flex;
		min-height: 32px;
		padding-bottom: 6px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	h2 {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text-3);
	}

	.sg-rows {
		display: flex;
		flex-direction: column;
		border-top: 1px solid var(--nv-border);
	}

	.sg-rows :global(.sr-row) {
		min-height: 56px;
		padding: 10px 0;
	}

	.sg-rows :global(.sr-row:last-child) {
		border-bottom: 1px solid var(--nv-border);
	}

	p {
		margin: 10px 0 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}
</style>
