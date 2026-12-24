<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		topbar?: Snippet;
		arriving?: boolean;
		children: Snippet;
	};

	let { topbar, arriving = false, children }: Props = $props();
</script>

<div class="sm-page" data-arriving={arriving ? 'true' : undefined}>
	{#if topbar}
		{@render topbar()}
	{/if}
	<main id="nv-shell-main" tabindex="-1" class="sm-main">
		{@render children()}
	</main>
</div>

<style>
	.sm-page {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
	}

	.sm-main {
		position: relative;
		z-index: 1;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	@media (prefers-reduced-motion: no-preference) {
		.sm-page[data-arriving='true'] {
			animation: sm-arrive var(--nv-dur-base) var(--nv-ease-out);
		}
	}

	@keyframes sm-arrive {
		from {
			opacity: 0;
		}
	}
</style>
