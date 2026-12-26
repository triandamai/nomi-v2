<script lang="ts">
	import { AlertTriangle, Coins, RotateCcw, WifiOff } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '../primitives/Button.svelte';
	import Skeleton from '../primitives/Skeleton.svelte';

	type StateKind = 'empty' | 'loading' | 'offline' | 'error' | 'cost';

	type Props = {
		kind: StateKind;
		title?: string;
		detail?: string;
		actionLabel?: string;
		onAction?: () => void;
	};

	let { kind, title, detail, actionLabel, onAction }: Props = $props();
</script>

{#if kind === 'empty'}
	<div class="sb-empty">
		<Mascot agent="nomi" size={32} live={false} />
		<span class="sb-title">{title ?? 'Nothing here yet'}</span>
		<span class="sb-detail">{detail ?? 'Start a chat with your crew or create your first app.'}</span>
		{#if actionLabel}
			<Button variant="primary" size="sm" onclick={() => onAction?.()}>
				<span>{actionLabel}</span>
			</Button>
		{/if}
	</div>
{:else if kind === 'loading'}
	<div class="sb-load" role="status" aria-label="Loading">
		<Skeleton shape="line" width="38%" height="14px" />
		<Skeleton shape="line" width="92%" height="12px" />
		<Skeleton shape="line" width="76%" height="12px" />
	</div>
{:else}
	<div
		class="sb-banner"
		data-kind={kind}
		role={kind === 'error' ? 'alert' : 'status'}
	>
		<span class="sb-icon" aria-hidden="true">
			{#if kind === 'offline'}
				<Icon icon={WifiOff} size={15} />
			{:else if kind === 'cost'}
				<Icon icon={Coins} size={15} />
			{:else}
				<Icon icon={AlertTriangle} size={15} />
			{/if}
		</span>
		<div class="sb-copy">
			<span class="sb-b-title">
				{title ?? (kind === 'offline' ? 'Offline — changes queued' : kind === 'cost' ? 'Estimated run: Rp 1.400 (~12 credits)' : 'Upload failed for bca-sep-2026.pdf')}
			</span>
			{#if detail}
				<span class="sb-b-detail">{detail}</span>
			{/if}
		</div>
		{#if actionLabel}
			<Button variant={kind === 'cost' ? 'primary' : 'secondary'} size="sm" onclick={() => onAction?.()}>
				{#if kind === 'error'}<Icon icon={RotateCcw} size={12} />{/if}
				<span>{actionLabel}</span>
			</Button>
		{/if}
	</div>
{/if}

<style>
	.sb-empty {
		display: flex;
		width: 100%;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 28px 20px;
		border-radius: 14px;
		border: 1px dashed var(--nv-border-strong);
		background: var(--nv-surface);
		text-align: center;
	}

	.sb-title {
		font-size: 14px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.sb-detail {
		max-width: 40ch;
		font-size: 12.5px;
		color: var(--nv-text-2);
	}

	.sb-load {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 10px;
		padding: 16px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.sb-banner {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		padding: 11px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.sb-banner[data-kind='error'] {
		border-color: color-mix(in oklab, var(--nv-danger) 35%, transparent);
		background: var(--nv-danger-soft);
	}

	.sb-banner[data-kind='offline'] {
		border-color: color-mix(in oklab, var(--nv-warn) 35%, transparent);
		background: var(--nv-warn-soft);
	}

	.sb-banner[data-kind='cost'] {
		border-color: color-mix(in oklab, var(--nv-accent) 35%, transparent);
		background: var(--nv-accent-soft);
	}

	.sb-icon {
		display: inline-flex;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.sb-banner[data-kind='error'] .sb-icon {
		color: var(--nv-danger);
	}

	.sb-banner[data-kind='cost'] .sb-icon {
		color: var(--nv-accent-text);
	}

	.sb-copy {
		display: flex;
		min-width: 160px;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.sb-b-title {
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.sb-b-detail {
		font-size: 12px;
		color: var(--nv-text-2);
	}
</style>
