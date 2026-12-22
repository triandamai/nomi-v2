<script lang="ts">
	import { Check, Circle, Play, Plus, Search, Square } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';
	import Dialog from '../primitives/Dialog.svelte';

	export type PlanStep = {
		label: string;
		state: 'done' | 'running' | 'waiting';
		owner?: { agent: CrewId; name: string };
		added?: boolean;
	};

	type Props = {
		title: string;
		version?: number;
		state: 'proposed' | 'active' | 'done' | 'stopped';
		steps: PlanStep[];
		presentation?: 'inline' | 'sheet';
		sheetOpen?: boolean;
		busy?: boolean;
		runLabel?: string;
		researchLabel?: string;
		keepPlanningLabel?: string;
		stopLabel?: string;
		reviewRunLabel?: string;
		onRun?: (mode: 'run' | 'research') => void;
		onKeepPlanning?: () => void;
		onStop?: () => void;
		class?: string;
	};

	let {
		title,
		version = 1,
		state: planState = 'proposed',
		steps = [],
		presentation = 'inline',
		sheetOpen = $bindable(false),
		busy = false,
		runLabel = 'Start plan',
		researchLabel = 'Check first',
		keepPlanningLabel = 'Change plan',
		stopLabel = 'Stop',
		reviewRunLabel = 'Review plan',
		onRun,
		onKeepPlanning,
		onStop,
		class: className = '',
	}: Props = $props();

	const doneCount = $derived(steps.filter((s) => s.state === 'done').length);
	const badgeTone = $derived<'neutral' | 'accent' | 'warn'>(
		planState === 'done' ? 'accent' : planState === 'active' ? 'warn' : 'neutral',
	);
	const stateText = $derived(
		planState === 'proposed'
			? version > 1
				? 'Updated plan'
				: 'Ready to review'
			: planState === 'active'
				? 'In progress'
				: planState === 'done'
					? 'Done'
					: 'Paused',
	);
	const stepSummary = $derived(
		planState === 'proposed'
			? `${steps.length} ${steps.length === 1 ? 'step' : 'steps'}`
			: `${doneCount} of ${steps.length} done`,
	);
</script>

