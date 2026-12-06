<script lang="ts">
	import { untrack } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { checklist } from '$lib/adapters/blocks';
	import { crewIdOf, stepOwner } from '$lib/adapters/chat';
	import { addedSteps } from '$lib/adapters/phoneChat';
	import type { CrewId } from '$lib/ds/agents/crew';
	import PlanApproval from '$lib/ds/chat/PlanApproval.svelte';
	import PlanCard from '$lib/ds/chat/PlanCard.svelte';
	import PhoneDraftPlan from '$lib/ds/thread/PhoneDraftPlan.svelte';
	import TurnNote from '$lib/ds/thread/TurnNote.svelte';
	import { CircleAlert } from '@lucide/svelte';
	import { callJson } from './client';
	import type { PhoneFlows } from './phoneFlows.svelte';

	// A plan a crew member made in this chat (Flow / Chat — Plan → approve → act, HU6nc): its steps
	// from the newest version's checklist, each done or waiting, read from the chat's agent-plans.
	// While the crew is at work, Stop sends "stop", as the backend expects.
	// On a phone (Flow / Mobile Chat — Clarify → plan, steps 6 and 9; Plan → approve → act, step 1)
	// a plan nothing runs yet is the draft card: DRAFT, or V{n} with the steps the revision added
	// marked "+", each step owned by the crew member who made the plan (the backend doesn't assign
	// steps). The flows hear how it stands, so the run bar shows while it's proposed.
	type Props = {
		api: string;
		agentSessionId: string;
		planId: string;
		title: string;
		agent: CrewId;
		name: string;
		working: boolean;
		onstop: () => void;
		onsend: (text: string) => void;
		phone?: boolean;
		flows?: PhoneFlows;
		messageId?: string;
	};
	let { api, agentSessionId, planId, title, agent, name, working, onstop, onsend, phone = false, flows, messageId }: Props = $props();

	type Plan = { id: string; title: string; version: number; content: string | null; state: string };
	let plan = $state<Plan | null>(null);
	let previous = $state<Plan | null>(null);
	let failed = $state(false);
	let ran = $state(false);
	let starting = $state(false);
	let runFailed = $state(false);

	$effect(() => {
		const url = `${api}/agent-plans/${agentSessionId}`;
		void callJson<{ plans: Plan[] }>(url).then((result) => {
			if (!result.ok) return void (failed = true);
			const plans = result.data.plans ?? [];
			plan = plans.at(-1) ?? plans.find((one) => one.id === planId) ?? null;
			previous = plans.length > 1 ? plans[plans.length - 2] : null;
		});
	});

	const steps = $derived(
		checklist(plan?.content).map((step) => ({ label: step.text, state: step.done ? ('done' as const) : ('waiting' as const), owner: { agent: phone ? crewIdOf(name) : agent, name } })),
	);
	const waiting = $derived(plan !== null && (plan.state === 'proposed' || plan.state === 'updated'));
	const draft = $derived(phone && waiting);
	const asking = $derived(!phone && waiting && !ran && !working && !(messageId && flows?.ran[messageId]));
	const runOptions = $derived([
		{ title: m.phone_run_option_run(), recommended: true },
		{ title: m.phone_run_option_research(), detail: m.phone_run_option_research_detail() },
	]);

	async function run(choice: { choice: number } | { keepPlanning: string }) {
		if ('keepPlanning' in choice) return void (choice.keepPlanning && onsend(choice.keepPlanning));
		if (starting) return;
		starting = true;
		runFailed = false;
		const result = await callJson(`${api}/agent-plans/${agentSessionId}/run`, { method: 'POST', body: { mode: choice.choice === 1 ? 'research' : 'run' } });
		starting = false;
		if (!result.ok) return void (runFailed = true);
		ran = true;
		if (flows && messageId) flows.ran = { ...flows.ran, [messageId]: true };
	}
	const added = $derived(addedSteps(previous ? checklist(previous.content).map((step) => step.text) : null, steps.map((step) => step.label)));

	$effect(() => {
		if (!phone || !flows || !messageId || !plan) return;
		const seen = { version: plan.version, state: plan.state, steps: steps.length, owners: [name] };
		untrack(() => (flows.plans = { ...flows.plans, [messageId]: seen }));
	});
</script>

{#if failed}
	<TurnNote icon={CircleAlert} tone="danger" text={m.plan_load_failed()} />
{:else if draft && steps.length > 0}
	<PhoneDraftPlan
		title={plan?.title ?? title}
		version={plan?.version}
		intro={m.phone_plan_intro()}
		steps={steps.map((step, index) => {
			const owner = stepOwner(step.label, name);
			return { label: owner.label, owner: { agent: owner.agent, name: owner.name }, added: added[index] };
		})}
	/>
{:else if steps.length > 0}
	<PlanCard subject={plan?.title ?? title} {steps} onstop={working && plan?.state === 'active' ? onstop : undefined} />
	{#if asking}
		<PlanApproval options={runOptions} who={name} onrun={(choice) => void run(choice)} />
		{#if runFailed}<TurnNote icon={CircleAlert} tone="danger" text={m.plan_run_failed()} />{/if}
	{/if}
{/if}
