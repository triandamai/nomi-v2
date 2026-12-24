<script lang="ts">
	import { Check, ChevronLeft, ChevronRight, Minus, Plus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Badge from '../primitives/Badge.svelte';
	import Button from '../primitives/Button.svelte';
	import Dialog from '../primitives/Dialog.svelte';
	import ClarifyChoices from './ClarifyChoices.svelte';

	export type ClarifyOption = {
		title: string;
		detail?: string;
		recommended?: boolean;
	};

	export type ClarifyStep = {
		topic?: string;
		title: string;
		helper?: string;
		multiple?: boolean;
		other?: boolean;
		options: ClarifyOption[];
	};

	export type DecisionChoice = {
		title: string;
		detail?: string;
		pros?: string[];
		cons?: string[];
		suggested?: boolean;
	};

	type Props = {
		kind: 'questions' | 'decision';
		blocking?: boolean;
		answers?: (string[] | null)[];
		settled?: boolean;
		name?: string;
		agent?: CrewId;
		title?: string;
		questions?: ClarifyStep[];
		question?: string;
		options?: DecisionChoice[];
		presentation?: 'inline' | 'sheet';
		sheetOpen?: boolean;
		recommendedLabel?: string;
		otherLabel?: string;
		otherPlaceholder?: string;
		backLabel?: string;
		nextLabel?: string;
		skipLabel?: string;
		submitLabel?: string;
		parkedActionLabel?: string;
		onSubmit?: (answers: string[][]) => unknown;
		onPickDecision?: (title: string) => void;
		class?: string;
	};

	let {
		kind,
		blocking = true,
		answers = [],
		settled = false,
		name = '',
		agent = 'nomi',
		title: givenTitle,
		questions = [],
		question = '',
		options = [],
		presentation = 'inline',
		sheetOpen = $bindable(false),
		recommendedLabel = 'Recommended',
		otherLabel = 'Something else…',
		otherPlaceholder = 'Type your own answer…',
		backLabel = 'Back',
		nextLabel = 'Next',
		skipLabel = 'Skip',
		submitLabel = 'Send answers',
		parkedActionLabel = 'Answer',
		onSubmit,
		onPickDecision,
		class: className = '',
	}: Props = $props();

	const title = $derived(givenTitle ?? 'A few quick questions');
	let step = $state(0);
	let picked = $state<Record<number, string[]>>({});
	let otherMode = $state<Record<number, boolean>>({});
	let otherText = $state<Record<number, string>>({});
	let pickedDecision = $state<string | null>(null);
	let submitted = $state(false);

	const current = $derived(questions[step]);
	const totalSteps = $derived(questions.length);
	const isLast = $derived(step >= totalSteps - 1);
	const remainingCount = $derived(Math.max(1, totalSteps - step));

	function currentSelection(index: number): string[] {
		const base = picked[index] ?? [];
		const custom = otherMode[index] ? (otherText[index] ?? '').trim() : '';
		return custom ? [...base, custom] : base;
	}

	function toggleOption(optionTitle: string, multiple: boolean) {
		const existing = picked[step] ?? [];
		if (multiple) {
			const next = existing.includes(optionTitle)
				? existing.filter((item) => item !== optionTitle)
				: [...existing, optionTitle];
			picked = { ...picked, [step]: next };
		} else {
			otherMode = { ...otherMode, [step]: false };
			picked = { ...picked, [step]: [optionTitle] };
		}
	}

	function selectOther() {
		if (!current?.multiple) {
			picked = { ...picked, [step]: [] };
		}
		otherMode = { ...otherMode, [step]: !otherMode[step] };
	}

	function finish() {
		const out = questions.map((_, idx) => currentSelection(idx));
		submitted = true;
		sheetOpen = false;
		onSubmit?.(out);
	}

	function nextOrSubmit() {
		if (isLast) finish();
		else step += 1;
	}
</script>

{#snippet questionContent(inDialog: boolean)}
	{#if current}
		<div class="cl-body" data-dialog={inDialog ? 'true' : undefined}>
			{#key step}
				<div class="cl-step-pane">
					<div class="cl-step-head">
						{#if (current.topic && !(inDialog && totalSteps === 1)) || totalSteps > 1}
							<div class="cl-step-meta">
								{#if current.topic && !(inDialog && totalSteps === 1)}
									<span class="cl-topic">{current.topic}</span>
								{/if}
								{#if totalSteps > 1}
									<span class="cl-counter">{step + 1} / {totalSteps}</span>
								{/if}
							</div>
						{/if}
						<h4 class="cl-question">{current.title}</h4>
					</div>
					<div class="cl-options" role={current.multiple ? 'group' : 'radiogroup'} aria-label={current.title}>
						{#each current.options as opt, idx (idx)}
							{@const active = (picked[step] ?? []).includes(opt.title)}
							<button
								type="button"
								class="cl-opt"
								role={current.multiple ? 'checkbox' : 'radio'}
								aria-checked={active}
								data-active={active}
								onclick={() => toggleOption(opt.title, Boolean(current.multiple))}
							>
								<span class="cl-check" aria-hidden="true">
									{#if active}<Icon icon={Check} size={12} />{/if}
								</span>
								<span class="cl-opt-copy">
									<span class="cl-opt-top">
										<span class="cl-opt-title">{opt.title}</span>
										{#if opt.recommended}
											<Badge tone="accent">{recommendedLabel}</Badge>
										{/if}
									</span>
									{#if opt.detail}
										<span class="cl-opt-detail">{opt.detail}</span>
									{/if}
								</span>
							</button>
						{/each}
						{#if current.other}
							<button
								type="button"
								class="cl-opt"
								aria-pressed={Boolean(otherMode[step])}
								data-active={Boolean(otherMode[step])}
								onclick={selectOther}
							>
								<span class="cl-check" aria-hidden="true">
									{#if otherMode[step]}<Icon icon={Check} size={12} />{/if}
								</span>
								<span class="cl-opt-title">{otherLabel}</span>
							</button>
							{#if otherMode[step]}
								<input
									type="text"
									class="cl-other-input"
									placeholder={otherPlaceholder}
									value={otherText[step] ?? ''}
									oninput={(e) => (otherText = { ...otherText, [step]: e.currentTarget.value })}
								/>
							{/if}
						{/if}
					</div>
				</div>
			{/key}
		</div>
	{/if}
{/snippet}

{#snippet questionControls(inDialog: boolean)}
	{#if current}
		<div class="cl-controls" data-dialog={inDialog ? 'true' : undefined}>
			{#if step > 0}
				<div class="cl-back">
					<Button variant="ghost" size="sm" onclick={() => (step -= 1)}>
						<Icon icon={ChevronLeft} size={14} />
						<span>{backLabel}</span>
					</Button>
				</div>
			{/if}
			<div class="cl-primary-actions">
				{#if inDialog && step === 0}
					<Button variant="secondary" size="sm" onclick={() => (sheetOpen = false)}>
						Cancel
					</Button>
				{/if}
				{#if !isLast}
					<Button variant="secondary" size="sm" onclick={() => (step += 1)}>{skipLabel}</Button>
				{/if}
				<Button
					variant="primary"
					size="sm"
					disabled={currentSelection(step).length === 0 && isLast}
					onclick={nextOrSubmit}
				>
					<span>{isLast ? submitLabel : nextLabel}</span>
					{#if !isLast}<Icon icon={ChevronRight} size={14} />{/if}
				</Button>
			</div>
		</div>
	{/if}
{/snippet}

{#if kind === 'decision'}
	<section class={`cl-card ${className}`.trim()} aria-label={question}>
		<header class="cl-head">
			<h3 class="cl-title">{question}</h3>
		</header>
		<div class="cl-decision-grid">
			{#each options as opt, idx (idx)}
				{@const chosen = pickedDecision === opt.title}
				<button
					type="button"
					class="cl-dec-card"
					data-active={chosen}
					data-suggested={opt.suggested ? 'true' : undefined}
					aria-pressed={chosen}
					onclick={() => {
						pickedDecision = opt.title;
						onPickDecision?.(opt.title);
					}}
				>
					<span class="cl-opt-top">
						<span class="cl-dec-title">{opt.title}</span>
						{#if opt.suggested}
							<Badge tone="accent">{recommendedLabel}</Badge>
						{/if}
					</span>
					{#if opt.detail}
						<span class="cl-opt-detail">{opt.detail}</span>
					{/if}
					{#if opt.pros?.length || opt.cons?.length}
						<span class="cl-procon">
							{#each opt.pros ?? [] as pro, pIdx (pIdx)}
								<span class="cl-pro">
									<Icon icon={Plus} size={12} />
									<span>{pro}</span>
								</span>
							{/each}
							{#each opt.cons ?? [] as con, cIdx (cIdx)}
								<span class="cl-con">
									<Icon icon={Minus} size={12} />
									<span>{con}</span>
								</span>
							{/each}
						</span>
					{/if}
				</button>
			{/each}
		</div>
	</section>
{:else if !blocking}
	<ClarifyChoices {name} title={givenTitle} {questions} {answers} {settled} {onSubmit} class={className} />
{:else if presentation === 'sheet'}
	{#if !submitted}
		<div class={`cl-flowbar ${className}`.trim()}>
			<div class="cl-flowbar-left">
				<Mascot {agent} size={20} live mood="idle" />
				<span class="cl-flowbar-text">
					{remainingCount === 1 ? '1 question waiting' : `${remainingCount} questions waiting`}
				</span>
			</div>
			<Button variant="primary" size="sm" onclick={() => (sheetOpen = true)}>
				{parkedActionLabel}
			</Button>
		</div>
	{/if}
	<Dialog bind:open={sheetOpen} {title} size="md">
		{@render questionContent(true)}
		{#snippet footer()}
			{@render questionControls(true)}
		{/snippet}
	</Dialog>
{:else}
	<section class={`cl-card ${className}`.trim()} aria-label={title}>
		<header class="cl-head">
			<div class="cl-head-left">
				<Mascot {agent} size={20} live mood={submitted ? 'happy' : 'idle'} />
				<h3 class="cl-title">{title}</h3>
			</div>
			{#if submitted}
				<Badge tone="accent">Answered</Badge>
			{/if}
		</header>
		{#if !submitted}
			{@render questionContent(false)}
			<footer class="cl-foot">
				{@render questionControls(false)}
			</footer>
		{/if}
	</section>
{/if}

<style>
	.cl-card {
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

	.cl-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 11px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.cl-head-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.cl-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.3;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.cl-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 14px 16px;
	}

	.cl-body[data-dialog='true'] {
		padding: 0;
	}

	.cl-step-pane {
		display: flex;
		flex-direction: column;
		gap: 14px;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.cl-step-head {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.cl-step-pane {
				opacity: 0;
				transform: translateY(4px);
			}
		}
	}

	.cl-step-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.cl-topic,
	.cl-counter {
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.cl-question {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.35;
		color: var(--nv-text);
	}

	.cl-options {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.cl-opt {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: flex-start;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cl-opt:active {
		transform: scale(0.985);
	}

	@media (hover: hover) and (pointer: fine) {
		.cl-opt:hover {
			border-color: var(--nv-border-strong);
		}
	}

	.cl-opt[data-active='true'] {
		border-color: var(--nv-accent);
		background: color-mix(in oklab, var(--nv-accent-soft) 55%, var(--nv-bg));
	}

	.cl-check {
		display: inline-flex;
		width: 18px;
		height: 18px;
		margin-top: 1px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-border-strong);
		color: var(--nv-accent-ink);
	}

	.cl-opt[data-active='true'] .cl-check {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.cl-opt-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.cl-opt-top {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.cl-opt-title,
	.cl-dec-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	.cl-dec-title {
		font-weight: var(--nv-weight-medium, 500);
	}

	.cl-opt-detail {
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.cl-other-input {
		width: 100%;
		min-height: 40px;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 16px;
	}

	.cl-foot {
		padding: 10px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.cl-controls {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.cl-back {
		display: flex;
		align-items: center;
	}

	.cl-primary-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.cl-decision-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
		gap: 10px;
		padding: 12px 14px 14px;
	}

	.cl-dec-card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 6px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cl-dec-card:active {
		transform: scale(0.985);
	}

	@media (hover: hover) and (pointer: fine) {
		.cl-dec-card:hover {
			border-color: var(--nv-border-strong);
		}
	}

	.cl-dec-card[data-active='true'],
	.cl-dec-card[data-suggested='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
	}

	.cl-dec-card[data-active='true'] {
		border-color: var(--nv-accent);
		background: color-mix(in oklab, var(--nv-accent-soft) 50%, var(--nv-bg));
	}

	.cl-procon {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding-top: 4px;
		font-size: var(--nv-text-meta);
	}

	.cl-pro,
	.cl-con {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		line-height: 1.4;
	}

	.cl-pro {
		color: var(--nv-accent-text);
	}

	.cl-con {
		color: var(--nv-text-2);
	}

	.cl-flowbar {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 35%, var(--nv-border));
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-card);
	}

	.cl-flowbar-left {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.cl-flowbar-text {
		font-size: var(--nv-text-body);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	@container (max-width: 440px) {
		.cl-body:not([data-dialog='true']) {
			padding: 14px;
		}

		.cl-foot {
			padding: 12px 14px;
		}

		.cl-decision-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.cl-controls {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			width: 100%;
			gap: 8px;
		}

		.cl-back,
		.cl-primary-actions {
			display: contents;
			margin-inline-start: 0;
		}

		.cl-controls :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
