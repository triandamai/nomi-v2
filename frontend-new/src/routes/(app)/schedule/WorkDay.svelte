<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import WorkEntry from '$lib/ui/blocks/WorkEntry.svelte';
	import type { BoardProps } from './work';

	type Props = Omit<BoardProps, 'language'> & { day: string; title?: string };

	let { members, day, today, title, opened, onopen }: Props = $props();

	const work = $derived(members.flatMap((member) => member.days.get(day) ?? []).sort((a, b) => Date.parse(a.entry.at) - Date.parse(b.entry.at)));
</script>

<section class="day" aria-label={title}>
	{#if title}<h2>{title}</h2>{/if}
	{#if work.length}
		<ul>
			{#each work as one (one.key)}
				<li><WorkEntry roomy name={one.name} time={one.time} state={one.state} status={one.status} agent={one.agent} label={one.label} selected={opened === one.id} onOpen={() => onopen(one)} /></li>
			{/each}
		</ul>
	{:else}
		<p>{day < today ? m.schedule_nothing_ran() : m.schedule_nothing()}</p>
	{/if}
</section>

<style>
	.day {
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	h2 {
		margin: 0;
		padding: 14px 16px 6px;
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	ul {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 4px;
		list-style: none;
	}

	p {
		margin: 0;
		padding: 20px 16px 24px;
		font-size: 14px;
		color: var(--nv-text-3);
	}

	h2 + p {
		padding-top: 6px;
	}
</style>
