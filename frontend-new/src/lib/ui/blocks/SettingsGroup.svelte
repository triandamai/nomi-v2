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
		padding-bottom: 4px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	h2 {
		margin: 0;
		font-size: 16px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	.sg-rows {
		display: flex;
		flex-direction: column;
	}

	.sg-rows :global(.sr-row) {
		min-height: 52px;
		padding: 8px 0;
		border-bottom: 0;
	}

	p {
		margin: 10px 0 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}
</style>
