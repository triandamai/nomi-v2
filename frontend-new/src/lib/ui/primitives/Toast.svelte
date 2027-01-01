<script lang="ts">
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type ToastEntry = {
		id: number | string;
		title: string;
		detail?: string;
		tone?: 'ok' | 'info' | 'warn' | 'danger';
		action?: { label: string; onclick: () => void };
	};

	type Props = {
		items: ToastEntry[];
		inline?: boolean;
		dismissLabel?: string;
		onDismiss?: (id: ToastEntry['id']) => void;
	};

	let { items, inline = false, dismissLabel = 'Dismiss', onDismiss }: Props = $props();
</script>

<div class="nv-toast-stack" data-inline={inline} role="status" aria-live="polite" aria-atomic="true">
	{#each items as item (item.id)}
		<div class="nv-toast-card" data-tone={item.tone ?? 'ok'} data-stacked={item.detail && item.action ? 'true' : undefined}>
			<span class="nv-toast-dot" aria-hidden="true"></span>
			<div class="nv-toast-copy">
				<span class="nv-toast-title">{item.title}</span>
				{#if item.detail}
					<span class="nv-toast-detail">{item.detail}</span>
				{/if}
			</div>
			{#if item.action}
				{@const action = item.action}
				<button
					type="button"
					class="nv-toast-act"
					onclick={() => {
						action.onclick();
						onDismiss?.(item.id);
					}}
				>
					{action.label}
				</button>
			{/if}
			{#if onDismiss}
				<button type="button" class="nv-toast-x" aria-label={dismissLabel} onclick={() => onDismiss(item.id)}>
					<Icon icon={X} size={16} />
				</button>
			{/if}
		</div>
	{/each}
</div>

<style>
	.nv-toast-stack {
		position: fixed;
		right: 18px;
		bottom: var(--nv-toast-bottom, 18px);
		z-index: 90;
		display: flex;
		flex-direction: column;
		gap: 8px;
		pointer-events: none;
	}

	.nv-toast-stack[data-inline='true'] {
		position: static;
		pointer-events: auto;
	}

	.nv-toast-card {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.nv-toast-dot {
		width: 8px;
		height: 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.nv-toast-card[data-tone='info'] .nv-toast-dot {
		background: var(--nv-info);
	}

	.nv-toast-card[data-tone='warn'] .nv-toast-dot {
		background: var(--nv-warn-badge-bg);
	}

	.nv-toast-card[data-tone='danger'] .nv-toast-dot {
		background: var(--nv-danger);
	}

	.nv-toast-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.nv-toast-title {
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.nv-toast-detail {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.nv-toast-act,
	.nv-toast-x {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		min-height: 32px;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		cursor: pointer;
		touch-action: manipulation;
	}

	.nv-toast-act {
		padding-inline: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
	}

	.nv-toast-x {
		width: 32px;
	}

	@media (max-width: 768px) {
		.nv-toast-card:has(button) {
			gap: 8px;
			padding: 4px 4px 4px 16px;
		}

		.nv-toast-act,
		.nv-toast-x {
			min-height: 44px;
		}

		.nv-toast-copy {
			min-width: 72px;
		}

		.nv-toast-act {
			flex-shrink: 1;
			line-height: 1.25;
		}

		.nv-toast-card[data-stacked='true'] {
			display: grid;
			grid-template-columns: auto minmax(0, 1fr) auto;
			padding: 4px 4px 12px 16px;
		}

		.nv-toast-card[data-stacked='true'] .nv-toast-copy {
			padding-top: 12px;
		}

		.nv-toast-card[data-stacked='true'] .nv-toast-dot,
		.nv-toast-card[data-stacked='true'] .nv-toast-x {
			align-self: start;
		}

		.nv-toast-card[data-stacked='true'] .nv-toast-dot {
			margin-top: 18px;
		}

		.nv-toast-card[data-stacked='true'] .nv-toast-act {
			grid-column: 1 / -1;
			grid-row: 2;
			margin-inline-end: 12px;
		}

		.nv-toast-x {
			width: 44px;
		}

		.nv-toast-stack:not([data-inline='true']) {
			left: 12px;
			right: 12px;
			bottom: var(--nv-toast-bottom, 72px);
		}
	}
</style>
