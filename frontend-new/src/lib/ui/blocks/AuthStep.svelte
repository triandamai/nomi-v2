<script lang="ts">
	import type { Snippet } from 'svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import StateBanner from './StateBanner.svelte';

	export type AuthStepAlert = { title: string; detail?: string; actionLabel?: string; onAction?: () => void };
	export type AuthStepLink = { label: string; href: string };

	type Props = {
		title: string;
		subtitle?: string;
		mood?: 'happy' | 'thinking';
		size?: 'md' | 'lg';
		notice?: string;
		alert?: AuthStepAlert;
		links?: AuthStepLink[];
		children?: Snippet;
	};

	let { title, subtitle, mood = 'happy', size = 'md', notice, alert, links = [], children }: Props = $props();
</script>

<div class="st-root" data-size={size}>
	<div class="st-head">
		<Mascot agent="nomi" size={32} live {mood} />
		<h1 class="st-title" tabindex="-1">{title}</h1>
		{#if subtitle}<p class="st-sub">{subtitle}</p>{/if}
	</div>

	<p class="st-notice" role="status">{notice ?? ''}</p>

	{#if alert}
		<StateBanner kind="error" title={alert.title} detail={alert.detail} actionLabel={alert.actionLabel} onAction={alert.onAction} />
	{/if}

	{@render children?.()}

	{#if links.length}
		<nav class="st-links">
			{#each links as link (link.href)}
				<a class="st-link" href={link.href}>{link.label}</a>
			{/each}
		</nav>
	{/if}
</div>

<style>
	.st-root {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 16px;
	}

	.st-head {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		text-align: start;
	}

	.st-title {
		margin: 4px 0 0;
		font-size: 19px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.02em;
		text-wrap: balance;
	}

	.st-sub {
		margin: 0;
		color: var(--nv-text-2);
		font-size: 13px;
		line-height: 1.5;
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	.st-root[data-size='lg'] {
		gap: 28px;
	}

	.st-root[data-size='lg'] .st-head {
		gap: 10px;
	}

	.st-root[data-size='lg'] .st-title {
		margin-block-start: 12px;
		font-size: clamp(26px, 5cqi, 34px);
		line-height: 1.15;
		letter-spacing: -0.025em;
	}

	.st-root[data-size='lg'] .st-sub {
		font-size: 15px;
	}

	.st-title:focus {
		outline: none;
	}

	.st-notice {
		margin: 0;
		padding: 9px 11px;
		border-radius: var(--nv-r-md);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-size: 12.5px;
		line-height: 1.45;
		overflow-wrap: anywhere;
	}

	.st-notice:empty {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.st-links {
		display: flex;
		flex-wrap: wrap;
		gap: 0 20px;
	}

	.st-link {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: var(--nv-input-border);
		text-underline-offset: 3px;
		transition:
			color var(--nv-dur-fast) ease,
			text-decoration-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.st-link:hover {
			color: var(--nv-accent-text);
			text-decoration-color: var(--nv-accent);
		}
	}

	@media (pointer: coarse) {
		.st-link {
			min-height: 44px;
			font-size: 13.5px;
		}
	}
</style>
