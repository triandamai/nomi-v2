<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Menu } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import IconButton from '../actions/IconButton.svelte';
	import { panelPlacement } from './panelPlacement';
	import { mainLayout } from './mainLayout';
	import { phoneChrome } from './phoneChrome';
	import TabBar from '../chrome/TabBar.svelte';

	type Props = { sidebar: Snippet; topbar?: Snippet; panel?: Snippet; children: Snippet };
	let { sidebar, topbar, panel, children }: Props = $props();

	const placement = panelPlacement();
	const layout = mainLayout();
	const phone = phoneChrome();
	let drawerOpen = $state(false);

	function drawer(dialog: HTMLDialogElement) {
		dialog.showModal();
		const onclick = (event: MouseEvent) => {
			const target = event.target as Element | null;
			if (!target) return;
			if (target.closest('a')) {
				drawerOpen = false;
				return;
			}
			if (target === dialog) {
				drawerOpen = false;
				return;
			}
			const rect = dialog.getBoundingClientRect();
			if (
				event.clientX < rect.left ||
				event.clientX > rect.right ||
				event.clientY < rect.top ||
				event.clientY > rect.bottom
			) {
				drawerOpen = false;
			}
		};
		dialog.addEventListener('click', onclick);
		return { destroy: () => dialog.removeEventListener('click', onclick) };
	}
</script>

{#snippet side()}
	<div class="h-full w-80 shrink-0 overflow-y-auto border-l border-border-subtle bg-surface-subtle max-xl:hidden">{@render panel?.()}</div>
{/snippet}

<div
	data-app-shell
	class={['flex w-full overflow-hidden bg-bg text-text', phone.phone ? 'fixed inset-x-0' : 'h-dvh']}
	style={phone.phone ? 'top: var(--viewport-top, 0px); height: var(--viewport-height, 100dvh);' : 'height: var(--viewport-height, 100dvh);'}
>
	<div class="h-full max-lg:hidden">{@render sidebar()}</div>
	<div class="flex min-h-0 min-w-0 flex-1 flex-col">
		<header class={['flex h-13 shrink-0 items-center gap-3 border-b border-border-subtle bg-bg px-4 lg:px-6', phone.phone && phone.ownTitle && 'hidden']}>
			<span class={['lg:hidden', phone.phone && phone.tabs && !phone.drawer && 'hidden']}><IconButton icon={Menu} label={m.shell_open_nav()} variant="ghost" onclick={() => (drawerOpen = true)} /></span>
			<div class="min-w-0 flex-1">{@render topbar?.()}</div>
		</header>
		<div class="flex min-h-0 flex-1">
			<main class={['min-h-0 min-w-0 flex-1', layout.bleed ? 'flex flex-col overflow-hidden' : 'overflow-y-auto px-4 py-6 lg:px-14 lg:py-8']}>{@render children()}</main>
			{#if panel && placement.underTopbar}{@render side()}{/if}
		</div>
		{#if phone.phone && phone.tabs}<TabBar label={phone.tabs.label} tabs={phone.tabs.tabs} />{/if}
	</div>
	{#if panel && !placement.underTopbar}{@render side()}{/if}
</div>

{#if drawerOpen}
	<dialog
		use:drawer
		aria-label={m.shell_nav_drawer()}
		onclose={() => (drawerOpen = false)}
		class="fixed inset-y-0 left-0 m-0 h-dvh max-h-none w-auto border-r border-border-subtle bg-surface-subtle p-0 text-text shadow-dialog outline-none overscroll-contain backdrop:bg-overlay pb-safe"
		style="height: var(--viewport-height, 100dvh); max-width: 85vw; padding-top: env(safe-area-inset-top, 0px);"
	>
		{@render sidebar()}
	</dialog>
{/if}
