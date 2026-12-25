<script lang="ts">
	import { untrack } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { aboutQuestions, type AboutKey, type AboutSaved, type PlanLeft } from '$lib/onboarding/about';
	import type { OnboardingAnswers } from '$lib/onboarding/answers';
	import { m } from '$lib/paraglide/messages';
	import QuestionPanel from '$lib/ui/blocks/QuestionPanel.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Props = {
		known: OnboardingAnswers;
		save: (answers: Partial<Record<AboutKey, string>>) => Promise<AboutSaved>;
		onclose: () => void;
	};
	let { known, save, onclose }: Props = $props();

	const questions = untrack(() => aboutQuestions(known));
	let step = $state(0);
	let answers = $state<Partial<Record<AboutKey, string>>>({});
	let phase = $state<'offer' | 'asking' | 'saving' | 'failed' | 'plan'>('offer');
	let plan = $state<PlanLeft | null>(null);
	const question = $derived(questions[step]);
	const picked = $derived(question.options.filter((option) => option.value === answers[question.key]).map((option) => option.title));

	async function keep() {
		phase = 'saving';
		const saved = await save($state.snapshot(answers));
		if (!saved) return void (phase = 'failed');
		if (!saved.plan) return onclose();
		plan = saved.plan;
		phase = 'plan';
	}

	function pick(title: string) {
		const value = question.options.find((option) => option.title === title)?.value;
		if (phase !== 'asking' || !value) return;
		answers[question.key] = value;
		if (step + 1 < questions.length) step += 1;
		else void keep();
	}
</script>

{#if phase === 'offer'}
	<div class="ay-line">
		<span>{questions.length === 1 ? m.about_offer_one() : m.about_offer({ count: questions.length })}</span>
		<span class="ay-acts">
			<Button variant="secondary" size="sm" onclick={() => (phase = 'asking')}>{m.about_answer()}</Button>
			<Button variant="ghost" size="sm" onclick={() => void keep()}>{m.about_later()}</Button>
		</span>
	</div>
{:else if phase === 'plan' && plan}
	<div class="ay-line" role="status">
		<span>{plan.left === null ? m.about_plan_only({ plan: plan.name }) : m.about_plan({ plan: plan.name, left: String(plan.left) })}</span>
		<span class="ay-acts">
			<Button variant="secondary" size="sm" href="/settings/plan">{m.about_plans_open()}</Button>
			<Button variant="ghost" size="sm" iconOnly ariaLabel={m.action_close()} onclick={onclose}><Icon icon={X} size={14} /></Button>
		</span>
	</div>
{:else if phase === 'failed'}
	<div class="ay-line" role="alert">
		<span>{m.about_failed()}</span>
		<span class="ay-acts"><Button variant="secondary" size="sm" onclick={() => void keep()}>{m.home_retry()}</Button></span>
	</div>
{:else}
	<div class="ay-card" aria-busy={phase === 'saving'}>
		<QuestionPanel
			question={{ title: question.title, options: question.options }}
			{step}
			total={questions.length}
			{picked}
			who={{ agent: 'nomi' }}
			later={m.about_later()}
			onpick={pick}
			onback={() => (step -= 1)}
			onclose={() => void keep()}
		/>
	</div>
{/if}

<style>
	.ay-card {
		--qp-room: none;
		padding: 12px 16px 16px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		transition: opacity var(--nv-dur-fast) ease;
	}

	.ay-card[aria-busy='true'] {
		opacity: 0.6;
		pointer-events: none;
	}

	.ay-line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
		color: var(--nv-text-2);
		font-size: 14px;
		line-height: 1.5;
	}

	.ay-acts {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	@media (max-width: 640px), (pointer: coarse) {
		.ay-line :global(:is(a, button)) {
			min-width: 44px;
			min-height: 44px;
		}
	}
</style>
