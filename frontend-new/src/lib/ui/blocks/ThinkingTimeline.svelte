<script lang="ts">
	import { Check, ChevronRight, FileCode2, FileText, Globe, Lightbulb, Terminal } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type ThinkingStep = {
		tool: string;
		target?: string;
		detail?: string;
		duration?: string;
		kind?: 'read' | 'edit' | 'run' | 'search' | 'think' | 'check';
		added?: number;
		removed?: number;
		chips?: string[];
	};

	export type ThinkingLabels = {
		working?: string;
		done?: (elapsed: string) => string;
		steps?: (count: number) => string;
		finished?: string;
	};

	type Props = {
		labels?: ThinkingLabels;
		meta?: string;
		elapsed?: string;
		steps: ThinkingStep[];
		defaultOpen?: boolean;
		working?: boolean;
	};

	let { elapsed = '4s', steps, defaultOpen = false, working = false, labels = {}, meta }: Props = $props();

	let chosen = $state<boolean | null>(null);
	const open = $derived(chosen ?? defaultOpen);

	const summaryLabel = $derived(working ? (labels.working ?? 'Thinking…') : (labels.done?.(elapsed) ?? `Worked for ${elapsed}`));
	const stepsLabel = $derived(labels.steps?.(steps.length) ?? `${steps.length} ${steps.length === 1 ? 'step' : 'steps'}`);

	function iconFor(kind?: ThinkingStep['kind']) {
		if (kind === 'edit') return FileCode2;
		if (kind === 'run') return Terminal;
		if (kind === 'search') return Globe;
		if (kind === 'read') return FileText;
		if (kind === 'think') return Lightbulb;
		return null;
	}
</script>

