<script lang="ts">
	import { tick } from 'svelte';
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '../primitives/Button.svelte';
	import ChoiceRows from './ChoiceRows.svelte';
	import type { ClarifyStep } from './ClarifyCard.svelte';

	type Props = {
		name: string;
		title?: string;
		questions: ClarifyStep[];
		answers: (string[] | null)[];
		settled?: boolean;
		onSubmit?: (answers: string[][]) => unknown;
		class?: string;
	};

	let { name, title = '', questions, answers, settled = false, onSubmit, class: className = '' }: Props = $props();

	const id = $props.id();
	let root = $state<HTMLElement>();
	let sending = $state(false);
	let notSent = $state(false);

	const recommended = $derived(JSON.stringify(questions.map((question) => question.options.filter((option) => option.recommended).map((option) => option.title))));
	const given = $derived(JSON.stringify(questions.map((_, index) => answers[index] ?? null)));
	const kept = $derived((JSON.parse(given) as (string[] | null)[]).map((answer, index) => answer ?? (JSON.parse(recommended) as string[][])[index]));
	const answered = $derived((JSON.parse(given) as (string[] | null)[]).every(Boolean));

	let picked = $derived(kept);
	let typed = $derived(kept.map((answer, index) => (questions[index].multiple ? '' : (answer.find((one) => !questions[index].options.some((option) => option.title === one)) ?? ''))));
	let writing = $derived(typed.map((text) => text !== ''));
	let open = $derived(!settled && !answered);

	const same = (one: string[], other: string[]) => one.length === other.length && one.every((value) => other.includes(value));
	const chosen = $derived(picked.map((answer, index) => (typed[index].trim() ? [typed[index].trim()] : writing[index] ? [] : answer)));
	const ready = $derived(chosen.every((answer) => answer.length > 0));
	const wasChanged = (index: number) => !same(kept[index], (JSON.parse(recommended) as string[][])[index]);
	const line = (index: number) => (wasChanged(index) ? m.choice_changed({ answer: kept[index].join(', '), name }) : kept[index].join(', '));
	const said = $derived(open ? '' : questions.map((_, index) => line(index)).join('. '));

	function pick(index: number, option: string) {
		const now = picked[index];
		const next = questions[index].multiple ? questions[index].options.map((one) => one.title).filter((one) => now.includes(one) !== (one === option)) : [option];
		picked = picked.with(index, next);
		typed = typed.with(index, '');
		writing = writing.with(index, false);
	}

	async function write(index: number) {
		writing = writing.with(index, true);
		if (!questions[index].multiple) picked = picked.with(index, []);
		await tick();
		root?.querySelector<HTMLElement>(`[data-other="${index}"]`)?.focus();
	}

	async function reopen() {
		open = true;
		await tick();
		root?.querySelector<HTMLElement>('[data-option]')?.focus({ preventScroll: true });
	}

	async function goOn() {
		if (!ready || sending) return;
		const nothingNew = answered && chosen.every((answer, index) => same(answer, kept[index]));
		if (!nothingNew) {
			sending = true;
			notSent = false;
			const done = await onSubmit?.($state.snapshot(chosen));
			sending = false;
			if (done === false) return void (notSent = true);
		}
		open = false;
		await tick();
		root?.querySelector<HTMLElement>('[data-change]')?.focus({ preventScroll: true });
	}
</script>

<section bind:this={root} class={`cc ${className}`.trim()} data-open={open} aria-label={title || m.clarify_topics()}>
	<p class="cc-said" aria-live="polite">{said}</p>
	{#if open}
		<div class="cc-lead">
			{#if title}<p class="cc-title">{title}</p>{/if}
			<p class="cc-note">{m.choice_keeps_working({ name })}</p>
		</div>
		{#each questions as question, index (index)}
			<div class="cc-question">
				<h4 id={`${id}-${index}`} class="cc-title">{question.title}</h4>
				{#if question.helper || question.multiple}
					<p class="cc-note">{question.helper} {#if question.multiple}{m.clarify_pick_many()}{/if}</p>
				{/if}
				<ChoiceRows options={question.options} picked={chosen[index]} multiple={question.multiple} labelledby={`${id}-${index}`} onpick={(option) => pick(index, option)} />
				{#if question.other}
					{#if writing[index]}
						<input
							type="text"
							class="cc-other"
							data-other={index}
							maxlength="500"
							aria-label={m.clarify_your_answer()}
							placeholder={m.clarify_your_answer_hint()}
							value={typed[index]}
							oninput={(event) => (typed = typed.with(index, event.currentTarget.value))}
							onkeydown={(event) => event.key === 'Enter' && !event.isComposing && void goOn()}
						/>
					{:else}
						<div><Button variant="ghost" size="sm" onclick={() => void write(index)}>{m.choice_other()}</Button></div>
					{/if}
				{/if}
			</div>
		{/each}
		{#if notSent}<p class="cc-problem" role="alert">{m.choice_not_sent()}</p>{/if}
		<Button variant="primary" width="full" loading={sending} disabled={!ready} onclick={() => void goOn()}>{m.choice_go_on()}</Button>
	{:else}
		<div class="cc-kept">
			<ul>
				{#each questions as question, index (index)}
					<li>
						<span class="cc-tick" aria-hidden="true"><Icon icon={Check} size={14} /></span>
						<span class="cc-note">{question.title}</span>
						<span class="cc-answer">{line(index)}</span>
					</li>
				{/each}
			</ul>
			<button type="button" class="cc-change" data-change onclick={() => void reopen()}>{m.choice_change()}</button>
		</div>
	{/if}
</section>

<style>
	.cc {
		position: relative;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 16px;
		padding: 14px 16px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
	}

	.cc[data-open='false'] {
		padding: 10px 14px;
	}

	.cc-said {
		position: absolute;
		overflow: hidden;
		width: 1px;
		height: 1px;
		margin: -1px;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.cc-lead,
	.cc-question {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 8px;
	}

	.cc-lead {
		gap: 2px;
	}

	.cc-title {
		margin: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium);
		line-height: 1.4;
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}

	.cc-note {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		overflow-wrap: anywhere;
	}

	.cc-problem {
		margin: 0;
		color: var(--nv-danger);
		font-size: var(--nv-text-meta);
	}

	.cc-other {
		width: 100%;
		min-width: 0;
		min-height: 44px;
		padding: 8px 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-body);
	}

	.cc-other:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	.cc-kept {
		display: flex;
		align-items: flex-start;
		gap: 12px;
	}

	.cc-kept ul {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		padding: 0;
		margin: 0;
		gap: 8px;
		list-style: none;
	}

	.cc-kept li {
		display: grid;
		column-gap: 8px;
		grid-template-columns: 14px minmax(0, 1fr);
	}

	.cc-tick {
		display: inline-flex;
		align-self: center;
		color: var(--nv-accent);
	}

	.cc-answer {
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		grid-column: 2;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	.cc-change {
		position: relative;
		min-height: 24px;
		flex-shrink: 0;
		padding: 0 4px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cc-change::after {
		position: absolute;
		content: '';
		inset: -10px -8px;
	}

	.cc-change:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	@media (hover: hover) {
		.cc-change:hover {
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse) {
		.cc-other {
			font-size: 16px;
		}
	}
</style>
