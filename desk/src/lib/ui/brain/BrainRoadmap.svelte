<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import { OPEN_BACKLOG, SHIPPED_MILESTONES } from '$lib/domain/brain';
	import type { Item, Member } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';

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

<div class="flex flex-col gap-12">
	<section class="flex flex-col gap-4">
		<div class="flex items-baseline justify-between gap-2">
			<div>
				<h2 class="text-heading font-medium text-text">Team directory</h2>
				<p class="text-ui text-text-3">Live from Desk Team · {activeMembers.length} active members.</p>
			</div>
			<a href="/team" class="inline-flex items-center gap-1 text-caption text-text-2 hover:text-text">Manage on Team <ArrowUpRight size={13} strokeWidth={1.5} /></a>
		</div>
		<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
			{#each activeMembers as m (m.id)}
				<div class="flex items-center justify-between gap-3 rounded-md border border-border px-3.5 py-3">
					<div class="min-w-0">
						<Person name={m.name} />
						<div class="mt-0.5 truncate font-mono text-label text-text-3">{m.email ?? 'Invite pending'}</div>
					</div>
					<span class="shrink-0 font-mono text-label text-text-3 uppercase">{m.isFounder ? 'Founder' : 'Team'}</span>
				</div>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex items-baseline justify-between gap-2">
			<div>
				<h2 class="text-heading font-medium text-text">Live launch & GTM plan</h2>
				<p class="text-ui text-text-3">{openItems.length} open · {doneCount} done · synced with Desk Plan.</p>
			</div>
			<a href="/plan" class="inline-flex items-center gap-1 text-caption text-text-2 hover:text-text">Open Plan <ArrowUpRight size={13} strokeWidth={1.5} /></a>
		</div>
		{#if openItems.length}
			<div class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
				{#each openItems as item (item.id)}
					<div class="flex flex-wrap items-start justify-between gap-3 px-4 py-3">
						<div class="min-w-0 flex-1">
							<div class="flex flex-wrap items-center gap-2">
								<Pill tone={STATUS_TONE[item.status]} label={item.status} />
								<span class="font-mono text-label text-text-3 uppercase">{item.area}</span>
								<span class="text-ui font-medium text-text">{item.title}</span>
							</div>
							{#if item.notes}<p class="mt-1 text-caption text-text-2">{item.notes}</p>{/if}
						</div>
						<div class="flex shrink-0 items-center gap-2 font-mono text-label text-text-3">
							<span>{item.owner}</span>
							{#if item.due}<span>· {item.due}</span>{/if}
						</div>
					</div>
				{/each}
			</div>
		{:else}
			<div class="rounded-md border border-dashed border-border-strong px-6 py-6 text-center text-ui text-text-2">
				All launch plan items are marked done.
			</div>
		{/if}
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Verified recent engineering ships</h2>
			<p class="text-ui text-text-3">Merged on origin/main through v0.1.36.</p>
		</div>
		<ol class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each SHIPPED_MILESTONES as m (m.version)}
				<li class="flex flex-wrap items-start gap-4 px-4 py-3.5">
					<span class="w-16 shrink-0 font-mono text-caption font-medium text-text">{m.version}</span>
					<div class="min-w-0 flex-1">
						<div class="flex flex-wrap items-baseline justify-between gap-2">
							<h3 class="text-ui font-medium text-text">{m.title}</h3>
							<span class="font-mono text-label text-text-3">{m.date}</span>
						</div>
						<p class="mt-0.5 text-caption leading-normal text-text-2">{m.detail}</p>
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="flex flex-col gap-4">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-medium text-text">Verified open engineering backlog</h2>
			<p class="text-ui text-text-3">Tracked directly in repository specs, BACKEND_TODO, and UX proposals.</p>
		</div>
		<div class="flex flex-col divide-y divide-border overflow-hidden rounded-md border border-border">
			{#each OPEN_BACKLOG as b (b.title)}
				<div class="px-4 py-3.5">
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
	</section>
</div>
