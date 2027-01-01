<script lang="ts">
	import { AlertTriangle, Check, Circle, Clock, CreditCard, Play, RotateCw, Scissors, Square, WifiOff } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';

	export type StoppedTaskItem = {
		agent: CrewId;
		title: string;
		detail?: string;
		state: 'done' | 'stopped' | 'waiting';
	};

	type Props = {
		kind: 'failed' | 'quota' | 'stopped' | 'summary' | 'pending';
		title?: string;
		body?: string;
		primaryLabel?: string;
		primaryHref?: string;
		secondaryLabel?: string;
		secondaryHref?: string;
		tasks?: StoppedTaskItem[];
		replacedCount?: number;
		busy?: boolean;
		onPrimary?: () => void;
		onSecondary?: () => void;
		class?: string;
	};

	let {
		kind,
		title = '',
		body = '',
		primaryLabel,
		primaryHref,
		secondaryLabel,
		secondaryHref,
		tasks = [],
		replacedCount = 0,
		busy = false,
		onPrimary,
		onSecondary,
		class: className = '',
	}: Props = $props();
</script>

{#if kind === 'summary'}
	<div class={`rs-summary ${className}`.trim()} role="separator" aria-label={title || 'Conversation summary'}>
		<span class="rs-rule" aria-hidden="true"></span>
		<span class="rs-sum-pill">
			<Icon icon={Scissors} size={12} />
			<span>{title || `${replacedCount} earlier messages summarized`}</span>
		</span>
		<span class="rs-rule" aria-hidden="true"></span>
	</div>
{:else if kind === 'stopped'}
	<section class={`rs-card ${className}`.trim()} data-kind="stopped" aria-label={title || 'Paused'}>
		<header class="rs-head">
			<div class="rs-head-left">
				<span class="rs-icon" aria-hidden="true"><Icon icon={Square} size={13} /></span>
				<h3 class="rs-title">{title || 'Paused'}</h3>
			</div>
			{#if primaryLabel && onPrimary}
				<Button variant="primary" size="sm" loading={busy} onclick={() => onPrimary?.()}>
					<Icon icon={Play} size={12} />
					<span>{primaryLabel}</span>
				</Button>
			{/if}
		</header>
		{#if tasks.length > 0}
			<ul class="rs-tasks">
				{#each tasks as task, idx (idx)}
					<li class="rs-task" data-state={task.state}>
						<span class="rs-mascot" aria-hidden="true">
							<Mascot agent={task.agent} size={20} live mood={task.state === 'done' ? 'happy' : 'idle'} />
						</span>
						<div class="rs-task-copy">
							<span class="rs-task-title">{task.title}</span>
							{#if task.detail}<span class="rs-task-detail">{task.detail}</span>{/if}
						</div>
						<Badge tone={task.state === 'done' ? 'accent' : task.state === 'stopped' ? 'warn' : 'neutral'}>
							{#if task.state === 'done'}
								<Icon icon={Check} size={12} />
								<span>Done</span>
							{:else if task.state === 'stopped'}
								<span>Paused</span>
							{:else}
								<Icon icon={Circle} size={12} />
								<span>Waiting</span>
							{/if}
						</Badge>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{:else}
	<section
		class={`rs-card ${className}`.trim()}
		data-kind={kind}
		role={kind === 'failed' ? 'alert' : 'status'}
		aria-label={title}
	>
		<div class="rs-notice">
			<span class="rs-icon" data-kind={kind} aria-hidden="true">
				{#if kind === 'quota'}
					<Icon icon={CreditCard} size={16} />
				{:else if kind === 'pending'}
					<Icon icon={WifiOff} size={16} />
				{:else}
					<Icon icon={AlertTriangle} size={16} />
				{/if}
			</span>
			<div class="rs-copy">
				{#if title}
					<h3 class="rs-title">{title}</h3>
				{/if}
				{#if body}
					<p class="rs-body">{body}</p>
				{/if}
			</div>
		</div>
		{#if primaryLabel || secondaryLabel}
			<footer class="rs-foot">
				<div class="rs-actions">
					{#if secondaryLabel}
						<Button
							variant="secondary"
							size="sm"
							href={secondaryHref}
							onclick={() => onSecondary?.()}
						>
							{secondaryLabel}
						</Button>
					{/if}
					{#if primaryLabel}
						<Button
							variant="primary"
							size="sm"
							href={primaryHref}
							loading={busy}
							onclick={primaryHref ? undefined : () => onPrimary?.()}
						>
							{#if kind === 'failed'}
								<Icon icon={RotateCw} size={12} />
							{:else if kind === 'pending'}
								<Icon icon={Clock} size={12} />
							{/if}
							<span>{primaryLabel}</span>
						</Button>
					{/if}
				</div>
			</footer>
		{/if}
	</section>
{/if}

<style>
	.rs-summary {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 10px;
		padding-block: 6px;
	}

	.rs-rule {
		height: 1px;
		flex: 1;
		background: var(--nv-border);
	}

	.rs-sum-pill {
		display: inline-flex;
		max-width: 100%;
		align-items: center;
		gap: 6px;
		padding: 5px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
		white-space: nowrap;
	}

	.rs-card {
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

	.rs-card[data-kind='failed'] {
		border-color: color-mix(in oklab, var(--nv-danger) 36%, var(--nv-border));
	}

	.rs-card[data-kind='quota'],
	.rs-card[data-kind='pending'] {
		border-color: color-mix(in oklab, var(--nv-warn) 38%, var(--nv-border));
	}

	.rs-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.rs-head-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.rs-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.rs-notice {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 14px 16px;
	}

	.rs-icon {
		display: inline-flex;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
	}

	.rs-icon[data-kind='failed'] {
		border-color: color-mix(in oklab, var(--nv-danger) 30%, transparent);
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	.rs-icon[data-kind='quota'],
	.rs-icon[data-kind='pending'] {
		border-color: color-mix(in oklab, var(--nv-warn) 30%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.rs-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 4px;
	}

	.rs-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.rs-body {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.rs-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.rs-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.rs-tasks {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 4px 0;
		list-style: none;
	}

	.rs-task {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.rs-task:last-child {
		border-bottom: 0;
	}

	.rs-task-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.rs-task-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	.rs-task-detail {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	@container (max-width: 440px) {
		.rs-head,
		.rs-notice {
			padding: 14px;
		}

		.rs-foot {
			padding: 12px 14px;
		}

		.rs-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			width: 100%;
		}

		.rs-actions :global(.nv-btn:not(:only-child) svg) {
			display: none;
		}

		.rs-actions :global(.nv-btn) {
			height: auto;
			min-height: 44px;
			white-space: normal;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.rs-task {
			padding: 10px 14px;
		}
	}
</style>
