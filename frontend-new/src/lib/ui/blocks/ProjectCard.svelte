<script lang="ts">
	import { ArrowUpRight, Download } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';

	type Props = {
		name: string;
		url: string;
		summary: string;
		agent?: CrewId;
		status?: 'live' | 'building' | 'draft';
		version?: string;
		tablesCount?: number;
		versionsCount?: number;
		updated?: string;
		onExport?: () => void;
		onOpen?: () => void;
	};

	let {
		name,
		url,
		summary,
		agent = 'koda',
		status = 'live',
		version = 'v3',
		tablesCount = 3,
		versionsCount = 4,
		updated = '2m ago',
		onExport,
		onOpen,
	}: Props = $props();
</script>

<div class="pj-card">
	<div class="pj-top">
		<div class="pj-id">
			<Mascot {agent} size={20} live={false} />
			<div class="pj-copy">
				<h3 class="pj-name">{name}</h3>
				<span class="pj-url">{url}</span>
			</div>
		</div>
		<Badge tone={status === 'live' ? 'accent' : status === 'building' ? 'warn' : 'neutral'} dot>
			{status === 'live' ? `Live · ${version}` : status}
		</Badge>
	</div>

	<p class="pj-desc">{summary}</p>

	<div class="pj-meta">
		<span>{tablesCount} DB tables</span>
		<span>{versionsCount} versions</span>
		<span>Updated {updated}</span>
	</div>

	<div class="pj-actions">
		<button type="button" class="pj-ghost" onclick={() => onExport?.()}>
			<Icon icon={Download} size={13} />
			<span>Export</span>
		</button>
		<button type="button" class="pj-open" onclick={() => onOpen?.()}>
			<span>Open workspace</span>
			<Icon icon={ArrowUpRight} size={13} />
		</button>
	</div>
</div>

<style>
	.pj-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.pj-top {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 10px;
	}

	.pj-id {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.pj-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.pj-name {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14.5px;
		font-weight: 600;
	}

	.pj-url {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.pj-desc {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.pj-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pj-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	.pj-ghost,
	.pj-open {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 11px;
		border-radius: 8px;
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.pj-ghost {
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	.pj-open {
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}
</style>
