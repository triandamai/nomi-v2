<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronLeft } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		title: string;
		phone?: boolean;
		nested?: boolean;
		theme?: 'dark' | 'light' | 'system';
		back?: { href: string; label: string };
		actions?: Snippet;
		children: Snippet;
	};

	let { title, phone = false, nested = false, theme = 'system', back, actions, children }: Props = $props();
</script>

{#if phone}
	<div class="ssc-phone" data-nv-root data-theme={theme}>
		<header class="ssc-bar">
			{#if back}<a class="ssc-back" href={back.href} aria-label={back.label}><Icon icon={ChevronLeft} size={20} /></a>{/if}
			<h1>{title}</h1>
			<span class="ssc-actions">{@render actions?.()}</span>
		</header>
		<div class="ssc-scroll" data-nv-scroll><div class="ssc-in">{@render children()}</div></div>
	</div>
{:else}
	<div class="ssc">
		<header class="ssc-head">
			<div class="ssc-title">
				{#if nested && back}<a class="ssc-back" href={back.href} aria-label={back.label} data-sveltekit-noscroll><Icon icon={ChevronLeft} size={18} /></a>{/if}
				<h1>{title}</h1>
			</div>
			<span class="ssc-actions">{@render actions?.()}</span>
		</header>
		<div class="ssc-in">{@render children()}</div>
	</div>
{/if}

<style>
	.ssc {
		padding: 0 32px 40px;
		font-family: var(--nv-font-sans);
		color: var(--nv-text);
	}

	h1 {
		overflow: hidden;
		margin: 0;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-lg);
		font-weight: var(--nv-weight-medium);
		line-height: 1.35;
	}

	.ssc-head {
		position: sticky;
		z-index: 2;
		top: 0;
		display: flex;
		height: 56px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		margin: 0 -32px 12px;
		padding: 0 56px 0 32px;
		background: var(--nv-surface);
	}

	.ssc-title {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 4px;
	}

	.ssc-title .ssc-back {
		width: 32px;
		height: 32px;
		margin-inline-start: -10px;
	}

	.ssc-actions {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.ssc-in {
		display: flex;
		flex-direction: column;
		gap: 28px;
	}

	.ssc-in > :global(:is(section:has(h2), [data-section]):not(:first-child, .nv-tabs-bar + *)) {
		padding-top: 24px;
		border-top: 1px solid var(--nv-border);
	}

	.ssc-phone {
		position: fixed;
		inset: 0;
		z-index: 20;
		display: flex;
		flex-direction: column;
		background: var(--nv-bg);
		font-family: var(--nv-font-sans);
		color: var(--nv-text);
	}

	.ssc-bar {
		display: grid;
		min-height: 52px;
		flex-shrink: 0;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		padding: env(safe-area-inset-top, 0) 6px 0;
	}

	.ssc-bar h1 {
		grid-column: 2;
		font-size: 16px;
	}

	.ssc-bar .ssc-actions {
		grid-column: 3;
		justify-self: end;
		padding-inline-end: 6px;
	}

	.ssc-back {
		display: inline-flex;
		width: 44px;
		height: 44px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		color: var(--nv-text);
	}

	.ssc-back:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -4px;
	}

	.ssc-scroll {
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.ssc-scroll .ssc-in {
		padding: 20px 16px max(32px, env(safe-area-inset-bottom, 0px));
	}
</style>
