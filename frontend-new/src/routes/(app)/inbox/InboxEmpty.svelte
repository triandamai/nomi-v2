<script lang="ts">
	import type { Snippet } from 'svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	let { title, children }: { title: string; children?: Snippet } = $props();
</script>

<div class="empty">
	<span class="aura" data-nv-aura-halo aria-hidden="true"></span>
	<span class="crew" aria-hidden="true">
		<Mascot agent="nomi" size={32} live />
		<Mascot agent="kala" size={32} live />
	</span>
	<p>{title}</p>
	{@render children?.()}
</div>

<style>
	.empty {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 16px;
		padding: 96px 16px;
		text-align: center;
	}

	.aura {
		position: absolute;
		top: 64px;
		width: 240px;
		height: 120px;
		border-radius: var(--nv-r-pill);
		opacity: 0.4;
		pointer-events: none;
	}

	.crew {
		position: relative;
		display: inline-flex;
		gap: 12px;
	}

	p {
		position: relative;
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		text-wrap: balance;
	}
</style>
