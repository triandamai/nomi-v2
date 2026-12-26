<script lang="ts">
	import type { Snippet } from 'svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	let { line, heading = false, children }: { line: string; heading?: boolean; children?: Snippet } = $props();
</script>

<div class="quiet">
	<div class="aura" data-nv-aura-backdrop aria-hidden="true"></div>
	<Mascot agent="sora" size={96} />
	<svelte:element this={heading ? 'h1' : 'p'} class="line">{line}</svelte:element>
	{#if children}<div class="actions">{@render children()}</div>{/if}
</div>

<style>
	.quiet {
		position: relative;
		display: flex;
		min-height: 360px;
		flex: 1;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 16px;
		padding: 48px 24px;
		text-align: center;
	}

	.aura {
		position: absolute;
		inset: 0;
		opacity: 0.6;
		mask-image: radial-gradient(closest-side, black, transparent);
		pointer-events: none;
	}

	.quiet > :global(:not(.aura)) {
		position: relative;
	}

	.line {
		max-width: 44ch;
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-regular);
		text-wrap: balance;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}
</style>
