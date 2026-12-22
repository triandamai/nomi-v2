<script lang="ts">
	import type { Snippet } from 'svelte';
	import { enhance } from '$app/forms';
	import { page } from '$app/state';
	import { Images, LogOut, Menu, PanelLeft, Trash2, Users } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import AppShell from '$lib/ui/shells/AppShell.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';

	type Props = { rail?: Snippet; topbar: Snippet<[Snippet]>; children: Snippet };
	let { rail, topbar, children }: Props = $props();

	const WIDE = '(min-width: 1024px)';
	let railOpen = $state(true);
	let settled = $state(false);
	let menuOpen = $state(false);

	$effect(() => {
		const wide = matchMedia(WIDE);
		const follow = () => (railOpen = wide.matches);
		follow();
		settled = true;
		wide.addEventListener('change', follow);
		return () => wide.removeEventListener('change', follow);
	});

	const links = $derived([
		{ href: '/', label: 'Library', icon: Images },
		{ href: '/removed', label: 'Removed', icon: Trash2 },
		...(page.data.person?.isAdmin ? [{ href: '/people', label: 'People', icon: Users }] : []),
	]);
	const isHere = (href: string) => page.url.pathname === href;
</script>

{#snippet spine()}
	<div class="group">
		<a href="/" class="brand" aria-label="Sora references"><Mascot agent="sora" size={32} /></a>
		{#each links as link (link.href)}
			<a href={link.href} class="item" title={link.label} aria-label={link.label} aria-current={isHere(link.href) ? 'page' : undefined}>
				<Icon icon={link.icon} />
			</a>
		{/each}
	</div>
	<div class="group">
		{#if rail}
			<button type="button" class="item" title="Filters" aria-label="Filters" aria-pressed={railOpen} onclick={() => (railOpen = !railOpen)}>
				<Icon icon={PanelLeft} />
			</button>
		{/if}
		<form method="POST" action="/logout" use:enhance>
			<button class="item" title="Sign out" aria-label="Sign out"><Icon icon={LogOut} /></button>
		</form>
	</div>
{/snippet}

{#snippet phoneMenu()}
	<div class="phone-menu">
		<Popover bind:open={menuOpen} align="end" ariaLabel="Menu">
			{#snippet trigger()}
				<Button variant="ghost" size="sm" iconOnly ariaLabel="Menu" onclick={() => (menuOpen = !menuOpen)}><Icon icon={Menu} size={18} /></Button>
			{/snippet}
			{#snippet content()}
				<nav class="menu" aria-label="Pages">
					{#each links as link (link.href)}
						<a href={link.href} class="menu-item" aria-current={isHere(link.href) ? 'page' : undefined} onclick={() => (menuOpen = false)}>
							<Icon icon={link.icon} />{link.label}
						</a>
					{/each}
					<form method="POST" action="/logout" use:enhance>
						<button class="menu-item"><Icon icon={LogOut} />Sign out</button>
					</form>
				</nav>
			{/snippet}
		</Popover>
	</div>
{/snippet}

{#snippet bar()}{@render topbar(phoneMenu)}{/snippet}

<div class="site" data-settled={settled}>
	<AppShell {railOpen} {spine} {rail} topbar={bar} railLabel="Filters" onBackdropClick={() => (railOpen = false)}>
		{@render children()}
	</AppShell>
</div>

<style>
	.site {
		display: contents;
	}

	@media (min-width: 769px) and (max-width: 1023px) {
		.site[data-settled='false'] :global(:is(.as-rail, .as-scrim)) {
			display: none;
		}
	}

	.group {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.brand {
		display: inline-flex;
		margin-bottom: 8px;
		border-radius: var(--nv-r-sm);
	}

	.item {
		display: inline-flex;
		width: 36px;
		height: 36px;
		align-items: center;
		justify-content: center;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.item[aria-current='page'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.phone-menu {
		display: none;
	}

	.menu {
		display: flex;
		min-width: 200px;
		flex-direction: column;
	}

	.menu-item {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 12px;
		padding: 0 12px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		text-decoration: none;
		cursor: pointer;
	}

	.menu-item[aria-current='page'] {
		background: var(--nv-surface-2);
	}

	@media (hover: hover) and (pointer: fine) {
		.item:hover,
		.menu-item:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	:is(.brand, .item, .menu-item):focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	@media (max-width: 768px) {
		.phone-menu {
			display: block;
		}
	}
</style>
