<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { children: Snippet; panel?: Snippet; bar?: Snippet };
	let { children, panel, bar }: Props = $props();
</script>

<div class="cst">
	<div class="cst-in">
		<div class="cst-app">
			{@render children()}
			{#if bar}<div class="cst-bar">{@render bar()}</div>{/if}
		</div>
		{#if panel}<div class="cst-panel">{@render panel()}</div>{/if}
	</div>
</div>

<style>
	.cst {
		container-type: size;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
	}

	.cst-in {
		display: flex;
		height: 100%;
	}

	.cst-app {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
	}

	.cst-bar {
		position: absolute;
		right: 12px;
		bottom: var(--cst-bar-bottom, 12px);
		left: 12px;
		z-index: 30;
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.cst-panel {
		display: flex;
		width: 288px;
		min-height: 0;
		flex-shrink: 0;
		border-left: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	@container (max-width: 640px) {
		.cst-in {
			flex-direction: column;
		}

		.cst-panel {
			width: 100%;
			max-height: 46%;
			border-top: 1px solid var(--nv-border);
			border-left: 0;
		}
	}
</style>
