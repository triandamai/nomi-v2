<script lang="ts">
	import { ArrowRight, Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Button from '../primitives/Button.svelte';
	import Input from '../primitives/Input.svelte';

	type Props = {
		workspaceName?: string;
		selectedGoal?: string;
		step?: 1 | 2 | 3;
		oncomplete?: (payload: { workspaceName: string; goal: string }) => void;
	};

	let {
		workspaceName = $bindable('Warung Kopi Bu Siti'),
		selectedGoal = $bindable('umkm'),
		step = $bindable<1 | 2 | 3>(1),
		oncomplete,
	}: Props = $props();

	let nameErr = $state('');

	const GOALS = [
		{ id: 'umkm', label: 'Run a business', sub: 'Kasir, QRIS, stok, rekap BCA', agent: 'dana' as CrewId },
		{ id: 'builder', label: 'Ship web apps', sub: 'Full-stack SvelteKit + Postgres', agent: 'koda' as CrewId },
		{ id: 'creative', label: 'Decks & brand', sub: 'Pitch deck, menu, visual kit', agent: 'sora' as CrewId },
	];

	const CREW: { id: CrewId; name: string; role: string }[] = [
		{ id: 'nomi', name: 'Nomi', role: 'Lead' },
		{ id: 'koda', name: 'Koda', role: 'Builder' },
		{ id: 'dana', name: 'Dana', role: 'Finance' },
		{ id: 'sora', name: 'Sora', role: 'Visual' },
		{ id: 'kala', name: 'Kala', role: 'Schedule' },
		{ id: 'rena', name: 'Rena', role: 'Research' },
	];

	function next() {
		if (step === 1) {
			if (!workspaceName.trim()) {
				nameErr = 'Name your workspace';
				return;
			}
			nameErr = '';
			step = 2;
		} else if (step === 2) {
			step = 3;
		} else {
			oncomplete?.({ workspaceName: workspaceName.trim(), goal: selectedGoal });
		}
	}
</script>

<div class="ob-card">
	<div class="ob-steps" role="list" aria-label="Setup progress">
		{#each [1, 2, 3] as idx (idx)}
			<button
				type="button"
				class="ob-step"
				data-active={step === idx}
				data-done={step > idx}
				onclick={() => (step = idx as 1 | 2 | 3)}
			>
				<span class="ob-num">
					{#if step > idx}<Icon icon={Check} size={12} />{:else}{idx}{/if}
				</span>
				<span>{idx === 1 ? 'Workspace' : idx === 2 ? 'Focus' : 'Crew'}</span>
			</button>
		{/each}
	</div>

	{#if step === 1}
		<div class="ob-body">
			<Mascot agent="nomi" size={32} live mood="happy" />
			<h3>Name your workspace</h3>
			<Input
				label="Workspace name"
				placeholder="e.g. Warung Kopi Bu Siti"
				bind:value={workspaceName}
				error={nameErr}
			/>
		</div>
	{:else if step === 2}
		<div class="ob-body">
			<h3>What will you build first?</h3>
			<div class="ob-goals" role="radiogroup" aria-label="Primary goal">
				{#each GOALS as item (item.id)}
					<button
						type="button"
						role="radio"
						aria-checked={selectedGoal === item.id}
						class="ob-goal"
						data-active={selectedGoal === item.id}
						onclick={() => (selectedGoal = item.id)}
					>
						<Mascot agent={item.agent} size={20} live={false} />
						<span class="ob-goal-copy">
							<span class="ob-goal-title">{item.label}</span>
							<span class="ob-goal-sub">{item.sub}</span>
						</span>
					</button>
				{/each}
			</div>
		</div>
	{:else}
		<div class="ob-body">
			<h3>Your crew is ready</h3>
			<div class="ob-crew-grid">
				{#each CREW as member (member.id)}
					<div class="ob-crew-tile">
						<Mascot agent={member.id} size={32} live={false} />
						<span class="ob-crew-name">{member.name}</span>
						<span class="ob-crew-role">{member.role}</span>
					</div>
				{/each}
			</div>
		</div>
	{/if}

	<div class="ob-foot">
		{#if step > 1}
			<Button variant="ghost" onclick={() => (step = (step - 1) as 1 | 2 | 3)}>
				<span>Back</span>
			</Button>
		{:else}
			<span></span>
		{/if}
		<Button variant="primary" onclick={next}>
			<span>{step === 3 ? 'Enter workspace' : 'Continue'}</span>
			<Icon icon={ArrowRight} size={14} />
		</Button>
	</div>
</div>

<style>
	.ob-card {
		display: flex;
		width: 100%;
		max-width: 520px;
		flex-direction: column;
		gap: 20px;
		padding: 20px;
		border-radius: 16px;
		border: 1px solid transparent;
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
		container-type: inline-size;
	}

	.ob-steps {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 6px;
	}

	.ob-step {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 32px;
		padding: 0 8px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.ob-step[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 600;
	}

	.ob-step[data-done='true'] {
		color: var(--nv-accent-text);
	}

	.ob-num {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.ob-step[data-done='true'] .ob-num {
		background: var(--nv-accent-soft);
	}

	.ob-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ob-body h3 {
		margin: 0;
		font-size: 17px;
		font-weight: 600;
		letter-spacing: -0.02em;
	}

	.ob-goals {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ob-goal {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		padding: 12px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.ob-goal[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
	}

	.ob-goal-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ob-goal-title {
		font-size: 13.5px;
		font-weight: 600;
	}

	.ob-goal-sub {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.ob-crew-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
	}

	.ob-crew-tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 5px;
		padding: 12px 8px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ob-crew-name {
		font-size: 13px;
		font-weight: 600;
	}

	.ob-crew-role {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.ob-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	@container (max-width: 380px) {
		.ob-crew-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
