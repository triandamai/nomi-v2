<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { Member } from './work';

	let { members, oncrew }: { members: Member[]; oncrew: (agent: string) => void } = $props();

	const FIRST = ['waiting', 'running', 'on', 'paused'];
	const byNeed = $derived(members.toSorted((a, b) => FIRST.indexOf(a.status.state) - FIRST.indexOf(b.status.state)));
</script>

<ul class="crew" aria-label={m.schedule_crew()}>
	{#each byNeed as member (member.agent)}
		<li>
			<button type="button" data-state={member.status.state} aria-label={m.crew_open({ name: member.name })} onclick={() => oncrew(member.agent)}>
				<Mascot agent={member.mascot} size={32} live mood={member.status.state === 'running' ? 'thinking' : 'idle'} />
				<span class="copy">
					<span class="name">{member.name}</span>
					<span class="status">{member.status.text}</span>
				</span>
			</button>
		</li>
	{/each}
</ul>

<style>
	.crew {
		display: grid;
		grid-auto-columns: minmax(168px, 1fr);
		grid-auto-flow: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		overflow-x: auto;
		overscroll-behavior-x: contain;
		list-style: none;
		scroll-snap-type: x proximity;
		scrollbar-width: none;
	}

	.crew::-webkit-scrollbar {
		display: none;
	}

	li {
		scroll-snap-align: start;
	}

	button {
		display: flex;
		width: 100%;
		height: 100%;
		min-height: 64px;
		align-items: center;
		gap: 10px;
		padding: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		font-family: var(--nv-font-sans);
		text-align: start;
		cursor: pointer;
		transition: border-color var(--nv-dur-fast) ease;
	}

	button[data-state='waiting'] {
		border-color: transparent;
		background: var(--nv-warn-soft);
	}

	button[data-state='running'] {
		border-color: transparent;
		background: var(--nv-accent-soft);
	}

	.copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.name {
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		line-height: 20px;
		color: var(--nv-text);
	}

	.status {
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	[data-state='waiting'] .status {
		color: var(--nv-warn);
	}

	[data-state='running'] .status {
		color: var(--nv-accent-text);
	}

	@media (hover: hover) and (pointer: fine) {
		button:hover {
			border-color: var(--nv-border-strong);
		}
	}
</style>
