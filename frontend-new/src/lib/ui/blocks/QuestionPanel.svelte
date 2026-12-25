<script lang="ts">
	import { tick } from 'svelte';
	import { Check, ChevronLeft, X } from '@lucide/svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { AgentShapeName, AgentTone } from '$lib/ds/agents/shapes';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '../primitives/Button.svelte';

	type Props = {
		question: { title: string; helper?: string; multiple?: boolean; options: { title: string; detail?: string; recommended?: boolean }[] };
		step: number;
		total: number;
		picked: string[];
		who?: { agent: CrewId; shape?: AgentShapeName; tone?: AgentTone };
		onpick: (title: string) => void;
		onback: () => void;
		onclose: () => void;
	};

	let { question, step, total, picked, who, onpick, onback, onclose }: Props = $props();

	const id = $props.id();
	let panel = $state<HTMLElement>();
	const columns = $derived(question.options.length % 3 === 0 ? 3 : question.options.length % 2 === 0 ? 2 : 1);

	let shown: number | undefined;
	$effect(() => {
		const moved = shown !== undefined && shown !== step;
		shown = step;
		if (!moved) return;
		void tick().then(() => {
			if (document.activeElement && document.activeElement !== document.body) return;
			(panel?.querySelector<HTMLElement>('[data-option]') ?? panel)?.focus({ preventScroll: true });
		});
	});
</script>

<section bind:this={panel} class="qp" aria-labelledby={`${id}-title`} tabindex="-1">
	<div class="qp-head">
		{#if who}<span class="qp-face"><Mascot agent={who.agent} shape={who.shape} tone={who.tone} size={20} live /></span>{/if}
		<h3 id={`${id}-title`}>{question.title}</h3>
		{#if total > 1}<span class="qp-count">{m.clarify_progress({ n: String(step + 1), total: String(total) })}</span>{/if}
		<div class="qp-tools">
			{#if step > 0}
				<Button variant="ghost" iconOnly ariaLabel={m.clarify_back_one()} onclick={onback}><Icon icon={ChevronLeft} size={16} /></Button>
			{/if}
			<Button variant="ghost" iconOnly ariaLabel={m.clarify_later()} onclick={onclose}><Icon icon={X} size={16} /></Button>
		</div>
	</div>

	{#if question.helper || question.multiple}
		<p class="qp-helper">
			{question.helper}
			{#if question.multiple}{m.clarify_pick_many()}{/if}
		</p>
	{/if}

	{#if question.options.length > 0}
		{#key step}
			<div class="qp-scroll" data-nv-scroll>
				<div class="qp-options" role="group" aria-labelledby={`${id}-title`} data-columns={columns}>
					{#each question.options as option (option.title)}
						{@const on = picked.includes(option.title)}
						<button type="button" class="qp-option" data-option aria-pressed={on} onclick={() => onpick(option.title)}>
							{#if question.multiple}<span class="qp-mark" aria-hidden="true"><Icon icon={Check} size={12} /></span>{/if}
							<span class="qp-copy">
								<span>{option.title}</span>
								{#if option.detail}<span class="qp-note">{option.detail}</span>{/if}
							</span>
							{#if option.recommended}<span class="qp-note">{m.choice_recommended()}</span>{/if}
						</button>
					{/each}
				</div>
			</div>
		{/key}
	{/if}
</section>

<style>
	.qp {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
		container-type: inline-size;
		outline: none;
	}

	.qp-head {
		display: grid;
		align-items: center;
		column-gap: 8px;
		grid-template-areas: 'face count tools' 'title title title';
		grid-template-columns: auto minmax(0, 1fr) auto;
	}

	.qp-face {
		display: inline-flex;
		grid-area: face;
	}

	.qp-head h3 {
		min-width: 0;
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium);
		grid-area: title;
		line-height: 1.4;
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}

	.qp-count {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		grid-area: count;
	}

	.qp-tools {
		display: flex;
		min-height: 34px;
		grid-area: tools;
	}

	.qp-helper {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		overflow-wrap: anywhere;
	}

	.qp-scroll {
		max-height: clamp(96px, calc(var(--viewport-height, 100dvh) - 360px), 320px);
		flex-shrink: 0;
		border-radius: var(--nv-r-md);
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	@supports (animation-timeline: scroll()) {
		.qp-scroll {
			animation: qp-more linear both;
			animation-timeline: scroll(self);
		}
	}

	@keyframes qp-more {
		0%,
		95% {
			mask-image: linear-gradient(black calc(100% - 32px), transparent);
		}

		100% {
			mask-image: none;
		}
	}

	.qp-options {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
	}

	.qp-option {
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 44px;
		align-items: center;
		gap: 12px;
		padding: 8px 12px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-body);
		line-height: 1.4;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.qp-option + .qp-option {
		border-top: 1px solid var(--nv-border);
	}

	.qp-option:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) {
		.qp-option:hover {
			background: var(--nv-surface-2);
		}
	}

	.qp-option:active {
		background: var(--nv-surface-2);
	}

	.qp-option[aria-pressed='true'] {
		background: var(--nv-accent-soft);
	}

	.qp-mark {
		display: inline-flex;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-text-3);
		border-radius: 4px;
		color: transparent;
	}

	.qp-option[aria-pressed='true'] .qp-mark {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.qp-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-wrap: anywhere;
	}

	.qp-note {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.4;
	}

	.qp-option > .qp-note {
		flex-shrink: 0;
	}

	:global([data-short-viewport]) .qp-head {
		grid-template-areas: 'face title count tools';
		grid-template-columns: auto minmax(0, 1fr) auto auto;
	}

	:global([data-short-viewport]) .qp-head:has(:global(button + button)) .qp-count,
	:global([data-short-viewport]) .qp-helper,
	:global([data-short-viewport] [data-composer][data-phone]:has(textarea:focus)) :is(.qp-scroll, .qp-tools) {
		display: none;
	}

	@media (pointer: coarse) {
		:global([data-short-viewport] [data-composer]:has(textarea:focus)) :is(.qp-scroll, .qp-tools) {
			display: none;
		}
	}

	@container (min-width: 520px) {
		.qp-head {
			grid-template-areas: 'face title count tools';
			grid-template-columns: auto minmax(0, 1fr) auto auto;
		}

		.qp-options:not([data-columns='1']) {
			display: grid;
			overflow: visible;
			border: 0;
			border-radius: 0;
			gap: 8px;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.qp-options[data-columns='3'] {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.qp-options:not([data-columns='1']) .qp-option {
			height: 100%;
			border: 1px solid var(--nv-border);
			border-radius: var(--nv-r-md);
		}

		.qp-options:not([data-columns='1']) .qp-option[aria-pressed='true'] {
			border-color: var(--nv-accent);
		}
	}
</style>
