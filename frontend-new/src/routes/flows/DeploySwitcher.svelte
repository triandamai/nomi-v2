<script lang="ts">
	import { ArrowUpRight, ChevronDown, GitBranch } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import type { FlowDeployEntry } from '$lib/flows/types';

	type Props = {
		deploys: FlowDeployEntry[];
		currentEnv: 'local' | 'staging' | 'production';
		currentBranch: string;
		selectedDeployId: string;
		onselect?: (entry: FlowDeployEntry) => void;
	};

	let {
		deploys,
		currentEnv,
		currentBranch,
		selectedDeployId,
		onselect,
	}: Props = $props();

	let open = $state(false);
	let envFilter = $state<'all' | 'production' | 'staging'>('all');
	let branchFilter = $state('all');

	const branches = $derived.by(() => {
		const uniq = [...new Set(deploys.map((d) => d.branch).filter(Boolean))];
		return [
			{ value: 'all', label: 'All branches' },
			...uniq.map((b) => ({ value: b, label: b })),
		];
	});

	const filtered = $derived(
		deploys.filter((entry) => {
			if (envFilter !== 'all' && entry.env !== envFilter) return false;
			if (branchFilter !== 'all' && entry.branch !== branchFilter) return false;
			return true;
		}),
	);

	const activeDeploy = $derived(deploys.find((d) => d.id === selectedDeployId) ?? deploys[0] ?? null);

	const pillLabel = $derived(
		currentEnv === 'production'
			? 'production'
			: currentEnv === 'staging'
				? 'staging'
				: activeDeploy?.branch || currentBranch || 'local',
	);

	function relativeTime(iso: string): string {
		const diffMs = Date.now() - Date.parse(iso);
		if (!Number.isFinite(diffMs) || diffMs < 60_000) return 'now';
		const mins = Math.floor(diffMs / 60_000);
		if (mins < 60) return `${mins}m`;
		const hrs = Math.floor(mins / 60);
		if (hrs < 24) return `${hrs}h`;
		const days = Math.floor(hrs / 24);
		return `${days}d`;
	}

	function pick(entry: FlowDeployEntry) {
		open = false;
		onselect?.(entry);
	}
</script>

<Popover bind:open align="start" ariaLabel="Deploy and branch history">
	{#snippet trigger()}
		<button
			type="button"
			class="ds-pill"
			aria-expanded={open}
			aria-haspopup="dialog"
			onclick={() => (open = !open)}
		>
			<span class="ds-pill-label">{pillLabel}</span>
			<span class="ds-pill-dot" data-env={currentEnv} aria-hidden="true"></span>
			<Icon icon={ChevronDown} size={13} />
		</button>
	{/snippet}

	{#snippet content()}
		<div class="ds-panel">
			<div class="ds-controls">
				<Segmented
					size="sm"
					ariaLabel="Environment filter"
					bind:value={envFilter}
					options={[
						{ value: 'all', label: 'Latest' },
						{ value: 'staging', label: 'Staging' },
						{ value: 'production', label: 'Prod' },
					]}
				/>
				<div class="ds-branch-select">
					<Select bind:value={branchFilter} options={branches} />
				</div>
			</div>

			<div class="ds-list" data-nv-scroll>
				{#each filtered as entry (entry.id)}
					<div class="ds-row" data-active={entry.id === activeDeploy?.id}>
						<button type="button" class="ds-row-main" onclick={() => pick(entry)}>
							<div class="ds-row-top">
								<span class="ds-row-title">{entry.title}</span>
								<span class="ds-row-time">{relativeTime(entry.deployedAt)}</span>
							</div>
							<div class="ds-row-meta">
								<span class="ds-branch" data-env={entry.env}>
									<Icon icon={GitBranch} size={12} />
									<span>{entry.branch}</span>
								</span>
								<span class="ds-sha">{entry.sha}</span>
								<span class="ds-author">{entry.author}</span>
								{#if entry.current}
									<Badge tone="accent" dot>Live</Badge>
								{/if}
							</div>
						</button>
						<div class="ds-row-links">
							{#if entry.prNumber}
								<a
									class="ds-ext"
									href={`https://github.com/triandamai/nomi-v2/pull/${entry.prNumber}`}
									target="_blank"
									rel="noopener noreferrer"
								>
									#{entry.prNumber}
								</a>
							{/if}
							{#if entry.commitUrl}
								<a class="ds-ext" href={entry.commitUrl} target="_blank" rel="noopener noreferrer">
									<span>commit</span>
									<Icon icon={ArrowUpRight} size={12} />
								</a>
							{/if}
							{#if entry.runUrl}
								<a class="ds-ext" href={entry.runUrl} target="_blank" rel="noopener noreferrer">
									<span>run</span>
									<Icon icon={ArrowUpRight} size={12} />
								</a>
							{/if}
							{#if entry.deployedBy}
								<span class="ds-by">deployed by {entry.deployedBy}</span>
							{/if}
						</div>
					</div>
				{:else}
					<p class="ds-empty">No matching deploys for this filter.</p>
				{/each}
			</div>

			<div class="ds-foot">
				Every deploy of Nomi Flows, opened on this story. Kept 30 days.
			</div>
		</div>
	{/snippet}
</Popover>

<style>
	.ds-pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 30px;
		padding: 0 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-family: var(--font-mono, monospace);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.ds-pill:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ds-pill-label {
		max-width: 140px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@media (max-width: 480px) {
		.ds-pill-label {
			max-width: 92px;
		}
	}

	.ds-pill-dot {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.ds-pill-dot[data-env='staging'] {
		background: var(--nv-warn);
	}

	.ds-panel {
		display: flex;
		flex-direction: column;
		gap: 8px;
		width: min(420px, calc(100vw - 32px));
		padding: 6px;
	}

	.ds-controls {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: 8px;
	}

	.ds-branch-select {
		min-width: 0;
	}

	.ds-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		max-height: 360px;
		overflow-y: auto;
	}

	.ds-row {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 10px 8px;
		border-radius: var(--nv-r-md);
		border: 1px solid transparent;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ds-row[data-active='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
	}

	@media (hover: hover) {
		.ds-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ds-row-main {
		display: flex;
		flex-direction: column;
		gap: 4px;
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}

	.ds-row-top {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 10px;
	}

	.ds-row-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ds-row-time {
		flex-shrink: 0;
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-row-meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.ds-branch {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		color: var(--nv-text-2);
	}

	.ds-branch[data-env='production'] {
		color: var(--nv-accent-text);
	}

	.ds-branch[data-env='staging'] {
		color: var(--nv-warn);
	}

	.ds-sha {
		font-family: var(--font-mono, monospace);
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-author {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.ds-row-links {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		font-family: var(--font-mono, monospace);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.ds-ext {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	@media (hover: hover) {
		.ds-ext:hover {
			color: var(--nv-accent-text);
		}
	}

	.ds-by {
		margin-inline-start: auto;
	}

	.ds-empty {
		margin: 0;
		padding: 18px 10px;
		text-align: center;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.ds-foot {
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}
</style>
