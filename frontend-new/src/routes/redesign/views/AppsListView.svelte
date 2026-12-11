<script lang="ts">
	import { ArrowUpRight, Download, Plus, Search } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let filter = $state<'all' | 'live' | 'building'>('all');
	let query = $state('');

	const shown = $derived(
		store.apps.filter((app) => {
			if (filter !== 'all' && app.status !== filter) return false;
			if (query.trim() && !app.name.toLowerCase().includes(query.toLowerCase())) return false;
			return true;
		}),
	);
</script>

<div class="apps-page" data-nv-scroll>
	<header class="apps-head">
		<div>
			<h1>Apps & Projects</h1>
			<p>Every web app, presentation, and backend running in your Personal workspace.</p>
		</div>
		<button type="button" class="new-btn" onclick={() => (store.newAppOpen = true)}>
			<Icon icon={Plus} size={14} />
			<span>Create new app</span>
		</button>
	</header>

	<div class="apps-toolbar">
		<div class="filter-pills">
			{#each [
				{ id: 'all', label: `All (${store.apps.length})` },
				{ id: 'live', label: `Live (${store.apps.filter((a) => a.status === 'live').length})` },
				{ id: 'building', label: `Building (${store.apps.filter((a) => a.status === 'building').length})` },
			] as tab (tab.id)}
				<button
					type="button"
					class="f-pill"
					data-active={filter === tab.id}
					onclick={() => (filter = tab.id as 'all' | 'live' | 'building')}
				>
					{tab.label}
				</button>
			{/each}
		</div>

		<label class="search-box">
			<Icon icon={Search} size={14} />
			<input bind:value={query} type="search" placeholder="Filter apps…" aria-label="Filter apps" />
		</label>
	</div>

	<div class="apps-grid">
		{#each shown as app (app.id)}
			<div class="card">
				<div class="card-top">
					<div class="card-id">
						<Mascot agent={app.agent} size={20} live={false} />
						<div>
							<h3>{app.name}</h3>
							<span class="card-url">{app.url}</span>
						</div>
					</div>
					<span class="st-pill" data-tone={app.status}>{app.status === 'live' ? `Live · ${app.version}` : app.status}</span>
				</div>
				<p class="card-desc">{app.summary}</p>
				<div class="card-meta">
					<span>{app.tables.length} DB tables</span>
					<span>{app.milestones.length} versions</span>
					<span>Updated {app.updated}</span>
				</div>
				<div class="card-actions">
					<button
						type="button"
						class="ghost-btn"
						onclick={() => {
							store.activeAppId = app.id;
							store.exportOpen = true;
						}}
					>
						<Icon icon={Download} size={13} />
						<span>Export</span>
					</button>
					<button type="button" class="open-btn" onclick={() => store.openApp(app.id)}>
						<span>Open workspace</span>
						<Icon icon={ArrowUpRight} size={13} />
					</button>
				</div>
			</div>
		{/each}
	</div>
</div>

<style>
	.apps-page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 20px;
		overflow-y: auto;
		padding: 0 32px 28px;
		scroll-padding-block-start: 84px;
	}

	.apps-head {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		margin: 0 -32px;
		padding: 20px 32px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.apps-head h1 {
		margin: 0;
		font-size: 22px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.apps-head p {
		margin: 4px 0 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.new-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 36px;
		padding: 0 14px;
		border-radius: 10px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
	}

	.apps-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.filter-pills {
		display: flex;
		gap: 6px;
	}

	.f-pill {
		height: 32px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	.f-pill[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	.search-box {
		display: flex;
		height: 34px;
		width: 240px;
		align-items: center;
		gap: 8px;
		padding: 0 11px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
	}

	.search-box input {
		flex: 1;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		outline: none;
	}

	.apps-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(310px, 1fr));
		gap: 14px;
	}

	.card {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.card-top {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 10px;
	}

	.card-id {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.card-id h3 {
		margin: 0;
		font-size: 14.5px;
		font-weight: 600;
	}

	.card-url {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.st-pill {
		padding: 2px 9px;
		border-radius: 999px;
		font-size: 11px;
		font-weight: 600;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.st-pill[data-tone='live'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.st-pill[data-tone='building'] {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.card-desc {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
		flex: 1;
	}

	.card-meta {
		display: flex;
		gap: 12px;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.card-actions {
		display: flex;
		justify-content: space-between;
		gap: 8px;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.ghost-btn,
	.open-btn {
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

	.ghost-btn {
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	.ghost-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.open-btn {
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.open-btn:hover {
		background: var(--nv-surface-hover);
	}

	@media (max-width: 768px) {
		.apps-page {
			padding: 0 16px 24px;
			gap: 14px;
		}

		.apps-head {
			margin: 0 -16px;
			padding: 14px 16px 12px;
		}

		.apps-head h1 {
			font-size: 20px;
		}

		.search-box {
			width: 100%;
		}

		.apps-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
