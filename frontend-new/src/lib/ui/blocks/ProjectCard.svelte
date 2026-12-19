<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ArrowUpRight, Download } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';

	export type ProjectCardStatus = 'live' | 'building' | 'draft' | 'attention' | 'failed';
	export type ProjectCardTone = 'accent' | 'warn' | 'danger' | 'neutral';
	export type ProjectCardActionTone = 'neutral' | 'accent' | 'ghost';

	type Props = {
		name: string;
		url?: string;
		urlHref?: string;
		href?: string;
		summary?: string;
		agent?: CrewId;
		status?: ProjectCardStatus;
		statusLabel?: string;
		statusTone?: ProjectCardTone;
		version?: string;
		tablesCount?: number;
		versionsCount?: number;
		updated?: string;
		metaItems?: string[];
		exportLabel?: string;
		exportHref?: string;
		openLabel?: string;
		actionLabel?: string;
		actionTone?: ProjectCardActionTone;
		menuOpen?: boolean;
		titleSlot?: Snippet;
		menu?: Snippet;
		onExport?: () => void;
		onOpen?: () => void;
		onAction?: () => void;
		class?: string;
	};

	let {
		name,
		url = '',
		urlHref,
		href,
		summary = '',
		agent = 'koda',
		status = 'live',
		statusLabel,
		statusTone,
		version = 'v3',
		tablesCount = 3,
		versionsCount = 4,
		updated = '2m ago',
		metaItems,
		exportLabel = 'Export',
		exportHref,
		openLabel = 'Open workspace',
		actionLabel,
		actionTone = 'neutral',
		menuOpen = false,
		titleSlot,
		menu,
		onExport,
		onOpen,
		onAction,
		class: className = '',
	}: Props = $props();

	const resolvedTone = $derived<ProjectCardTone>(
		statusTone ??
			(status === 'live'
				? 'accent'
				: status === 'building' || status === 'attention'
					? 'warn'
					: status === 'failed'
						? 'danger'
						: 'neutral'),
	);

	const resolvedStatusLabel = $derived(
		statusLabel ??
			(status === 'live'
				? `Live · ${version}`
				: status === 'building'
					? 'Building'
					: status === 'attention'
						? 'Needs attention'
						: status === 'failed'
							? 'Failed'
							: 'Draft'),
	);

	const resolvedMeta = $derived(
		metaItems ?? [`${tablesCount} DB tables`, `${versionsCount} versions`, `Updated ${updated}`],
	);
</script>

<article
	aria-label={name}
	class={`pj-card ${className}`.trim()}
	data-pj-card="true"
	data-status={status}
	data-menu-open={menuOpen ? 'true' : undefined}
