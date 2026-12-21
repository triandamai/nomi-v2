<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		title: string;
		hint?: string;
		control: Snippet;
	};

	let { title, hint, control }: Props = $props();
</script>

<div class="sr-row">
	<div class="sr-copy">
		<span class="sr-title">{title}</span>
		{#if hint}
			<span class="sr-hint">{hint}</span>
		{/if}
	</div>
	<div class="sr-ctrl">
		{@render control()}
	</div>
</div>

<style>
	.sr-row {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sr-row:last-child {
		border-bottom: 0;
	}

	.sr-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.sr-title {
		font-size: 13.5px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.sr-hint {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.sr-ctrl {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}
</style>
