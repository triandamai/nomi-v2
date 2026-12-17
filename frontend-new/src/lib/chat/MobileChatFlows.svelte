<script lang="ts">
	import { ArrowRight, Check, Info, List, ListChecks, Pencil, Play } from '@lucide/svelte';
	import { tick, untrack } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { answersText, replyBlocks, type ReplyBlock } from '$lib/adapters/blocks';
	import { ownerList } from '$lib/adapters/phoneChat';
	import { initialAnswer, type ClarifyAnswer } from '$lib/ds/chat/clarify';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import { answerText, isAnswered, startProgress, type ClarifyProgress } from './clarifyProgress';
	import type { ThreadEntry } from './thread';
	import type { PhoneFlows } from './phoneFlows.svelte';

	type Props = {
		flows: PhoneFlows;
		entries: ThreadEntry[];
		chat: string;
		language: string;
		working: boolean;
		onsend: (text: string) => void;
		onfocus: () => void;
	};

	let { flows, entries, chat, language, working, onsend, onfocus }: Props = $props();

	const id = $props.id();
	let answerButton = $state<HTMLButtonElement>();
	let clarifyBody = $state<HTMLDivElement>();
	let runGroup = $state<HTMLDivElement>();
	let announcement = $state('');
	let typing = $state(false);
	let runChosen = $state(0);

	type Found<K extends ReplyBlock['kind']> = { block: Extract<ReplyBlock, { kind: K }>; messageId: string };
	const latest = $derived(
		entries.filter((entry): entry is Extract<ThreadEntry, { type: 'reply' }> => entry.type === 'reply' && entry.latest && !entry.failure),
	);

	function find<K extends ReplyBlock['kind']>(kind: K): Found<K> | null {
		for (const message of latest.flatMap((entry) => [entry.message, ...entry.cards]).reverse()) {
			const block = replyBlocks(message, { language }).find((one): one is Extract<ReplyBlock, { kind: K }> => one.kind === kind);
			if (block) return { block, messageId: message.id };
		}
		return null;
	}

	const asked = $derived.by(() => {
		const found = find('clarify');
		return found && !flows.answered[found.block.key] ? found : null;
	});
	const progress = $derived(asked ? (flows.progress[asked.block.key] ?? startProgress(asked.block.questions)) : null);
	const planned = $derived.by(() => {
		const found = find('plan');
		const seen = found ? flows.plans[found.messageId] : undefined;
		return found && seen?.state === 'proposed' && !flows.ran[found.messageId] ? { ...found, seen } : null;
	});

	const questions = $derived(asked?.block.questions ?? []);
	const total = $derived(questions.length);
	const reviewing = $derived(Boolean(progress && progress.step >= total));
	const question = $derived(questions[Math.min(progress?.step ?? 0, Math.max(0, total - 1))]);
	const answer = $derived(progress ? (progress.answers[progress.step] ?? null) : null);
	const otherText = $derived(answer && 'other' in answer ? answer.other : '');
	const ticked = $derived(answer && 'choices' in answer ? answer.choices.length : 0);
	const remaining = $derived(
		asked && progress ? Math.max(1, asked.block.questions.length - Math.min(progress.step, asked.block.questions.length - 1)) : 0,
	);

	const RUN = $derived([
		{ title: m.phone_run_option_run(), detail: undefined, recommended: true },
		{ title: m.phone_run_option_research(), detail: m.phone_run_option_research_detail(), recommended: false },
		{ title: m.phone_run_option_keep(), detail: m.phone_run_option_keep_detail(), recommended: false },
	]);

	$effect(() => {
		const key = asked?.block.key;
		if (!key || working) return;
		untrack(() => {
			if (flows.opened.has(key)) return;
			flows.opened.add(key);
			flows.asking = key;
			flows.sheetOpen = true;
		});
	});

	$effect(() => {
		if (!flows.sheetOpen) return;
		void tick().then(() => {
			const target = clarifyBody?.querySelector<HTMLElement>('input[type="text"], input:checked, input');
			target?.focus();
		});
	});

	$effect(() => {
		if (!flows.runOpen) return;
		runChosen = Math.max(0, RUN.findIndex((option) => option.recommended));
		requestAnimationFrame(() => runGroup?.querySelector<HTMLInputElement>('input:checked')?.focus());
	});

	function setProgress(next: ClarifyProgress) {
		if (asked) flows.progress = { ...flows.progress, [asked.block.key]: next };
	}

	function setAnswer(value: ClarifyAnswer, skipped = false) {
		if (!progress) return;
		const answers = [...progress.answers];
		const skips = [...progress.skipped];
		answers[progress.step] = value;
		skips[progress.step] = skipped;
		setProgress({ ...progress, answers, skipped: skips });
	}

	async function goStep(step: number) {
		if (!progress) return;
		typing = Boolean(questions[step] && progress.answers[step] && 'other' in progress.answers[step]!);
		setProgress({ ...progress, step });
		await tick();
		if (step < total) {
			announcement = m.phone_clarify_announce({
				n: String(step + 1),
				total: String(total),
				question: questions[step].title,
			});
		}
		clarifyBody?.querySelector<HTMLElement>('input[type="text"], input:checked, input')?.focus();
	}

	function nextStep() {
		if (!progress || !isAnswered(answer)) return;
		void goStep(progress.step + 1);
	}

	function skipStep() {
		if (!progress || !question) return;
		const recommended = question.options.findIndex((option) => option.recommended);
		setAnswer(recommended >= 0 && !question.multiple ? { choice: recommended } : null, true);
		void goStep(progress.step + 1);
	}

	function toggleChoice(choice: number) {
		const current = answer && 'choices' in answer ? answer.choices : [];
		const nextChoices = current.includes(choice)
			? current.filter((one) => one !== choice)
			: [...current, choice].sort((a, b) => a - b);
		setAnswer({ choices: nextChoices });
	}

	async function openOther() {
		typing = true;
		if (!(answer && 'other' in answer)) setAnswer({ other: '' });
		await tick();
		clarifyBody?.querySelector<HTMLInputElement>('input[type="text"]')?.focus();
	}

	async function showSuggestions() {
		if (!question) return;
		typing = false;
		if (answer && 'other' in answer && !answer.other.trim()) setAnswer(initialAnswer(question));
		await tick();
		clarifyBody?.querySelector<HTMLInputElement>('input[type="radio"]')?.focus();
	}

	function finish() {
		if (!asked || !progress) return;
		const { block } = asked;
		const picked = block.questions.map((q, index) => [answerText(q, progress.answers[index] ?? null)].filter(Boolean));
		const defaults = progress.skipped.filter((skipped, index) => skipped && isAnswered(progress.answers[index] ?? null)).length;
		flows.answered = { ...flows.answered, [block.key]: { count: block.questions.length, defaults } };
		flows.sheetOpen = false;
		onsend(answersText(block.asked.map((q) => ({ question: q })), picked));
	}

	async function parked() {
		flows.sheetOpen = false;
		await tick();
		answerButton?.focus();
	}

	function runPlan(index: number) {
		if (!planned) return;
		flows.runOpen = false;
		if (index === 2) {
			flows.notice = m.phone_plan_changing({ version: String(planned.seen.version) });
		} else {
			flows.ran = { ...flows.ran, [planned.messageId]: true };
			onsend(RUN[index].title);
			announcement = m.phone_run_sent();
		}
		onfocus();
	}