>
	<div class="pj-top">
		<div class="pj-id">
			<span class="pj-mascot" aria-hidden="true">
				<Mascot {agent} size={20} live={false} />
			</span>
			<div class="pj-copy">
				{#if titleSlot}
					{@render titleSlot()}
				{:else}
					<h3 class="pj-name">
						{#if href}
							<a {href} class="pj-title-link">{name}</a>
						{:else}
							{name}
						{/if}
					</h3>
					{#if urlHref && url}
						<a
							href={urlHref}
							target="_blank"
							rel="noopener noreferrer"
							class="pj-url pj-url-link"
						>
							{url}
						</a>
					{:else if url}
						<span class="pj-url">{url}</span>
					{/if}
				{/if}
			</div>
		</div>

		<div class="pj-top-end">
			<Badge tone={resolvedTone}>{resolvedStatusLabel}</Badge>
			{#if menu}
				<div class="pj-menu-slot">
					{@render menu()}
				</div>
			{/if}
		</div>
	</div>

	{#if summary}
		<p class="pj-desc">{summary}</p>
	{/if}

	{#if resolvedMeta.length > 0}
		<div class="pj-meta">
			{#each resolvedMeta as item, idx (idx)}
				<span>{item}</span>
			{/each}
		</div>
	{/if}

	<div class="pj-actions">
		{#if exportHref}
			<a href={exportHref} class="pj-ghost">
				<Icon icon={Download} size={13} />
				<span>{exportLabel}</span>
			</a>
		{:else}
			<button type="button" class="pj-ghost" onclick={() => onExport?.()}>
				<Icon icon={Download} size={13} />
				<span>{exportLabel}</span>
			</button>
		{/if}

		{#if actionLabel && onAction}
			<button type="button" class="pj-open" data-tone={actionTone} onclick={() => onAction?.()}>
				<span>{actionLabel}</span>
			</button>
		{:else if href}
			<a {href} class="pj-open">
				<span>{openLabel}</span>
				<Icon icon={ArrowUpRight} size={13} />
			</a>
		{:else}
			<button type="button" class="pj-open" onclick={() => onOpen?.()}>
				<span>{openLabel}</span>
				<Icon icon={ArrowUpRight} size={13} />
			</button>
		{/if}
	</div>
</article>

<style>
	.pj-card {
		container-type: inline-size;
		position: relative;
		display: flex;
		min-width: 0;
		width: 100%;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
		transition:
			border-color var(--nv-dur-fast) ease,
			background var(--nv-dur-fast) ease;
	}

	.pj-card[data-menu-open='true'] {
		z-index: 30;
	}

	.pj-card[data-menu-open='true'] .pj-menu-slot {
		z-index: 20;
	}

	@media (hover: hover) and (pointer: fine) {
		.pj-card:hover {
			border-color: var(--nv-border-strong);
		}
	}

	.pj-top {
		display: flex;
		flex-wrap: nowrap;
		align-items: flex-start;
		justify-content: space-between;
		gap: 8px;
	}

	.pj-id {
		display: flex;
		min-width: 0;
		flex: 1 1 0;
		align-items: center;
		gap: 12px;
	}

	.pj-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.pj-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.pj-name {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.pj-title-link {
		display: block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: inherit;
		text-decoration: none;
		transition: color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.pj-title-link:hover {
			color: var(--nv-accent-text);
			text-decoration: underline;
			text-underline-offset: 2px;
		}
	}

	.pj-url {
		display: block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.pj-url-link {
		position: relative;
		z-index: 2;
		text-decoration: none;
		transition: color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.pj-url-link:hover {
			color: var(--nv-accent-text);
			text-decoration: underline;
			text-underline-offset: 2px;
		}
	}

	.pj-top-end {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
		max-width: 56%;
	}

	.pj-top-end :global(.nv-badge) {
		height: 22px;
		padding-inline: 8px;
		font-size: 11px;
		font-weight: 600;
		min-width: 0;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.pj-top-end :global(.nv-badge[data-tone='warn']) {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.pj-menu-slot {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
	}

	.pj-desc {
		margin: 0;
		flex: 1;
		font-size: var(--nv-text-control);
		line-height: 1.5;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.pj-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 12px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pj-actions {
		position: relative;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.pj-ghost,
	.pj-open {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		height: 32px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		font-size: var(--nv-text-control);
		font-weight: 500;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pj-ghost:not(:disabled):active,
	.pj-open:not(:disabled):active {
		transform: scale(0.96);
	}

	.pj-ghost {
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	.pj-open {
		border: 1px solid transparent;
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.pj-open[data-tone='accent'] {
		border-color: color-mix(in oklab, var(--nv-accent) 28%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.pj-open[data-tone='ghost'] {
		border-color: var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	@media (hover: hover) and (pointer: fine) {
		.pj-ghost:hover,
		.pj-open[data-tone='ghost']:hover {
			color: var(--nv-text);
			border-color: var(--nv-border-strong);
		}

		.pj-open:hover {
			background: var(--nv-surface-hover);
		}

		.pj-open[data-tone='accent']:hover {
			background: color-mix(in oklab, var(--nv-accent) 18%, transparent);
			border-color: color-mix(in oklab, var(--nv-accent) 42%, transparent);
		}
	}

	@container (max-width: 268px) {
		.pj-top {
			flex-wrap: wrap;
		}

		.pj-id {
			flex: 1 1 150px;
		}

		.pj-top-end {
			max-width: 100%;
			margin-inline-start: auto;
		}

		.pj-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.pj-ghost,
		.pj-open {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}

	@media (max-width: 640px) {
		.pj-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.pj-ghost,
		.pj-open {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
