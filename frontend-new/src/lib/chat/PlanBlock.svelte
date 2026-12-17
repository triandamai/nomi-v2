<script lang="ts">
	import { untrack } from 'svelte';
	import { m } from '$lib/paraglide/messages';
	import { checklist } from '$lib/adapters/blocks';
	import { crewIdOf, stepOwner } from '$lib/adapters/chat';
	import { addedSteps } from '$lib/adapters/phoneChat';
	import type { CrewId } from '$lib/ds/agents/crew';
	import PlanRunCard from '$lib/ui/blocks/PlanRunCard.svelte';
	import RunStateCard from '$lib/ui/blocks/RunStateCard.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import { callJson } from './client';
	import type { PhoneFlows } from './phoneFlows.svelte';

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
	let editing = $state(false);
	let changeText = $state('');

	$effect(() => {
		const url = `${api}/agent-plans/${agentSessionId}`;
		void callJson<{ plans: Plan[] }>(url).then((result) => {
			if (!result.ok) return void (failed = true);
			const plans = result.data.plans ?? [];
			plan = plans.at(-1) ?? plans.find((one) => one.id === planId) ?? null;
			previous = plans.length > 1 ? plans[plans.length - 2] : null;
		});
	});

	const rawSteps = $derived(
		checklist(plan?.content).map((step) => {
			const owner = stepOwner(step.text, name);
			return {
				label: owner.label,
				state: step.done ? ('done' as const) : ('waiting' as const),
				owner: { agent: phone ? crewIdOf(owner.name) : (owner.agent ?? agent), name: owner.name },
			};
		}),
	);
	const added = $derived(addedSteps(previous ? checklist(previous.content).map((step) => step.text) : null, rawSteps.map((step) => step.label)));
	const steps = $derived(rawSteps.map((step, index) => ({ ...step, added: Boolean(added[index]) })));

	const waiting = $derived(plan !== null && (plan.state === 'proposed' || plan.state === 'updated'));
	const alreadyRan = $derived(ran || Boolean(messageId && flows?.ran[messageId]));
	const cardState = $derived<'proposed' | 'active' | 'done' | 'stopped'>(
		plan?.state === 'done' || plan?.state === 'completed'
			? 'done'
			: plan?.state === 'stopped' || plan?.state === 'cancelled'
				? 'stopped'
				: waiting && !alreadyRan && !working
					? 'proposed'
					: 'active',
	);

	async function runMode(mode: 'run' | 'research') {
		if (starting) return;
		starting = true;
		runFailed = false;
		const result = await callJson(`${api}/agent-plans/${agentSessionId}/run`, { method: 'POST', body: { mode } });
		starting = false;
		if (!result.ok) return void (runFailed = true);
		ran = true;
		editing = false;
		if (flows && messageId) flows.ran = { ...flows.ran, [messageId]: true };
	}

	function submitChanges(event: SubmitEvent) {
		event.preventDefault();
		const text = changeText.trim();
		if (!text) return;
		editing = false;
		changeText = '';
		onsend(text);
	}

	$effect(() => {
		if (!phone || !flows || !messageId || !plan) return;
		const seen = { version: plan.version, state: plan.state, steps: steps.length, owners: [name] };
		untrack(() => (flows.plans = { ...flows.plans, [messageId]: seen }));
	});
</script>

{#if failed}
	<RunStateCard kind="failed" title={m.plan_load_failed()} />
{:else if steps.length > 0}
	<div class="pb-wrap">
		<PlanRunCard
			title={plan?.title ?? title}
			version={plan?.version ?? 1}
			state={cardState}
			{steps}
			presentation={phone ? 'sheet' : 'inline'}
			busy={starting}
			onRun={(mode) => void runMode(mode)}
			onKeepPlanning={() => (editing = !editing)}
			onStop={working && cardState === 'active' ? onstop : undefined}
		/>
		{#if editing && cardState === 'proposed'}
			<form class="pb-edit" onsubmit={submitChanges}>
				<Input
					bind:value={changeText}
					label="Plan changes"
					placeholder="Tell the crew what to change in this plan…"
				/>
				<div class="pb-edit-actions">
					<Button variant="secondary" size="sm" onclick={() => (editing = false)}>Cancel</Button>
					<Button type="submit" variant="primary" size="sm" disabled={!changeText.trim()}>Send changes</Button>
				</div>
			</form>
		{/if}
		{#if runFailed}
			<RunStateCard kind="failed" title={m.plan_run_failed()} />
		{/if}
	</div>
{/if}

<style>
	.pb-wrap {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 8px;
	}

	.pb-edit {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pb-edit-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}
</style>
