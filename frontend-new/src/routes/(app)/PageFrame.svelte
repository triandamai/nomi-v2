<script lang="ts">
	import type { Snippet } from 'svelte';
	import { PanelLeftOpen } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import ChatWorkspaceShell from './ChatWorkspaceShell.svelte';
	import type { LayoutData } from './$types';

	type Shell = Pick<LayoutData, 'theme' | 'person' | 'recents' | 'unread' | 'usage' | 'crew'>;
	type Props = { data: Shell; title: string; acts?: Snippet; aside?: Snippet; overlays?: Snippet; children: Snippet };

	let { data, title, acts, aside, overlays, children }: Props = $props();

	let railOpen = $state(false);
	let drawerOpen = $state(false);
</script>

<ChatWorkspaceShell theme={data.theme} personName={data.person.name} recents={data.recents} unread={data.unread} usage={data.usage} crew={data.crew.rows} bind:railOpen bind:drawerOpen>
	<div class="apps-shell">
		<div class="apps-pane" data-nv-scroll>
			<header class="apps-head">
				<div class="apps-head-copy">
					<button type="button" class="apps-mobile-drawer" aria-label={m.inbox_open_navigation()} onclick={() => (drawerOpen = true)}>
						<Icon icon={PanelLeftOpen} size={18} />
						{#if data.unread > 0}
							<span class="apps-unread-dot" role="img" aria-label={m.inbox_waiting({ count: data.unread })}></span>
						{/if}
					</button>
					<h1>{title}</h1>
				</div>
				{#if acts}<div class="apps-head-acts">{@render acts()}</div>{/if}
			</header>
			<div class="apps-body">{@render children()}</div>
		</div>
		{@render aside?.()}
	</div>
	{@render overlays?.()}
</ChatWorkspaceShell>

<style>
	.apps-shell {
		container: page / inline-size;
		position: relative;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		height: 100%;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.apps-pane {
		--page-gutter: 32px;
		--page-width: 1080px;
		container-type: inline-size;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		scrollbar-gutter: stable both-edges;
	}

	.apps-head,
	.apps-body {
		width: 100%;
		max-width: calc(var(--page-width) + 2 * var(--page-gutter));
		margin-inline: auto;
	}

	.apps-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 40px var(--page-gutter) 0;
	}

	.apps-head-copy {
		display: flex;
		flex: 1 1 auto;
		min-width: 0;
		min-height: 36px;
		align-items: center;
		gap: 12px;
	}

	.apps-head h1 {
		margin: 0;
		font-size: 24px;
		line-height: 32px;
		font-weight: var(--nv-weight-medium);
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.apps-head-acts {
		display: flex;
		flex-wrap: wrap;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.apps-mobile-drawer {
		display: none;
		position: relative;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		cursor: pointer;
	}

	.apps-unread-dot {
		position: absolute;
		top: 6px;
		right: 6px;
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.apps-body {
		display: flex;
		flex: 1 0 auto;
		flex-direction: column;
		gap: 20px;
		padding: 24px var(--page-gutter) 40px;
	}

	@media (max-width: 768px) {
		.apps-pane {
			--page-gutter: 16px;
			scrollbar-gutter: auto;
			scroll-padding-block-start: 76px;
		}

		.apps-head {
			position: sticky;
			top: 0;
			z-index: 20;
			padding-block: calc(12px + env(safe-area-inset-top, 0px)) 12px;
			background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
			backdrop-filter: blur(12px);
			-webkit-backdrop-filter: blur(12px);
		}

		.apps-head h1 {
			font-size: var(--nv-text-lg);
			line-height: 24px;
			letter-spacing: -0.015em;
		}

		.apps-mobile-drawer {
			display: inline-flex;
		}

		.apps-body {
			gap: 16px;
			padding-block: 8px max(24px, env(safe-area-inset-bottom, 0px));
		}
	}
</style>
