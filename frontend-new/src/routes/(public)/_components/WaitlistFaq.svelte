<script lang="ts">
	import { ChevronDown } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { waitlistFaqItems } from '$lib/waitlist/faq';

	type Props = {
		date: string;
	};

	let { date }: Props = $props();

	const items = $derived(waitlistFaqItems(date));
</script>

<section class="wf-section" id="faq" aria-labelledby="wl-faq-title">
	<h2 id="wl-faq-title" class="wf-title">{m.waitlist_faq_title()}</h2>
	<div class="wf-list">
		{#each items as item (item.id)}
			<details class="wf-item">
				<summary class="wf-summary">
					<span class="wf-question">{item.question}</span>
					<span class="wf-chevron" aria-hidden="true">
						<Icon icon={ChevronDown} size={16} />
					</span>
				</summary>
				<p class="wf-answer">{item.answer}</p>
			</details>
		{/each}
	</div>
</section>

<style>
	.wf-section {
		width: var(--ps-column);
		margin-inline: auto;
		margin-top: clamp(64px, 8vw, 96px);
	}

	.wf-title {
		margin: 0 0 18px;
		color: var(--nv-text-3);
		font-size: clamp(17px, 1.35vw, 19px);
		font-weight: 500;
		line-height: 1.5;
	}

	.wf-list {
		display: flex;
		flex-direction: column;
		border-top: 1px solid var(--nv-border);
	}

	.wf-item {
		border-bottom: 1px solid var(--nv-border);
	}

	.wf-summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		min-height: 54px;
		padding: 15px 0;
		color: var(--nv-text);
		font-size: clamp(16px, 1.25vw, 17px);
		font-weight: 500;
		line-height: 1.45;
		list-style: none;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		user-select: none;
		-webkit-user-select: none;
		transition: color var(--nv-dur-fast) ease;
	}

	.wf-summary::-webkit-details-marker {
		display: none;
	}

	.wf-summary:focus-visible {
		outline: 2px solid var(--nv-focus);
		outline-offset: 2px;
		border-radius: var(--nv-r-sm);
	}

	.wf-question {
		min-width: 0;
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}

	.wf-chevron {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		color: var(--nv-text-3);
		transition:
			transform var(--nv-dur-fast) var(--nv-ease-out),
			color var(--nv-dur-fast) ease;
	}

	.wf-item[open] .wf-chevron {
		transform: rotate(180deg);
		color: var(--nv-text);
	}

	.wf-answer {
		margin: 0;
		padding: 0 32px 18px 0;
		color: var(--nv-text-2);
		font-size: 15.5px;
		line-height: 1.65;
		text-wrap: pretty;
		overflow-wrap: anywhere;
	}

	@media (hover: hover) and (pointer: fine) {
		.wf-summary:hover .wf-chevron {
			color: var(--nv-text);
		}
	}

	@media (max-width: 640px) {
		.wf-answer {
			padding-right: 0;
			font-size: 15px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.wf-summary,
		.wf-chevron {
			transition: none;
		}
	}
</style>