<div class="tl-root">
	<button
		type="button"
		class="tl-trigger"
		aria-expanded={open}
		onclick={() => (chosen = !open)}
	>
		<span class="tl-trigger-text" data-working={working}>{summaryLabel}</span>
		{#if meta}<span class="tl-trigger-meta">· {meta}</span>{/if}
		{#if steps.length > 0}<span class="tl-trigger-meta">· {stepsLabel}</span>{/if}
		<span class="tl-chev" data-open={open ? 'true' : undefined} aria-hidden="true">
			<Icon icon={ChevronRight} size={13} />
		</span>
	</button>

	{#if open}
		<ol class="tl-list">
			{#each steps as step, idx (idx)}
				{@const StepIcon = iconFor(step.kind)}
				<li class="tl-item">
					<span class="tl-rail-col" aria-hidden="true">
						{#if StepIcon}
							<span class="tl-node-icon">
								<Icon icon={StepIcon} size={13} />
							</span>
						{:else}
							<span class="tl-node-dot"></span>
						{/if}
						<span class="tl-line"></span>
					</span>

					<div class="tl-content">
						<div class="tl-main-row">
							<span class="tl-verb" data-working={working && idx === steps.length - 1}>{step.tool}</span>
							{#if step.target}
								<span class="tl-target">{step.target}</span>
							{/if}
							{#if step.added !== undefined || step.removed !== undefined}
								<span class="tl-diff">
									{#if step.added !== undefined}<span class="diff-add">+{step.added}</span>{/if}
									{#if step.removed !== undefined}<span class="diff-del">-{step.removed}</span>{/if}
								</span>
							{/if}
							{#if step.duration}
								<span class="tl-dur">{step.duration}</span>
							{/if}
						</div>

						{#if step.detail}
							<p class="tl-detail">{step.detail}</p>
						{/if}

						{#if step.chips?.length}
							<div class="tl-chips">
								{#each step.chips as chip (chip)}
									<span class="tl-chip">{chip}</span>
								{/each}
							</div>
						{/if}
					</div>
				</li>
			{/each}

			{#if !working}
				<li class="tl-item tl-done">
					<span class="tl-rail-col" aria-hidden="true">
						<span class="tl-node-check">
							<Icon icon={Check} size={12} />
						</span>
					</span>
					<div class="tl-content">
						<span class="tl-done-label">{labels.finished ?? 'Finished'}</span>
					</div>
				</li>
			{/if}
		</ol>
	{/if}
</div>

<style>
	.tl-root {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.tl-trigger {
		position: relative;
		display: inline-flex;
		width: fit-content;
		max-width: 100%;
		min-height: 28px;
		align-items: center;
		gap: 5px;
		padding: 2px 6px 2px 0;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: color var(--nv-dur-fast) ease;
	}

	.tl-trigger::after {
		position: absolute;
		inset: -8px -4px;
		content: '';
	}

	@media (hover: hover) and (pointer: fine) {
		.tl-trigger:hover {
			color: var(--nv-text);
		}
	}

	.tl-chev {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.tl-chev[data-open='true'] {
		transform: rotate(90deg);
	}

	@media (prefers-reduced-motion: reduce) {
		.tl-chev {
			transition: none;
		}
	}

	.tl-trigger-text {
		min-width: 0;
		overflow: hidden;
		font-variant-numeric: tabular-nums;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.tl-trigger-text[data-working='true'],
	.tl-verb[data-working='true'] {
		background: linear-gradient(
			90deg,
			var(--nv-text-3) 0%,
			var(--nv-text-3) 36%,
			var(--nv-text) 50%,
			var(--nv-text-3) 64%,
			var(--nv-text-3) 100%
		);
		background-size: 240% 100%;
		background-clip: text;
		-webkit-background-clip: text;
		color: transparent;
		animation: nv-think-shimmer 1.8s linear infinite;
	}

	@keyframes nv-think-shimmer {
		0% {
			background-position: 120% 0;
		}
		100% {
			background-position: -120% 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.tl-trigger-text[data-working='true'],
		.tl-verb[data-working='true'] {
			animation: none;
			background: none;
			color: var(--nv-text-2);
		}
	}

	.tl-trigger-meta {
		flex-shrink: 0;
		white-space: nowrap;
		color: var(--nv-text-3);
		font-weight: 400;
		font-variant-numeric: tabular-nums;
	}

	.tl-list {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 0 0 2px 2px;
		list-style: none;
	}

	.tl-item {
		display: flex;
		align-items: stretch;
		gap: 10px;
	}

	.tl-rail-col {
		display: flex;
		width: 18px;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
	}

	.tl-node-icon {
		display: inline-flex;
		width: 18px;
		height: 20px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		color: var(--nv-text-3);
	}

	.tl-node-dot {
		width: 6px;
		height: 6px;
		margin-block: 7px;
		flex-shrink: 0;
		border-radius: 999px;
		background: var(--nv-border-strong);
	}

	.tl-node-check {
		display: inline-flex;
		width: 16px;
		height: 16px;
		margin-top: 2px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.tl-line {
		width: 1px;
		flex: 1;
		min-height: 10px;
		margin-block: 2px;
		background: var(--nv-border);
	}

	.tl-content {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 6px;
		padding-bottom: 10px;
	}

	.tl-done .tl-content {
		padding-bottom: 0;
	}

	.tl-main-row {
		display: flex;
		min-width: 0;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 6px;
		line-height: 20px;
		font-size: 12.5px;
	}

	.tl-verb {
		color: var(--nv-text-3);
		font-weight: 500;
		flex-shrink: 0;
	}

	.tl-target {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--nv-text-2);
		font-weight: 500;
	}

	.tl-diff {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
	}

	.diff-add {
		color: var(--nv-accent-text);
	}

	.diff-del {
		color: var(--nv-danger);
	}

	.tl-dur {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.tl-detail {
		margin: 0;
		max-width: 58ch;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.tl-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.tl-chip {
		display: inline-flex;
		align-items: center;
		padding: 3px 9px;
		border-radius: 7px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 11.5px;
		font-weight: 500;
	}

	.tl-done-label {
		line-height: 20px;
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}
</style>