</script>

<p class="sr-only" aria-live="polite">{announcement}</p>

{#if asked && progress && !flows.sheetOpen && !working}
	<div class="mcf-bar-wrap">
		<div class="mcf-bar" role="status">
			<span class="mcf-bar-label">
				{remaining === 1 ? m.phone_clarify_waiting_one() : m.phone_clarify_waiting({ count: String(remaining) })}
			</span>
			<button
				bind:this={answerButton}
				type="button"
				class="mcf-bar-btn"
				onclick={() => (flows.sheetOpen = true)}
			>
				{m.phone_clarify_answer()}
			</button>
		</div>
	</div>
{:else if planned && !flows.notice && !working}
	{@const plan = planned.seen}
	<div class="mcf-bar-wrap">
		<div class="mcf-bar" role="status">
			<span class="mcf-bar-label">
				{plan.version > 1 ? m.phone_plan_ready_version({ version: String(plan.version) }) : m.phone_plan_ready()}
			</span>
			<button
				type="button"
				class="mcf-bar-btn"
				onclick={() => (flows.runOpen = true)}
			>
				{m.phone_plan_review_run()}
			</button>
		</div>
	</div>
{/if}

{#if asked && progress}
	<Dialog
		open={flows.sheetOpen}
		title={reviewing ? m.clarify_review_title() : m.phone_clarify_eyebrow()}
		subtitle={reviewing
			? m.phone_clarify_review_sub()
			: m.phone_clarify_progress({ chat, n: String(progress.step + 1), total: String(total) })}
		onclose={() => {
			if (flows.sheetOpen) void parked();
		}}
	>
		<div bind:this={clarifyBody} class="mcf-body">
			{#if reviewing}
				<div class="mcf-review-list">
					{#each questions as one, index (index)}
						{@const text = answerText(one, progress.answers[index] ?? null)}
						<button
							type="button"
							aria-label={m.phone_clarify_change({ topic: one.title, answer: text || m.phone_clarify_skipped() })}
							class="mcf-review-row"
							onclick={() => void goStep(index)}
						>
							<span class="mcf-review-copy">
								<span class="mcf-review-q">{one.title}</span>
								<span class="mcf-review-a">{text || m.phone_clarify_skipped()}</span>
							</span>
							{#if progress.skipped[index] && text}
								<Badge tone="neutral">{m.clarify_default()}</Badge>
							{/if}
							<span class="mcf-review-ic"><Icon icon={Pencil} size={15} /></span>
						</button>
					{/each}
				</div>
				{#each questions as one, index (index)}
					{@const text = answerText(one, progress.answers[index] ?? null)}
					{#if progress.skipped[index] && text}
						<p class="mcf-default-note">
							<span class="mcf-note-ic"><Icon icon={Info} size={13} /></span>
							<span>{m.phone_clarify_default_note({ topic: one.topic.toLowerCase(), answer: text })}</span>
						</p>
					{/if}
				{/each}
				<div class="mcf-actions">
					<Button variant="secondary" onclick={() => void goStep(total - 1)}>
						{m.action_back()}
					</Button>
					<Button variant="primary" onclick={finish}>
						{m.clarify_make_plan()}
					</Button>
				</div>
			{:else if question}
				<div
					role="progressbar"
					aria-label={m.mobile_progress({ current: String(progress.step + 1), total: String(total) })}
					aria-valuemin={1}
					aria-valuemax={total}
					aria-valuenow={progress.step + 1}
					class="mcf-progress"
				>
					{#each { length: total } as _, index (index)}
						<span
							data-segment
							class="mcf-seg"
							data-state={index < progress.step ? 'done' : index === progress.step ? 'now' : 'todo'}
						></span>
					{/each}
				</div>

				<div class="mcf-qhead">
					<h3 id="{id}-question" class="mcf-qtitle">{question.title}</h3>
					{#if question.helper}
						<p class="mcf-qhelper">{question.helper}</p>
					{/if}
				</div>

				{#if question.multiple}
					<div role="group" aria-labelledby="{id}-question" class="mcf-options">
						{#each question.options as option, index (index)}
							{@const checked = Boolean(answer && 'choices' in answer && answer.choices.includes(index))}
							<label class="mcf-opt" data-checked={checked ? 'true' : undefined}>
								<span class="mcf-opt-num" aria-hidden="true">{index + 1}</span>
								<span class="mcf-opt-copy">
									<span class="mcf-opt-title">{option.title}</span>
									{#if option.detail}<span class="mcf-opt-detail">{option.detail}</span>{/if}
									{#if option.recommended}
										<span class="mcf-opt-badge"><Badge tone="accent">{m.choice_recommended()}</Badge></span>
									{/if}
								</span>
								<input type="checkbox" {checked} onchange={() => toggleChoice(index)} class="sr-only" />
								<span class="mcf-check" data-checked={checked ? 'true' : undefined} aria-hidden="true">
									{#if checked}<Icon icon={Check} size={12} />{/if}
								</span>
							</label>
						{/each}
					</div>
				{:else}
					{#if !typing}
						{#key progress.step}
							<div role="radiogroup" aria-labelledby="{id}-question" class="mcf-options">
								{#each question.options as option, index (index)}
									{@const checked = Boolean(answer && 'choice' in answer && answer.choice === index)}
									<label class="mcf-opt" data-checked={checked ? 'true' : undefined}>
										<span class="mcf-opt-num" aria-hidden="true">{index + 1}</span>
										<span class="mcf-opt-copy">
											<span class="mcf-opt-title">{option.title}</span>
											{#if option.detail}<span class="mcf-opt-detail">{option.detail}</span>{/if}
											{#if option.recommended}
												<span class="mcf-opt-badge"><Badge tone="accent">{m.choice_recommended()}</Badge></span>
											{/if}
										</span>
										<input
											type="radio"
											name="{id}-q{progress.step}"
											{checked}
											onchange={() => setAnswer({ choice: index })}
											class="sr-only"
										/>
										<span class="mcf-radio" data-checked={checked ? 'true' : undefined} aria-hidden="true"></span>
									</label>
								{/each}
							</div>
						{/key}
					{/if}

					{#if typing}
						<label class="mcf-other-box">
							<span class="mcf-opt-num" aria-hidden="true">{question.options.length + 1}</span>
							<span class="sr-only">{m.phone_clarify_own_answer()}</span>
							<input
								type="text"
								value={otherText}
								placeholder={m.phone_clarify_other()}
								oninput={(event) => setAnswer({ other: event.currentTarget.value })}
								onkeydown={(event) => event.key === 'Enter' && (event.preventDefault(), nextStep())}
								class="mcf-other-input outline-none"
							/>
						</label>
						<button type="button" class="mcf-suggest-btn" onclick={() => void showSuggestions()}>
							<Icon icon={List} size={13} />
							<span>{m.phone_clarify_show_suggestions({ count: String(question.options.length) })}</span>
						</button>
					{:else}
						<button type="button" class="mcf-opt mcf-opt-muted" onclick={() => void openOther()}>
							<span class="mcf-opt-num" aria-hidden="true">{question.options.length + 1}</span>
							<span class="mcf-opt-copy"><span class="mcf-opt-title">{m.phone_clarify_other()}</span></span>
						</button>
					{/if}
				{/if}

				<div class="mcf-actions">
					{#if typing}
						<Button variant="secondary" onclick={() => void showSuggestions()}>
							{m.action_back()}
						</Button>
					{:else if question.multiple && progress.step > 0}
						<Button variant="secondary" onclick={() => void goStep(progress.step - 1)}>
							{m.action_back()}
						</Button>
					{:else}
						<Button variant="secondary" onclick={skipStep}>
							{m.action_skip()}
						</Button>
					{/if}

					{#if question.multiple}
						<Button variant="primary" disabled={ticked === 0} onclick={nextStep}>
							<Icon icon={ListChecks} size={15} />
							<span>{m.phone_clarify_review_count({ count: String(ticked) })}</span>
						</Button>
					{:else}
						<Button variant="primary" disabled={!isAnswered(answer)} onclick={nextStep}>
							<span>{m.clarify_next()}</span>
							<Icon icon={ArrowRight} size={15} />
						</Button>
					{/if}
				</div>
			{/if}
		</div>
	</Dialog>
{/if}

{#if planned}
	<Dialog
		open={flows.runOpen}
		title={m.phone_run_title()}
		subtitle={m.phone_plan_steps_owners({ count: String(planned.seen.steps), owners: ownerList(planned.seen.owners) })}
		onclose={() => (flows.runOpen = false)}
	>
		<div class="mcf-body">
			<div bind:this={runGroup} role="radiogroup" aria-label={m.phone_run_title()} class="mcf-options">
				{#each RUN as option, index (index)}
					{@const checked = runChosen === index}
					<label class="mcf-opt" data-checked={checked ? 'true' : undefined}>
						<span class="mcf-opt-num" aria-hidden="true">{index + 1}</span>
						<span class="mcf-opt-copy">
							<span class="mcf-opt-title">{option.title}</span>
							{#if option.detail}<span class="mcf-opt-detail">{option.detail}</span>{/if}
							{#if option.recommended}
								<span class="mcf-opt-badge"><Badge tone="accent">{m.choice_recommended()}</Badge></span>
							{/if}
						</span>
						<input
							type="radio"
							name="{id}-run"
							{checked}
							onchange={() => (runChosen = index)}
							class="sr-only"
						/>
						<span class="mcf-radio" data-checked={checked ? 'true' : undefined} aria-hidden="true"></span>
					</label>
				{/each}
			</div>
			<div class="mcf-actions">
				<Button variant="secondary" onclick={() => (flows.runOpen = false)}>
					{m.phone_run_not_now()}
				</Button>
				<Button variant="primary" onclick={() => runPlan(runChosen)}>
					<Icon icon={Play} size={14} />
					<span>{m.phone_run_run()}</span>
				</Button>
			</div>
		</div>
	</Dialog>
{/if}

<style>
	.mcf-bar-wrap {
		padding: 0 12px 6px;
	}

	.mcf-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 8px 10px 8px 14px;
		border-radius: 16px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 34%, var(--nv-border));
		background: color-mix(in oklab, var(--nv-surface) 92%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		box-shadow: var(--nv-shadow-sm);
	}

	.mcf-bar-label {
		min-width: 0;
		flex: 1;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcf-bar-btn {
		flex-shrink: 0;
		min-height: 34px;
		padding: 0 14px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, opacity var(--nv-dur-fast) ease;
	}

	.mcf-bar-btn:active {
		transform: scale(0.95);
	}

	.mcf-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mcf-progress {
		display: flex;
		width: 100%;
		gap: 6px;
	}

	.mcf-seg {
		height: 4px;
		flex: 1;
		border-radius: 999px;
		background: var(--nv-border-strong);
	}

	.mcf-seg[data-state='done'] {
		background: var(--nv-accent);
	}

	.mcf-seg[data-state='now'] {
		background: var(--nv-text);
	}

	.mcf-qhead {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.mcf-qtitle {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.mcf-qhelper {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.mcf-options {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mcf-opt {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.mcf-opt[data-checked='true'] {
		border-color: var(--nv-accent);
		background: color-mix(in oklab, var(--nv-accent) 9%, var(--nv-surface));
	}

	.mcf-opt-muted {
		color: var(--nv-text-3);
	}

	.mcf-opt-num {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		font-family: var(--nv-font-mono);
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.mcf-opt-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mcf-opt-title {
		font-size: 14.5px;
		font-weight: 500;
		line-height: 1.35;
		color: inherit;
	}

	.mcf-opt-detail {
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.mcf-opt-badge {
		margin-top: 2px;
		align-self: flex-start;
	}

	.mcf-radio {
		width: 20px;
		height: 20px;
		border-radius: 999px;
		border: 2px solid var(--nv-border-strong);
		flex-shrink: 0;
		position: relative;
	}

	.mcf-radio[data-checked='true'] {
		border-color: var(--nv-accent);
	}

	.mcf-radio[data-checked='true']::after {
		content: '';
		position: absolute;
		inset: 3px;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.mcf-check {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 6px;
		border: 1.5px solid var(--nv-border-strong);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.mcf-check[data-checked='true'] {
		border-color: var(--nv-text);
		background: var(--nv-text);
		color: var(--nv-bg);
	}

	.mcf-other-box {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border-radius: 14px;
		border: 1.5px solid var(--nv-accent);
		background: color-mix(in oklab, var(--nv-accent) 8%, var(--nv-surface));
	}

	.mcf-other-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 16px;
	}

	.mcf-other-input::placeholder {
		color: var(--nv-text-3);
	}

	.mcf-suggest-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		align-self: flex-start;
		min-height: 38px;
		padding: 0 6px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.mcf-review-list {
		display: flex;
		flex-direction: column;
	}

	.mcf-review-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 12px 4px;
		border: 0;
		border-bottom: 1px solid var(--nv-border);
		background: transparent;
		text-align: left;
		cursor: pointer;
	}

	.mcf-review-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mcf-review-q {
		font-size: 12px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcf-review-a {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.mcf-review-ic {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.mcf-default-note {
		margin: 0;
		display: flex;
		align-items: flex-start;
		gap: 8px;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.mcf-note-ic {
		display: inline-flex;
		padding-top: 2px;
		flex-shrink: 0;
	}

	.mcf-actions {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		padding-top: 4px;
	}

	.mcf-actions :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}
</style>
