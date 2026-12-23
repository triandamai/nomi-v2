<script lang="ts">
	import type { Snippet } from 'svelte';

	let { line, raised = false, children }: { line?: string; raised?: boolean; children?: Snippet } = $props();
</script>

<div class="place" class:raised>
	<div class="bar" class:compact={!line}>
		{#if line}<p role="status">{line}</p>{/if}
		{@render children?.()}
	</div>
</div>

<style>
	.place {
		position: absolute;
		inset: auto 16px calc(20px + env(safe-area-inset-bottom));
		z-index: 10;
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.raised {
		bottom: calc(84px + env(safe-area-inset-bottom));
	}

	.bar {
		display: flex;
		width: min(440px, 100%);
		min-height: 56px;
		align-items: center;
		gap: 6px;
		padding: 6px 6px 6px 22px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-elevated);
		box-shadow:
			0 0 0 1px var(--nv-border),
			var(--nv-shadow-float);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-variant-numeric: tabular-nums;
		pointer-events: auto;
	}

	.compact {
		width: auto;
		gap: 2px;
		padding-inline-start: 6px;
	}

	.bar :global(.nv-btn) {
		min-height: 44px;
		border-radius: var(--nv-r-pill);
	}

	p {
		overflow: hidden;
		min-width: 0;
		flex: 1;
		margin: 0;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@media (max-width: 640px) {
		.place {
			inset-inline: 12px;
			bottom: calc(12px + env(safe-area-inset-bottom));
		}

		.raised {
			bottom: calc(76px + env(safe-area-inset-bottom));
		}
	}
</style>
