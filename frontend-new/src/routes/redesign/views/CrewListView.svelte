<script lang="ts">
	import { ArrowUpRight, HelpCircle, Plus, Search } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { ChatThread, NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let filter = $state<'all' | 'unread'>('all');
	let query = $state('');

	const filtered = $derived(
		store.chats.filter((chat) => {
			if (filter === 'unread' && chat.unread === 0 && !chat.needsYou) return false;
			if (query.trim()) {
				const q = query.toLowerCase();
				return (
					chat.title.toLowerCase().includes(q) ||
					chat.roleTag.toLowerCase().includes(q) ||
					chat.preview.toLowerCase().includes(q)
				);
			}
			return true;
		}),
	);

	const needsThreads = $derived(filtered.filter((c) => c.needsYou));
	const roomThreads = $derived(filtered.filter((c) => !c.needsYou && c.group === 'workspace'));
	const directThreads = $derived(filtered.filter((c) => !c.needsYou && c.group !== 'workspace'));
</script>

{#snippet row(chat: ChatThread)}
	<button
		type="button"
		class="m-crew-row"
		data-needs={chat.needsYou ? 'true' : undefined}
		onclick={() => store.openChat(chat.id)}
	>
		<span class="m-mascot-slot">
			{#if chat.members?.length}
				<span class="m-cluster" aria-hidden="true">
					{#each chat.members.slice(0, 4) as memberId (memberId)}
						<Mascot agent={memberId} size={16} live={false} />
					{/each}
				</span>
			{:else}
				<Mascot agent={chat.agent} size={32} live={false} />
			{/if}
			{#if chat.needsYou}
				<span class="m-needs-dot" aria-label="Needs decision">
					<Icon icon={HelpCircle} size={12} />
				</span>
			{:else if chat.unread > 0}
				<span class="m-unread-dot" aria-label="{chat.unread} unread">{chat.unread}</span>
			{/if}
		</span>

		<span class="m-row-body">
			<span class="m-row-top">
				<span class="m-row-name">{chat.title}</span>
				<span class="m-role-pill">{chat.roleTag}</span>
				<span class="m-row-time">{chat.updated}</span>
			</span>
			<span class="m-row-preview">{chat.preview}</span>
		</span>
	</button>
{/snippet}

<div class="crew-page" data-nv-scroll>
	<header class="crew-topbar">
		<div class="crew-head-row">
			<h1>Crew</h1>
			<button type="button" class="crew-plus" aria-label="New chat" onclick={() => store.openHome()}>
				<Icon icon={Plus} size={16} />
			</button>
		</div>

		<div class="crew-controls">
			<label class="crew-search">
				<Icon icon={Search} size={14} />
				<input bind:value={query} type="search" placeholder="Search crew or rooms…" aria-label="Search crew" />
			</label>

			<div class="crew-tabs" role="tablist" aria-label="Crew filter">
				<button
					type="button"
					role="tab"
					aria-selected={filter === 'all'}
					class="crew-tab"
					onclick={() => (filter = 'all')}
				>
					All
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={filter === 'unread'}
					class="crew-tab"
					onclick={() => (filter = 'unread')}
				>
					<span>Unread</span>
					{#if store.crewUnreadCount > 0}
						<span class="crew-tab-badge">{store.crewUnreadCount}</span>
					{/if}
				</button>
			</div>
		</div>
	</header>

	<div class="crew-body">
		{#if needsThreads.length > 0}
			<section class="crew-group">
				<div class="group-head">
					<span class="group-label">Needs you</span>
					<span class="needs-pill">{needsThreads.length}</span>
				</div>
				<div class="group-list">
					{#each needsThreads as chat (chat.id)}
						{@render row(chat)}
					{/each}
				</div>
			</section>
		{/if}

		{#if roomThreads.length > 0}
			<section class="crew-group">
				<span class="group-label">Project rooms</span>
				<div class="group-list">
					{#each roomThreads as chat (chat.id)}
						{@render row(chat)}
					{/each}
				</div>
			</section>
		{/if}

		<section class="crew-group">
			<span class="group-label">Direct crew</span>
			<div class="group-list">
				{#each directThreads as chat (chat.id)}
					{@render row(chat)}
				{/each}
			</div>
		</section>

		<button type="button" class="m-plan-card" onclick={() => store.openSettings()}>
			<div class="plan-top">
				<span class="plan-name">Starter plan</span>
				<span class="plan-manage">
					<span>Manage</span>
					<Icon icon={ArrowUpRight} size={12} />
				</span>
			</div>
			<div class="plan-track" aria-hidden="true">
				<span class="plan-fill"></span>
			</div>
			<div class="plan-meta">
				<span>62% credits used</span>
				<span class="plan-reset">Resets 1 Oct</span>
			</div>
		</button>
	</div>
</div>

<style>
	.crew-page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
	}

	.crew-topbar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 12px 16px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 90%, transparent);
		backdrop-filter: blur(12px);
	}

	.crew-head-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.crew-head-row h1 {
		margin: 0;
		font-size: 20px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.crew-plus {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.crew-controls {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.crew-search {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 42px;
		padding: 0 12px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
	}

	.crew-search input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 16px;
		outline: none;
	}

	.crew-tabs {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
		padding: 3px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.crew-tab {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 36px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.crew-tab[aria-selected='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
		box-shadow: var(--nv-specular);
	}

	.crew-tab-badge {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.crew-body {
		display: flex;
		flex-direction: column;
		gap: 18px;
		padding: 14px 14px 28px;
	}

	.crew-group {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.group-head {
		display: flex;
		align-items: center;
		gap: 6px;
		padding-inline: 6px;
	}

	.group-label {
		padding-inline: 6px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.group-head .group-label {
		padding-inline: 0;
	}

	.needs-pill {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		border-radius: 999px;
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
		font-size: 10.5px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.group-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.m-crew-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 58px;
		padding: 10px 10px;
		border-radius: 12px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background 120ms ease;
	}

	.m-crew-row:active {
		background: var(--nv-surface-hover);
	}

	.m-crew-row[data-needs='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
	}

	.m-mascot-slot {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
	}

	.m-cluster {
		display: grid;
		grid-template-columns: repeat(2, 16px);
		gap: 2px;
	}

	.m-needs-dot,
	.m-unread-dot {
		position: absolute;
		right: -2px;
		bottom: -2px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 17px;
		height: 17px;
		padding: 0 4px;
		border-radius: 999px;
		border: 2px solid var(--nv-bg);
		font-size: 10px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.m-needs-dot {
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
	}

	.m-unread-dot {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.m-row-body {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.m-row-top {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.m-row-name {
		font-size: 14px;
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.m-role-pill {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 10.5px;
		font-weight: 500;
		flex-shrink: 0;
	}

	.m-row-time {
		margin-inline-start: auto;
		font-size: 11px;
		color: var(--nv-text-3);
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
	}

	.m-row-preview {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.m-plan-card {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 100%;
		padding: 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.plan-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.plan-name {
		font-size: 13.5px;
		font-weight: 600;
	}

	.plan-manage {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.plan-track {
		height: 5px;
		width: 100%;
		border-radius: 999px;
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.plan-fill {
		display: block;
		height: 100%;
		width: 62%;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.plan-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 12px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	.plan-reset {
		color: var(--nv-text-3);
	}
</style>
