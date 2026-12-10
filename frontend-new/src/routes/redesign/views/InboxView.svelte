<script lang="ts">
	import { AlarmClock, ArrowRight, Check, CheckCheck, Plus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { NomiRedesignStore } from '../store.svelte';

	type Props = { store: NomiRedesignStore };
	let { store }: Props = $props();

	let filter = $state<'all' | 'needs' | 'reminder' | 'update'>('all');
	let quickLine = $state('');

	const visible = $derived(
		store.inbox.filter((item) => (filter === 'all' ? true : item.kind === filter)),
	);

	function submitReminder(event: SubmitEvent) {
		event.preventDefault();
		if (!quickLine.trim()) return;
		store.addQuickReminder(quickLine);
		quickLine = '';
	}
</script>

<div class="inbox-page" data-nv-scroll>
	<header class="inbox-head">
		<div>
			<h1>Inbox & Reminders</h1>
			<p>Everything your crew needs a decision on, plus scheduled reminders from Kala.</p>
		</div>
		<button type="button" class="mark-btn" onclick={() => store.markAllInboxRead()}>
			<Icon icon={CheckCheck} size={14} />
			<span>Mark all read</span>
		</button>
	</header>

	<form class="quick-rem" onsubmit={submitReminder}>
		<Icon icon={AlarmClock} size={15} />
		<input
			bind:value={quickLine}
			type="text"
			placeholder="Quick reminder… e.g. Cek stok susu oat besok jam 08:00"
			aria-label="Quick reminder"
		/>
		<button type="submit" class="add-btn" disabled={!quickLine.trim()}>
			<Icon icon={Plus} size={14} />
			<span>Add</span>
		</button>
	</form>

	<div class="filter-row">
		{#each [
			{ id: 'all', label: 'All' },
			{ id: 'needs', label: 'Needs you' },
			{ id: 'reminder', label: 'Reminders' },
			{ id: 'update', label: 'Updates' },
		] as item (item.id)}
			<button
				type="button"
				class="f-pill"
				data-active={filter === item.id}
				onclick={() => (filter = item.id as 'all' | 'needs' | 'reminder' | 'update')}
			>
				{item.label}
			</button>
		{/each}
	</div>

	<div class="inbox-list">
		{#each visible as entry (entry.id)}
			<div class="inbox-row" data-done={entry.done}>
				<button
					type="button"
					class="check-btn"
					data-done={entry.done}
					aria-label={entry.done ? 'Mark undone' : 'Mark done'}
					onclick={() => store.toggleInboxDone(entry.id)}
				>
					{#if entry.done}<Icon icon={Check} size={12} />{/if}
				</button>
				<Mascot agent={entry.agent} size={20} live={false} />
				<div class="inbox-copy">
					<span class="inbox-title">{entry.title}</span>
					<span class="inbox-detail">{entry.detail}</span>
				</div>
				<span class="inbox-time">{entry.time}</span>
				{#if entry.target}
					<button
						type="button"
						class="open-btn"
						onclick={() => {
							if (entry.target?.mode === 'app') store.openApp(entry.target.id, entry.target.tool ?? 'preview');
							else if (entry.target?.mode === 'agent') store.openChat(entry.target.id);
						}}
					>
						<span>Open</span>
						<Icon icon={ArrowRight} size={12} />
					</button>
				{/if}
			</div>
		{/each}
	</div>
</div>

<style>
	.inbox-page {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 18px;
		max-width: 820px;
		width: 100%;
		margin: 0 auto;
		overflow-y: auto;
		padding: 0 24px 28px;
		scroll-padding-block-start: 84px;
	}

	.inbox-head {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 22px 0 14px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.inbox-head h1 {
		margin: 0;
		font-size: 22px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.inbox-head p {
		margin: 4px 0 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.mark-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
	}

	.mark-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.quick-rem {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 10px 8px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text-3);
	}

	.quick-rem input {
		flex: 1;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		outline: none;
	}

	.add-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 12px;
		border-radius: 8px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
	}

	.add-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.filter-row {
		display: flex;
		gap: 6px;
	}

	.f-pill {
		height: 30px;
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

	.inbox-list {
		display: flex;
		flex-direction: column;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.inbox-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.inbox-row:last-child {
		border-bottom: 0;
	}

	.inbox-row[data-done='true'] {
		opacity: 0.55;
	}

	.check-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		flex-shrink: 0;
		border-radius: 6px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-accent-ink);
		cursor: pointer;
		flex-shrink: 0;
	}

	.check-btn[data-done='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.inbox-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.inbox-title {
		font-size: 13.5px;
		font-weight: 500;
	}

	.inbox-detail {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.inbox-time {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.open-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 28px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 12px;
		cursor: pointer;
	}

	@media (max-width: 768px) {
		.inbox-page {
			padding: 0 16px 24px;
			gap: 14px;
		}

		.inbox-head {
			padding: 14px 0 12px;
		}

		.inbox-head h1 {
			font-size: 20px;
		}

		.filter-row {
			overflow-x: auto;
			scrollbar-width: none;
		}

		.f-pill {
			flex-shrink: 0;
		}

		.inbox-row {
			flex-wrap: wrap;
			padding: 12px 14px;
		}

		.check-btn::after {
			content: '';
			position: absolute;
			inset: -11px;
		}

		.quick-rem input {
			font-size: 16px;
		}
	}
</style>
