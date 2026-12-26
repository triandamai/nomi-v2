<script lang="ts">
	import { onMount, untrack, type Snippet } from 'svelte';
	import { browser } from '$app/environment';
	import type { Theme } from '$lib/theme';
	import '$lib/ui/tokens.css';

	type Props = { theme: Theme; title: string; actions?: Snippet; children: Snippet };
	let { theme, title, actions, children }: Props = $props();

	function shownTheme(): 'light' | 'dark' {
		if (!browser) return theme === 'light' ? 'light' : 'dark';
		const chosen = document.documentElement.dataset.theme;
		if (chosen === 'light' || chosen === 'dark') return chosen;
		return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
	}

	let shown = $state(untrack(shownTheme));

	onMount(() => {
		const follow = () => (shown = shownTheme());
		follow();
		const observer = new MutationObserver(follow);
		observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
		const system = window.matchMedia('(prefers-color-scheme: light)');
		system.addEventListener('change', follow);
		return () => {
			observer.disconnect();
			system.removeEventListener('change', follow);
		};
	});
</script>

<div class="cp-root" data-nv-root data-theme={shown}>
	<header class="cp-header">
		<h1 class="cp-title">{title}</h1>
		{@render actions?.()}
	</header>
	{@render children()}
</div>

<style>
	.cp-root {
		container: console-page / inline-size;
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 24px;
		background: transparent;
	}

	.cp-header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
	}

	.cp-title {
		margin: 0;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
		line-height: 1.2;
		letter-spacing: -0.015em;
		text-wrap: balance;
	}
</style>