<section class={`pl-card ${className}`.trim()} data-state={planState} aria-label={title}>
	<header class="pl-head">
		<div class="pl-head-copy">
			<h3 class="pl-title">{title}</h3>
			<span class="pl-meta">{stepSummary}</span>
		</div>
		<div class="pl-head-end">
			<Badge tone={badgeTone} dot={planState === 'active'}>{stateText}</Badge>
			{#if planState === 'active' && onStop}
				<Button variant="danger" size="sm" onclick={() => onStop?.()}>
					<Icon icon={Square} size={13} />
					<span>{stopLabel}</span>
				</Button>
			{/if}
		</div>
	</header>

	<ol class="pl-steps">
		{#each steps as step, idx (idx)}
			<li class="pl-step" data-state={step.state} data-added={step.added ? 'true' : undefined}>
				<span class="pl-icon" aria-hidden="true">
					{#if step.state === 'done'}
						<Icon icon={Check} size={12} />
					{:else if step.added}
						<Icon icon={Plus} size={12} />
					{:else}
						<Icon icon={Circle} size={12} />
					{/if}
				</span>
				<span class="pl-label">{step.label}</span>
				{#if step.owner}
					<span class="pl-owner">
						<Mascot agent={step.owner.agent} size={20} live mood={step.state === 'running' ? 'thinking' : step.state === 'done' ? 'happy' : 'idle'} />
						<span>{step.owner.name}</span>
					</span>
				{/if}
			</li>
		{/each}
	</ol>

	{#if planState === 'proposed'}
		{#if presentation === 'sheet'}
			<footer class="pl-foot" data-mode="sheet">
				<span class="pl-note">Runs only after you approve</span>
				<div class="pl-actions">
					<Button variant="primary" size="sm" onclick={() => (sheetOpen = true)}>
						{reviewRunLabel}
					</Button>
				</div>
			</footer>
		{:else}
			<footer class="pl-foot" data-mode="inline" data-has-keep={onKeepPlanning ? 'true' : undefined}>
				{#if onKeepPlanning}
					<div class="pl-foot-leading">
						<Button variant="ghost" size="sm" disabled={busy} onclick={() => onKeepPlanning?.()}>
							{keepPlanningLabel}
						</Button>
					</div>
				{/if}
				<div class="pl-actions">
					<Button variant="secondary" size="sm" disabled={busy} onclick={() => onRun?.('research')}>
						<Icon icon={Search} size={14} />
						<span>{researchLabel}</span>
					</Button>
					<Button variant="primary" size="sm" loading={busy} onclick={() => onRun?.('run')}>
						<Icon icon={Play} size={14} />
						<span>{runLabel}</span>
					</Button>
				</div>
			</footer>
		{/if}
	{/if}
</section>

<Dialog bind:open={sheetOpen} title="Start this plan?" size="sm">
	<div class="pl-sheet-body">
		<p class="pl-sheet-sub">{title} · {steps.length} steps</p>
		<div class="pl-sheet-actions">
			<Button
				variant="primary"
				size="lg"
				width="full"
				loading={busy}
				onclick={() => {
					sheetOpen = false;
					onRun?.('run');
				}}
			>
				<Icon icon={Play} size={14} />
				<span>{runLabel}</span>
			</Button>
			<Button
				variant="secondary"
				size="lg"
				width="full"
				disabled={busy}
				onclick={() => {
					sheetOpen = false;
					onRun?.('research');
				}}
			>
				<Icon icon={Search} size={14} />
				<span>{researchLabel}</span>
			</Button>
			{#if onKeepPlanning}
				<Button
					variant="ghost"
					size="lg"
					width="full"
					onclick={() => {
						sheetOpen = false;
						onKeepPlanning?.();
					}}
				>
					{keepPlanningLabel}
				</Button>
			{/if}
		</div>
	</div>
</Dialog>

<style>
	.pl-card {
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

	.pl-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pl-head-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.pl-head-end {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.pl-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.pl-meta {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pl-steps {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.pl-step {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 11px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pl-step:last-child {
		border-bottom: 0;
	}

	.pl-step[data-added='true'] {
		background: color-mix(in oklab, var(--nv-accent-soft) 45%, transparent);
	}

	.pl-icon {
		display: inline-flex;
		width: 18px;
		height: 18px;
		margin-top: 3px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
	}

	.pl-step[data-state='done'] .pl-icon,
	.pl-step[data-added='true'] .pl-icon {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.pl-label {
		min-width: 0;
		flex: 1;
		padding-top: 1px;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text);
	}

	.pl-step[data-state='done'] .pl-label {
		color: var(--nv-text-3);
		text-decoration: line-through;
	}

	.pl-owner {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 5px;
		padding: 2px 8px 2px 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.pl-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pl-foot[data-mode='sheet'] {
		justify-content: space-between;
		gap: 12px;
	}

	.pl-foot-leading {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.pl-actions {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.pl-note {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.pl-sheet-body {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.pl-sheet-sub {
		margin: 0;
		font-size: var(--nv-text-body);
		color: var(--nv-text-2);
	}

	.pl-sheet-actions {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	@container (max-width: 440px) {
		.pl-head {
			padding: 14px;
		}

		.pl-step {
			padding: 10px 14px;
		}

		.pl-foot {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			gap: 8px;
			padding: 12px 14px;
		}

		.pl-foot[data-mode='inline'][data-has-keep='true'] {
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		}

		.pl-foot[data-mode='inline'][data-has-keep='true'] .pl-foot-leading,
		.pl-foot[data-mode='inline'][data-has-keep='true'] .pl-actions {
			display: contents;
			margin-inline-start: 0;
		}

		.pl-foot[data-mode='inline'][data-has-keep='true'] .pl-foot-leading :global(.nv-btn) {
			border: 1px solid var(--nv-border-strong);
			background: var(--nv-surface);
			color: var(--nv-text);
			font-weight: var(--nv-weight-medium, 500);
		}

		.pl-foot[data-mode='inline'][data-has-keep='true'] .pl-actions > :global(:last-child) {
			grid-column: 1 / -1;
		}

		.pl-foot[data-mode='inline']:not([data-has-keep='true']) .pl-actions {
			display: grid;
			grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
			width: 100%;
			margin-inline-start: 0;
		}

		.pl-foot[data-mode='sheet'] .pl-actions {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
			width: 100%;
			margin-inline-start: 0;
		}

		.pl-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
