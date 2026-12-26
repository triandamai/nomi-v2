<script lang="ts">
	import { AlertCircle, Check, Circle, Clock, LoaderCircle, Minus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';

	export type TodoItem = {
		text: string;
		state: 'done' | 'running' | 'waiting';
		openLabel?: string;
		onopen?: () => void;
	};

	export type StepperItem = {
		title: string;
		detail?: string;
		status: 'done' | 'current' | 'upcoming' | 'failed' | 'skipped';
	};

	export type TimelineItem = {
		at: string;
		title: string;
		detail?: string;
	};

	type Props = {
		kind: 'todo' | 'stepper' | 'timeline' | 'task';
		title?: string;
		agent?: CrewId;
		todoItems?: TodoItem[];
		steps?: StepperItem[];
		events?: TimelineItem[];
		status?: 'queued' | 'running' | 'done' | 'failed' | 'cancelled';
		detail?: string;
		progress?: number;
		eta?: string;
		statusLabel?: string;
		class?: string;
	};

	let {
		kind,
		title = '',
		agent = 'nomi',
		todoItems = [],
		steps = [],
		events = [],
		status = 'queued',
		detail,
		progress,
		eta,
		statusLabel,
		class: className = '',
	}: Props = $props();

	const doneTodoCount = $derived(todoItems.filter((item) => item.state === 'done').length);
	const taskPct = $derived(progress !== undefined ? Math.round(Math.max(0, Math.min(1, progress)) * 100) : null);
	const taskBadgeTone = $derived<'neutral' | 'accent' | 'warn' | 'danger'>(
		status === 'done' ? 'accent' : status === 'failed' ? 'danger' : status === 'running' ? 'warn' : 'neutral',
	);
	const computedStatusLabel = $derived(
		statusLabel ??
			(status === 'running'
				? 'In progress'
				: status === 'done'
					? 'Done'
					: status === 'failed'
						? 'Paused'
						: status === 'cancelled'
							? 'Cancelled'
							: 'Waiting'),
	);
</script>

<section class={`pb-card ${className}`.trim()} data-kind={kind} aria-label={title || kind}>
	{#if kind === 'todo'}
		<header class="pb-head">
			<div class="pb-head-left">
				<span class="pb-mascot" aria-hidden="true">
					<Mascot {agent} size={20} live mood={todoItems.some((i) => i.state === 'running') ? 'thinking' : 'idle'} />
				</span>
				<h3 class="pb-title">{title || 'Tasks'}</h3>
			</div>
			<span class="pb-count">{doneTodoCount}/{todoItems.length}</span>
		</header>
		<ul class="pb-todo-list">
			{#each todoItems as item, idx (idx)}
				<li class="pb-todo-item" data-state={item.state}>
					<span class="pb-state-icon" aria-hidden="true">
						{#if item.state === 'done'}
							<Icon icon={Check} size={13} />
						{:else if item.state === 'running'}
							<span class="pb-spin"><Icon icon={LoaderCircle} size={13} /></span>
						{:else}
							<Icon icon={Circle} size={12} />
						{/if}
					</span>
					{#if item.onopen}
						<button type="button" class="pb-todo-open" aria-label={item.openLabel ?? item.text} onclick={item.onopen}>{item.text}</button>
					{:else}
						<span class="pb-todo-text">{item.text}</span>
					{/if}
				</li>
			{/each}
		</ul>
	{:else if kind === 'stepper'}
		{#if title}
			<header class="pb-head">
				<h3 class="pb-title">{title}</h3>
			</header>
		{/if}
		<ol class="pb-rail-list">
			{#each steps as step, idx (idx)}
				<li class="pb-rail-item" data-status={step.status}>
					<span class="pb-rail-col" aria-hidden="true">
						<span class="pb-node">
							{#if step.status === 'done'}
								<Icon icon={Check} size={12} />
							{:else if step.status === 'failed'}
								<Icon icon={AlertCircle} size={12} />
							{:else if step.status === 'skipped'}
								<Icon icon={Minus} size={12} />
							{:else if step.status === 'current'}
								<span class="pb-live-dot"></span>
							{:else}
								<span class="pb-idle-dot"></span>
							{/if}
						</span>
						{#if idx < steps.length - 1}
							<span class="pb-line"></span>
						{/if}
					</span>
					<div class="pb-rail-copy">
						<span class="pb-step-title">{step.title}</span>
						{#if step.detail}
							<span class="pb-step-detail">{step.detail}</span>
						{/if}
					</div>
				</li>
			{/each}
		</ol>
	{:else if kind === 'timeline'}
		{#if title}
			<header class="pb-head">
				<h3 class="pb-title">{title}</h3>
			</header>
		{/if}
		<ol class="pb-rail-list">
			{#each events as ev, idx (idx)}
				<li class="pb-rail-item">
					<span class="pb-rail-col" aria-hidden="true">
						<span class="pb-tl-dot"></span>
						{#if idx < events.length - 1}
							<span class="pb-line"></span>
						{/if}
					</span>
					<div class="pb-rail-copy">
						<span class="pb-tl-at">{ev.at}</span>
						<span class="pb-step-title">{ev.title}</span>
						{#if ev.detail}
							<span class="pb-step-detail">{ev.detail}</span>
						{/if}
					</div>
				</li>
			{/each}
		</ol>
	{:else}
		<div class="pb-task">
			<div class="pb-task-header">
				<span class="pb-mascot" aria-hidden="true">
					<Mascot {agent} size={32} live mood={status === 'running' ? 'thinking' : status === 'done' ? 'happy' : 'idle'} />
				</span>
				<div class="pb-task-titles">
					<h3 class="pb-title">{title}</h3>
					{#if detail}
						<p class="pb-step-detail">{detail}</p>
					{/if}
				</div>
				<span class="pb-task-badge">
					<Badge tone={taskBadgeTone} dot={status === 'running'}>{computedStatusLabel}</Badge>
				</span>
			</div>
			{#if taskPct !== null || eta}
				<div class="pb-task-footer">
					{#if taskPct !== null}
						<div class="pb-track" role="progressbar" aria-valuenow={taskPct} aria-valuemin={0} aria-valuemax={100}>
							<span class="pb-fill" style={`transform:scaleX(${taskPct / 100})`}></span>
						</div>
					{/if}
					<div class="pb-task-nums">
						{#if taskPct !== null}
							<span class="pb-pct">{taskPct}%</span>
						{/if}
						{#if eta}
							<span class="pb-eta">
								<Icon icon={Clock} size={12} />
								<span>{eta}</span>
							</span>
						{/if}
					</div>
				</div>
			{/if}
		</div>
	{/if}
</section>

<style>
	.pb-card {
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

	.pb-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 11px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.pb-head-left {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 9px;
	}

	.pb-mascot {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
	}

	.pb-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.pb-count {
		flex-shrink: 0;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pb-todo-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 10px 16px 12px;
		list-style: none;
		gap: 8px;
	}

	.pb-todo-item {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text);
	}

	.pb-todo-item[data-state='done'] {
		color: var(--nv-text-3);
	}

	.pb-todo-item[data-state='done'] .pb-todo-text {
		text-decoration: line-through;
	}

	.pb-todo-text {
		min-width: 0;
		flex: 1;
	}

	.pb-todo-open {
		position: relative;
		min-width: 0;
		flex: 1;
		margin: 0;
		padding: 0;
		border: 0;
		background: none;
		font: inherit;
		text-align: start;
		color: var(--nv-text);
		cursor: pointer;
		text-decoration: underline transparent;
		text-underline-offset: 3px;
		transition: text-decoration-color var(--nv-dur-fast) var(--nv-ease-out);
	}

	.pb-todo-open::after {
		position: absolute;
		inset: -4px -16px -4px -44px;
		border-radius: var(--nv-r-sm);
		content: '';
	}

	.pb-todo-open:focus-visible {
		outline: none;
	}

	.pb-todo-open:focus-visible::after {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) {
		.pb-todo-open:hover {
			text-decoration-color: currentColor;
		}
	}

	@media (pointer: coarse) {
		.pb-todo-item:has(.pb-todo-open) {
			min-height: 36px;
			align-items: center;
		}
	}

	.pb-state-icon {
		display: inline-flex;
		width: 18px;
		height: 20px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.pb-todo-item[data-state='done'] .pb-state-icon,
	.pb-todo-item[data-state='running'] .pb-state-icon {
		color: var(--nv-accent-text);
	}

	.pb-spin {
		display: inline-flex;
		animation: pb-rotate 1.1s linear infinite;
	}

	@keyframes pb-rotate {
		to {
			transform: rotate(360deg);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pb-spin {
			animation: none;
		}
	}

	.pb-rail-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 14px 16px;
		list-style: none;
	}

	.pb-rail-item {
		display: flex;
		align-items: stretch;
		gap: 10px;
	}

	.pb-rail-col {
		display: flex;
		width: 18px;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
	}

	.pb-node {
		display: inline-flex;
		width: 18px;
		height: 18px;
		margin-top: 1px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
	}

	.pb-rail-item[data-status='done'] .pb-node {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.pb-rail-item[data-status='current'] .pb-node {
		background: var(--nv-accent-soft);
	}

	.pb-rail-item[data-status='failed'] .pb-node {
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	.pb-live-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.pb-idle-dot {
		width: 5px;
		height: 5px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.pb-tl-dot {
		width: 8px;
		height: 8px;
		margin-top: 5px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 2px solid var(--nv-accent);
		background: var(--nv-surface);
	}

	.pb-line {
		width: 1px;
		flex: 1;
		min-height: 14px;
		margin-block: 3px;
		background: var(--nv-border);
	}

	.pb-rail-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		padding-bottom: 14px;
	}

	.pb-rail-item:last-child .pb-rail-copy {
		padding-bottom: 0;
	}

	.pb-tl-at {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.pb-step-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		line-height: 1.4;
		color: var(--nv-text);
	}

	.pb-rail-item[data-status='skipped'] .pb-step-title {
		color: var(--nv-text-3);
	}

	.pb-step-detail {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.pb-task {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 14px 16px;
	}

	.pb-task-header {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: start;
		gap: 10px 12px;
	}

	.pb-task-titles {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.pb-task-badge {
		display: inline-flex;
		flex-shrink: 0;
		justify-self: end;
	}

	.pb-task-footer {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.pb-track {
		position: relative;
		height: 5px;
		min-width: 0;
		flex: 1;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.pb-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: reduce) {
		.pb-fill {
			transition: none;
		}
	}

	.pb-task-nums {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
	}

	.pb-pct {
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.pb-eta {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	@container (max-width: 420px) {
		.pb-task {
			gap: 12px;
			padding: 14px;
		}

		.pb-task-header {
			grid-template-columns: auto minmax(0, 1fr);
			align-items: center;
			gap: 10px 12px;
		}

		.pb-task-header .pb-mascot {
			grid-column: 1;
			grid-row: 1;
		}

		.pb-task-badge {
			grid-column: 2;
			grid-row: 1;
			justify-self: end;
		}

		.pb-task-titles {
			grid-column: 1 / -1;
			grid-row: 2;
		}

		.pb-task-footer {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
		}

		.pb-track {
			flex: none;
			width: 100%;
		}

		.pb-task-nums {
			justify-content: space-between;
		}
	}
</style>
