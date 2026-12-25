<script lang="ts">
	type Props = { text: string; detail?: string; actionLabel?: string; onaction?: () => void };
	let { text, detail, actionLabel, onaction }: Props = $props();
</script>

<div class="ln-root">
	<p class="ln-text" role="status">
		<span>{text}</span>
		{#if detail}<span class="ln-detail">{detail}</span>{/if}
	</p>
	{#if actionLabel && onaction}
		<button type="button" class="ln-action" onclick={onaction}>{actionLabel}</button>
	{/if}
</div>

<style>
	.ln-root {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 4px 12px;
		font-size: 14px;
		line-height: 1.5;
	}

	.ln-text {
		display: flex;
		min-width: 0;
		flex-direction: column;
		margin: 0;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
		text-wrap: pretty;
	}

	.ln-detail {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.ln-action {
		position: relative;
		padding: 0;
		border: 0;
		background: none;
		color: var(--nv-text);
		font: inherit;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: var(--nv-border-strong);
		text-underline-offset: 3px;
		cursor: pointer;
		touch-action: manipulation;
	}

	.ln-action::after {
		position: absolute;
		inset: -12px -10px;
		content: '';
	}

	@media (hover: hover) and (pointer: fine) {
		.ln-action:hover {
			text-decoration-color: currentColor;
		}
	}
</style>
