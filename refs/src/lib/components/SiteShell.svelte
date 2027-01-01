<script lang="ts">
	import type { Snippet } from 'svelte';
	import { enhance } from '$app/forms';
	import { page } from '$app/state';
	import { LogOut } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	let { actions, children }: { actions?: Snippet; children: Snippet } = $props();

	const isInStyle = $derived(page.url.pathname === '/' && page.url.searchParams.has('folder'));
	const isHere = (href: string) => {
		if (href === '/') return page.url.pathname === '/' && !isInStyle;
		return page.url.pathname.startsWith(href) || (href === '/styles' && isInStyle);
	};
	const links = $derived([
		{ href: '/', label: 'Library' },
		{ href: '/styles', label: 'Styles' },
		{ href: '/boards', label: 'Moodboards' },
		{ href: '/removed', label: 'Removed' },
		...(page.data.waiting ? [{ href: '/waiting', label: `Waiting ${page.data.waiting}` }] : []),
		{ href: '/people', label: 'People' },
	]);
</script>

<div class="site">
	<a href="#main" class="skip">Skip to main content</a>
	<header>
		<a href="/" class="brand" aria-label="Sora references"><Mascot agent="sora" size={32} /></a>
		<nav aria-label="Pages">
			{#each links as { href, label } (href)}
				<a {href} aria-current={isHere(href) ? 'page' : undefined}>{label}</a>
			{/each}
		</nav>
		<div class="actions">
			{@render actions?.()}
			<form method="POST" action="/logout" use:enhance>
				<Button type="submit" variant="ghost" size="sm" iconOnly ariaLabel="Sign out"><Icon icon={LogOut} /></Button>
			</form>
		</div>
	</header>
	<main id="main" tabindex="-1">{@render children()}</main>
</div>

<style>
	.site {
		display: flex;
		height: 100dvh;
		flex-direction: column;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	header {
		display: flex;
		min-height: 64px;
		flex-shrink: 0;
		align-items: center;
		gap: 24px;
		padding-inline: 24px;
	}

	.brand {
		display: inline-flex;
		border-radius: var(--nv-r-sm);
	}

	nav {
		display: flex;
		gap: 4px;
	}

	nav a {
		display: inline-flex;
		flex-shrink: 0;
		min-height: 36px;
		align-items: center;
		padding-inline: 10px;
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium);
		text-decoration: none;
		touch-action: manipulation;
		transition: color var(--nv-dur-fast) ease;
	}

	nav a[aria-current] {
		color: var(--nv-text);
	}

	.actions {
		display: flex;
		align-items: center;
		gap: 4px;
		margin-inline: auto -7px;
	}

	main {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		outline: none;
	}

	.skip {
		position: fixed;
		top: 8px;
		left: 8px;
		z-index: 100;
		padding: 8px 14px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-control);
		text-decoration: none;
		transform: translateY(-200%);
	}

	.skip:focus-visible {
		transform: none;
	}

	@media (hover: hover) and (pointer: fine) {
		nav a:hover {
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		header {
			min-height: 56px;
			gap: 8px;
			padding-inline: 16px;
		}

		nav a {
			min-height: 44px;
			padding-inline: 8px;
		}

		.actions {
			margin-inline-end: -14px;
		}

		.actions :global(.nv-btn) {
			min-width: 44px;
			min-height: 44px;
		}
	}

	@media (max-width: 640px) {
		header {
			flex-wrap: wrap;
			padding-top: 6px;
			row-gap: 0;
		}

		nav {
			width: 100%;
			order: 1;
			margin-inline-start: -8px;
			overflow-x: auto;
			scrollbar-width: none;
		}
	}
</style>
