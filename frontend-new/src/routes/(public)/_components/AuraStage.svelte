<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		flush?: boolean;
		children: Snippet;
	};

	let { flush = false, children }: Props = $props();
</script>

<div class="as" data-flush={flush ? '' : undefined}>
	<div class="as-aura" data-nv-aura-backdrop aria-hidden="true"></div>
	{@render children()}
</div>

<style>
	.as {
		position: relative;
		width: min(1120px, 100% - 2 * var(--ps-gutter));
		margin: 0 auto;
		padding: clamp(20px, 4.4vw, 56px);
		overflow: hidden;
		isolation: isolate;
		border-radius: calc(var(--nv-r-xl) + 10px);
		background: var(--nv-surface-2);
	}

	.as-aura {
		position: absolute;
		inset: 0;
		z-index: -1;
		pointer-events: none;
	}

	@media (max-width: 640px) {
		.as {
			padding: 12px;
		}

		.as[data-flush] {
			padding: 28px 24px 0;
		}
	}
</style>
