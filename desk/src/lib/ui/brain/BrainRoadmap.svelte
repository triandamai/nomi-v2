<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import { OPEN_BACKLOG, SHIPPED_MILESTONES } from '$lib/domain/brain';
	import type { Item, Member } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';

	let { members, items }: { members: Member[]; items: Item[] } = $props();

	const activeMembers = $derived(members.filter((m) => m.active));
	const openItems = $derived(items.filter((i) => i.status !== 'done'));
	const doneCount = $derived(items.filter((i) => i.status === 'done').length);

	const STATUS_TONE: Record<Item['status'], Tone> = {
		doing: 'go',
		blocked: 'stop',
		todo: 'muted',
		done: 'info',
	};

	const BACKLOG_TONE: Record<'open' | 'blocked' | 'in-progress', Tone> = {
		open: 'muted',
		blocked: 'stop',
		'in-progress': 'go',
	};
</script>

<div class="flex flex-col gap-8">
	<Section title="Team directory" sub="Live from Desk Team · {activeMembers.length} active">
		{#snippet action()}
			<a href="/team" class="inline-flex items-center gap-1 text-caption text-text-2 hover:text-text">Manage on Team <ArrowUpRight size={13} strokeWidth={1.5} /></a>
		{/snippet}
		<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
			{#each activeMembers as m (m.id)}
				<div class="flex items-center justify-between gap-3 rounded-md border border-border bg-surface p-3.5">
					<div class="min-w-0">
						<Person name={m.name} />
						<div class="mt-1 truncate font-mono text-label text-text-3">{m.email ?? 'Invite pending'}</div>
					</div>
					<Pill tone={m.isFounder ? 'info' : 'muted'} label={m.isFounder ? 'Founder' : 'Team'} />
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Live launch & GTM plan" sub="{openItems.length} open · {doneCount} done · synced with Plan">
		{#snippet action()}
			<a href="/plan" class="inline-flex items-center gap-1 text-caption text-text-2 hover:text-text">Open Plan <ArrowUpRight size={13} strokeWidth={1.5} /></a>
		{/snippet}
		{#if openItems.length}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each openItems as item (item.id)}
					<div class="flex flex-wrap items-start justify-between gap-3 border-t border-border p-3.5 first:border-t-0">
						<div class="min-w-0 flex-1">
							<div class="flex flex-wrap items-center gap-2">
								<Pill tone={STATUS_TONE[item.status]} label={item.status} />
								<span class="font-mono text-label text-text-3 uppercase">{item.area}</span>
								<span class="text-ui font-medium text-text">{item.title}</span>
							</div>
							{#if item.notes}<p class="mt-1 text-caption text-text-2">{item.notes}</p>{/if}
						</div>
						<div class="flex shrink-0 items-center gap-2 text-caption text-text-3">
							<span>{item.owner}</span>
							{#if item.due}<span class="font-mono text-label">{item.due}</span>{/if}
						</div>
					</div>
				{/each}
			</div>
		{:else}
			<div class="rounded-md border border-dashed border-border-strong px-6 py-5 text-center text-ui text-text-2">
				All launch plan items are marked done.
			</div>
		{/if}
	</Section>

	<Section title="Verified recent engineering ships" sub="Merged on origin/main through v0.1.36">
		<div class="overflow-hidden rounded-md border border-border bg-surface">
			{#each SHIPPED_MILESTONES as m (m.version)}
				<div class="flex flex-wrap items-start gap-3 border-t border-border p-3.5 first:border-t-0">
					<span class="w-18 shrink-0 font-mono text-caption font-medium text-accent">{m.version}</span>
					<div class="min-w-0 flex-1">
						<div class="flex flex-wrap items-baseline justify-between gap-2">
							<h3 class="text-ui font-medium text-text">{m.title}</h3>
							<span class="font-mono text-label text-text-3">{m.date}</span>
						</div>
						<p class="mt-1 text-caption leading-normal text-text-2">{m.detail}</p>
					</div>
				</div>
			{/each}
		</div>
	</Section>

	<Section title="Verified open engineering backlog" sub="Tracked in repository specs, BACKEND_TODO, and UX proposals">
		<div class="overflow-hidden rounded-md border border-border bg-surface">
			{#each OPEN_BACKLOG as b (b.title)}
				<div class="border-t border-border p-3.5 first:border-t-0">
					<div class="flex flex-wrap items-center gap-2">
						<Pill tone={BACKLOG_TONE[b.status]} label={b.status} />
						<span class="font-mono text-label text-text-3">{b.area}</span>
						<span class="text-ui font-medium text-text">{b.title}</span>
					</div>
					<p class="mt-1 text-caption leading-normal text-text-2">{b.detail}</p>
					<div class="mt-1 font-mono text-label text-text-3">{b.source}</div>
				</div>
			{/each}
		</div>
	</Section>
</div>
