<script lang="ts">
	import { History, RotateCcw } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';

	export type MilestoneStatus = 'live' | 'previous' | 'failed';

	type Props = {
		version?: string;
		title?: string;
		time?: string;
		duration?: string;
		current?: boolean;
		status?: MilestoneStatus;
		historyLabel?: string;
		restoreLabel?: string;
		onHistory?: () => void;
		onRestore?: () => void;
		class?: string;
	};

	let {
		version = 'v3',
		title = 'QRIS dynamic receipt & void order action',
		time = '14:04',
		duration = '2.4s',
		current = true,
		status,
		historyLabel = 'History',
		restoreLabel = 'Restore',
		onHistory,
		onRestore,
		class: className = '',
	}: Props = $props();

	const resolvedStatus = $derived<MilestoneStatus>(status ?? (current ? 'live' : 'previous'));
	const showRestore = $derived(Boolean(onRestore) && resolvedStatus !== 'live');
</script>

<section class={`mc-card ${className}`.trim()} aria-label={`${version} ${title}`}>
	<div class="mc-body">
		<div class="mc-head">
			<span class="mc-ver">{version}</span>
			<span class="mc-title">{title}</span>
			<span class="mc-badge-slot">
				{#if resolvedStatus === 'live'}
					<Badge tone="accent" dot>Current</Badge>
				{:else if resolvedStatus === 'failed'}
					<Badge tone="danger">Needs attention</Badge>
				{:else if status === 'previous'}
					<Badge tone="neutral">Previous</Badge>
				{/if}
			</span>
		</div>
		<span class="mc-meta">{time} · {duration}</span>
	</div>

	<div class="mc-foot">
		<div class="mc-actions">
			<button type="button" class="mc-btn" onclick={() => onHistory?.()}>
				<Icon icon={History} size={13} />
				<span>{historyLabel}</span>
			</button>
			{#if showRestore}
				<button type="button" class="mc-btn mc-btn-restore" onclick={() => onRestore?.()}>
					<Icon icon={RotateCcw} size={13} />
					<span>{restoreLabel}</span>
				</button>
			{/if}
		</div>
	</div>
</section>

<style>
	.mc-card {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.mc-body {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
	}

	.mc-head {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 8px;
	}

	.mc-ver {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 2px 7px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.mc-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.mc-badge-slot {
		display: inline-flex;
		justify-content: flex-end;
		flex-shrink: 0;
	}

	.mc-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mc-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		padding: 8px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.mc-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mc-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		box-shadow: var(--nv-specular);
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.mc-btn-restore {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.mc-btn:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.mc-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	@container (max-width: 440px) {
		.mc-body {
			padding: 12px;
		}

		.mc-head {
			grid-template-columns: auto minmax(0, 1fr);
			gap: 8px;
		}

		.mc-badge-slot {
			grid-column: 2;
			grid-row: 1;
		}

		.mc-title {
			grid-column: 1 / -1;
			grid-row: 2;
			white-space: normal;
			overflow-wrap: anywhere;
			text-wrap: balance;
		}

		.mc-foot {
			padding: 10px 12px;
			justify-content: stretch;
		}

		.mc-actions {
			display: grid;
			width: 100%;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.mc-btn {
			width: 100%;
			height: auto;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
