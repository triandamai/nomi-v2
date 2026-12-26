<script lang="ts">
	import { ArrowUpRight, Check, Eye, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Button from '../primitives/Button.svelte';
	import Dialog from '../primitives/Dialog.svelte';

	export type ApprovalField = {
		key: string;
		value: string;
	};

	type Props = {
		agent?: CrewId;
		title: string;
		subtitle?: string;
		tool?: string;
		fields?: ApprovalField[];
		status: 'pending' | 'approved' | 'rejected' | 'cancelled';
		decidedAt?: string;
		resultUrl?: string;
		remembered?: boolean;
		busy?: boolean;
		approveLabel?: string;
		denyLabel?: string;
		reviewLabel?: string;
		approveAriaLabel?: string;
		denyAriaLabel?: string;
		detailsLabel?: string;
		statusLabel?: string;
		resultLabel?: string;
		rememberedLabel?: string;
		onApprove?: () => void;
		onDeny?: () => void;
		onReview?: () => void;
		class?: string;
	};

	let {
		agent = 'nomi',
		title,
		subtitle,
		tool,
		fields = [],
		status = 'pending',
		decidedAt,
		resultUrl,
		remembered = false,
		busy = false,
		approveLabel = 'Approve',
		denyLabel = 'Decline',
		reviewLabel = 'Review in preview',
		approveAriaLabel,
		denyAriaLabel,
		detailsLabel = 'Review',
		statusLabel,
		resultLabel = 'Open result',
		rememberedLabel = 'Saved for next time',
		onApprove,
		onDeny,
		onReview,
		class: className = '',
	}: Props = $props();

	let detailOpen = $state(false);

	function humanizeService(raw?: string): string | undefined {
		if (!raw) return undefined;
		const head = raw.split(/[./:]/)[0]?.trim();
		if (!head) return undefined;
		const cleaned = head.replace(/[_-]+/g, ' ').trim();
		if (!cleaned) return undefined;
		return `Via ${cleaned.charAt(0).toUpperCase()}${cleaned.slice(1)}`;
	}

	const displaySubtitle = $derived(subtitle ?? humanizeService(tool));
	const previewFields = $derived(fields.slice(0, 4));
	const hasExtraFields = $derived(fields.length > 4);
	const resolvedStatus = $derived(
		statusLabel ??
			(status === 'approved'
				? 'Approved'
				: status === 'rejected'
					? 'Declined'
					: status === 'cancelled'
						? 'Cancelled'
						: 'Waiting for your OK'),
	);
</script>

<section class={`ap-card ${className}`.trim()} data-status={status} aria-label={title}>
	<header class="ap-head">
		<span class="ap-mascot" aria-hidden="true">
			<Mascot {agent} size={32} live mood={status === 'approved' ? 'happy' : 'idle'} />
		</span>
		<div class="ap-titles">
			<h3 class="ap-title">{title}</h3>
			<div class="ap-sub-row">
				{#if displaySubtitle}
					<span class="ap-subtitle">{displaySubtitle}</span>
					<span class="ap-sep" aria-hidden="true">·</span>
				{/if}
				<span class="ap-status" data-status={status}>
					<span class="ap-status-dot" aria-hidden="true"></span>
					<span>{resolvedStatus}</span>
				</span>
			</div>
		</div>
		{#if hasExtraFields}
			<div class="ap-head-action">
				<Button variant="ghost" size="sm" onclick={() => (detailOpen = true)}>
					<span>{detailsLabel}</span>
				</Button>
			</div>
		{/if}
	</header>

	{#if previewFields.length > 0}
		<dl class="ap-fields">
			{#each previewFields as field, idx (idx)}
				<div class="ap-field">
					<dt>{field.key}</dt>
					<dd>{field.value}</dd>
				</div>
			{/each}
		</dl>
	{/if}

	{#if status === 'pending' || decidedAt || remembered || resultUrl}
		<footer class="ap-foot">
			{#if status === 'pending'}
				<div class="ap-actions" data-has-review={onReview ? 'true' : undefined}>
					<Button variant="secondary" size="sm" disabled={busy} ariaLabel={denyAriaLabel} onclick={() => onDeny?.()}>
						<Icon icon={X} size={13} />
						<span>{denyLabel}</span>
					</Button>
					{#if onReview}
						<Button variant="secondary" size="sm" disabled={busy} onclick={() => onReview?.()}>
							<Icon icon={Eye} size={13} />
							<span>{reviewLabel}</span>
						</Button>
					{/if}
					<Button variant="primary" size="sm" loading={busy} ariaLabel={approveAriaLabel} class="ap-primary" onclick={() => onApprove?.()}>
						<Icon icon={Check} size={13} />
						<span>{approveLabel}</span>
					</Button>
				</div>
			{:else}
				<div class="ap-settled">
					{#if decidedAt}
						<span class="ap-meta">{decidedAt}</span>
					{/if}
					{#if remembered}
						<span class="ap-meta">{rememberedLabel}</span>
					{/if}
				</div>
				{#if resultUrl}
					<Button variant="ghost" size="sm" href={resultUrl} target="_blank">
						<span>{resultLabel}</span>
						<Icon icon={ArrowUpRight} size={13} />
					</Button>
				{/if}
			{/if}
		</footer>
	{/if}
</section>

<Dialog bind:open={detailOpen} {title} size="md">
	<dl class="ap-sheet-fields">
		{#each fields as field, idx (idx)}
			<div class="ap-field">
				<dt>{field.key}</dt>
				<dd>{field.value}</dd>
			</div>
		{/each}
	</dl>
	{#snippet footer()}
		{#if status === 'pending'}
			<Button variant="secondary" size="sm" disabled={busy} ariaLabel={denyAriaLabel} onclick={() => { detailOpen = false; onDeny?.(); }}>
				{denyLabel}
			</Button>
			{#if onReview}
				<Button variant="secondary" size="sm" disabled={busy} onclick={() => { detailOpen = false; onReview?.(); }}>
					{reviewLabel}
				</Button>
			{/if}
			<Button variant="primary" size="sm" loading={busy} ariaLabel={approveAriaLabel} onclick={() => { detailOpen = false; onApprove?.(); }}>
				{approveLabel}
			</Button>
		{/if}
	{/snippet}
</Dialog>

<style>
	.ap-card {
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

	.ap-card[data-status='pending'] {
		border-color: color-mix(in oklab, var(--nv-warn) 26%, var(--nv-border));
	}

	.ap-head {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 8px 12px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.ap-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.ap-head-action {
		display: inline-flex;
		flex-shrink: 0;
		justify-self: end;
	}

	.ap-titles {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.ap-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ap-sub-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-meta);
		line-height: 1.4;
	}

	.ap-subtitle {
		color: var(--nv-text-2);
	}

	.ap-sep {
		color: var(--nv-text-3);
	}

	.ap-status {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ap-status[data-status='pending'] {
		color: var(--nv-warn);
	}

	.ap-status[data-status='approved'] {
		color: var(--nv-accent-text);
	}

	.ap-status[data-status='rejected'] {
		color: var(--nv-danger);
	}

	.ap-status-dot {
		width: 6px;
		height: 6px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: currentColor;
	}

	.ap-fields,
	.ap-sheet-fields {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
		gap: 12px 16px;
		margin: 0;
		padding: 14px 16px;
	}

	.ap-sheet-fields {
		padding: 0;
	}

	.ap-field {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.ap-field dt {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		text-transform: capitalize;
	}

	.ap-field dd {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.ap-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ap-settled {
		display: flex;
		min-width: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.ap-actions {
		display: flex;
		flex-wrap: wrap;
		flex-shrink: 0;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		margin-inline-start: auto;
	}

	.ap-meta {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	@container (max-width: 440px) {
		.ap-head {
			grid-template-columns: auto minmax(0, 1fr);
			align-items: center;
			gap: 10px 12px;
			padding: 14px;
		}

		.ap-mascot {
			grid-column: 1;
			grid-row: 1;
		}

		.ap-head-action {
			grid-column: 2;
			grid-row: 1;
			justify-self: end;
		}

		.ap-titles {
			grid-column: 1 / -1;
			grid-row: 2;
		}

		.ap-fields {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			padding: 12px 14px;
		}

		.ap-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
			padding: 12px 14px;
		}

		.ap-actions {
			display: grid;
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
			width: 100%;
			margin-inline-start: 0;
		}

		.ap-actions[data-has-review='true'] :global(.ap-primary) {
			grid-column: 1 / -1;
		}

		.ap-actions :global(.nv-btn) {
			min-width: 0;
			min-height: 44px;
			padding-inline: 10px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
			white-space: normal;
			line-height: 1.25;
			text-align: center;
		}
	}
</style>
