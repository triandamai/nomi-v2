<script lang="ts">
	import { goto } from '$app/navigation';
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { addDays, fmtDate, weekStart } from '$lib/domain/dates';
	import { engagementRate, hasStats, interactions, weekNeeds } from '$lib/domain/schedule';
	import { PLATFORMS } from '$lib/domain/types';
	import Bars from '$lib/ui/Bars.svelte';
	import FounderBoard from '$lib/ui/FounderBoard.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import PostRow from '$lib/ui/PostRow.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { openPost, ui } from '$lib/ui/client.svelte';
	import { agent, ask } from '$lib/ui/agent.svelte';
	import { Sparkles } from '@lucide/svelte';
	import { attention, compact, dmFor, isTbd, ITEM_TEXT, ITEM_TONE, memberName, timeAgo } from '$lib/ui/ws';

	let { data } = $props();
	let nomiAsk = $state('');
	function askNomi(e: SubmitEvent) {
		e.preventDefault();
		if (!nomiAsk.trim()) return (ui.agent = true);
		ui.agent = true;
		ask(nomiAsk);
		nomiAsk = '';
	}
	const ws = $derived(data.ws);
	const t = $derived(ws.today);
	const ws0 = $derived(weekStart(t));
	const me = $derived(ws.members.find((m) => m.id === data.user.memberId) ?? null);
	const greeting = $derived.by(() => {
		const h = Number(new Intl.DateTimeFormat('en-GB', { hour: 'numeric', timeZone: 'Asia/Jakarta', hour12: false }).format(new Date()));
		return h < 11 ? 'Pagi' : h < 15 ? 'Siang' : h < 18 ? 'Sore' : 'Malam';
	});

	const mine = $derived(ws.posts.filter((p) => p.ownerId === me?.id && p.status !== 'posted' && p.date && p.date >= t));
	const next = $derived(mine[0] ?? null);
	const upcoming = $derived(ws.posts.filter((p) => p.status !== 'posted' && p.date && p.date >= t && p.date <= addDays(t, 6)));
	const att = $derived(attention(ws));
	const postedWeek = $derived(ws.posts.filter((p) => p.status === 'posted' && p.date && p.date >= ws0 && p.date <= addDays(ws0, 6)).length);
	const recent = $derived(ws.posts.filter((p) => p.status === 'posted' && p.date && p.date >= addDays(t, -29) && hasStats(p)));
	const views = $derived(recent.reduce((a, p) => a + (p.stats?.views ?? 0), 0));
	const er = $derived(views ? recent.reduce((a, p) => a + interactions(p.stats), 0) / views : 0);
	const byPlatform = $derived(PLATFORMS.map((pl) => [pl, recent.filter((p) => p.platform === pl).reduce((a, p) => a + (p.stats?.views ?? 0), 0)] as [string, number]).filter((r) => r[1] > 0).sort((a, b) => b[1] - a[1]));
	const nomiNext = $derived(ws.posts.filter((p) => p.account === 'nomi' && p.date && p.date >= t).slice(0, 6));
	const topIdeas = $derived(ws.ideas.filter((i) => i.status === 'open').sort((a, b) => b.votes.length - a.votes.length).slice(0, 4));
	const gates = $derived(ws.items.filter((i) => i.area === 'launch'));
	const target = $derived(ws.members.filter((m) => m.isFounder && m.active).length * (ws.settings.targets.reels + ws.settings.targets.x) + ws.settings.slots.length);
</script>

<PageHeader title="{greeting}, {data.user.name.split(' ')[0]}" sub={fmtDate(t, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}>
	{#snippet actions()}<Button label="New post" iconStart={Plus} onclick={() => openPost(null, { ownerId: me?.id ?? null })} />{/snippet}
</PageHeader>

<!-- At a glance -->
<div class="mb-10 grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-4">
	{#each [
		['Posted this week', String(postedWeek), `Team target ${target}`],
		['Coming up, 7 days', String(upcoming.length), `${upcoming.filter(isTbd).length} still without a topic`],
		['Views, 30 days', compact(views), views ? `${(er * 100).toFixed(1)}% engagement` : 'Add stats to posted content'],
		['Launch gates open', `${gates.filter((g) => g.status !== 'done').length}/${gates.length}`, 'Public launch waits on these'],
	] as [l, v, s] (l)}
		<div class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">{l}</span>
			<span class="font-mono text-heading font-medium text-text">{v}</span>
			<span class="truncate text-caption text-text-2">{s}</span>
		</div>
	{/each}
</div>

<form onsubmit={askNomi} class="-mt-4 mb-10 flex items-center gap-2.5 rounded-md border border-border bg-surface px-3 py-2 focus-within:border-accent focus-within:shadow-focus">
	<span class="inline-flex size-6 shrink-0 items-center justify-center rounded-xs bg-accent text-accent-ink"><Sparkles size={14} strokeWidth={1.75} /></span>
	<label for="home-ask" class="sr-only">Ask Nomi</label>
	<input id="home-ask" bind:value={nomiAsk} disabled={agent.running} placeholder="Ask Nomi… e.g. “Plan next week and give every @nomibuild slot a topic”" class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3" />
	<kbd class="font-mono text-label text-text-3 max-sm:hidden">⌘K</kbd>
</form>

<div class="grid gap-10 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
	<div class="flex min-w-0 flex-col gap-10">
		{#if me}
			<Section title="You">
				<div class="grid gap-px overflow-hidden rounded-md border border-border bg-border sm:grid-cols-3">
					<div class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3">
						<span class="text-caption text-text-3">Your next post</span>
						{#if next}
							<button type="button" class="truncate text-left text-ui font-medium hover:underline" onclick={() => openPost(next)}>{isTbd(next) ? '@nomibuild slot — set a topic' : next.title}</button>
							<span class="text-caption text-text-2">{next.date === t ? 'Today' : fmtDate(next.date, { weekday: 'short', day: 'numeric', month: 'short' })}{next.time ? ` · ${next.time}` : ''}</span>
						{:else}<span class="text-ui text-text-2">Nothing scheduled</span>{/if}
					</div>
					{#if me.isFounder}
						{@const n = weekNeeds(ws.posts, me.id, ws0, ws.settings.targets)}
						{@const nn = weekNeeds(ws.posts, me.id, addDays(ws0, 7), ws.settings.targets)}
						<a href="/week" class="flex min-w-0 flex-col gap-1.5 bg-surface px-4 py-3 hover:bg-surface-2">
							<span class="text-caption text-text-3">Your schedule</span>
							<Pill tone={n ? 'warn' : 'go'} label={n ? `${n} to schedule` : 'This week complete'} />
							<span class="text-caption text-text-2">Next week: {nn ? `${nn} to schedule` : 'complete'}</span>
						</a>
						<a href="/week" class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3 hover:bg-surface-2">
							<span class="text-caption text-text-3">DMs today</span>
							<span class="font-mono text-heading">{dmFor(ws, me.id, t)}<span class="text-text-3">/{ws.settings.targets.dm}</span></span>
						</a>
					{/if}
				</div>
			</Section>
		{/if}

		<Section title="Next 7 days" sub="{upcoming.length} across all accounts">
			{#snippet action()}<a href="/calendar" class="text-caption text-text-2 hover:text-text">Calendar →</a>{/snippet}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each upcoming.slice(0, 10) as p (p.id)}<PostRow post={p} />{:else}<p class="px-3 py-6 text-center text-caption text-text-3">Nothing scheduled this week. Press N to add a post.</p>{/each}
			</div>
		</Section>

		<Section title="Founders this week" sub="{ws.settings.targets.reels} reels + {ws.settings.targets.x} X posts each, {ws.settings.targets.dm} DMs a day">
			<FounderBoard {ws0} />
		</Section>

		<Section title="Performance" sub="Last 30 days">
			{#snippet action()}<a href="/stats" class="text-caption text-text-2 hover:text-text">Stats →</a>{/snippet}
			<div class="rounded-md border border-border bg-surface p-4"><Bars rows={byPlatform} format={compact} empty="Stats appear once posted content has numbers." /></div>
		</Section>
	</div>

	<div class="flex min-w-0 flex-col gap-10">
		<Section title="Needs attention" sub={att.length ? String(att.length) : 'All clear'}>
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each att.slice(0, 8) as a, i (i)}
					<button type="button" class="flex w-full items-start gap-2.5 border-t border-border px-3 py-2.5 text-left first:border-t-0 hover:bg-surface-2" onclick={() => (a.post ? openPost(a.post) : a.href && goto(a.href))}>
						<span class={['mt-1.5 size-1.5 shrink-0 rounded-full', a.tone === 'stop' ? 'bg-danger' : a.tone === 'warn' ? 'bg-warning' : 'bg-text-3']}></span>
						<span class="flex min-w-0 flex-col"><span class="text-ui text-text">{a.text}</span><span class="text-caption text-text-3">{a.sub}</span></span>
					</button>
				{:else}<p class="px-3 py-6 text-center text-caption text-text-3">Nothing missed, nothing overdue.</p>{/each}
			</div>
		</Section>

		<Section title="@nomibuild rotation">
			{#snippet action()}<a href="/channels" class="text-caption text-text-2 hover:text-text">Order →</a>{/snippet}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each nomiNext as p (p.id)}
					<button type="button" onclick={() => openPost(p)} class="grid w-full grid-cols-[72px_minmax(0,1fr)_auto] items-center gap-2 border-t border-border px-3 py-2 text-left text-ui first:border-t-0 hover:bg-surface-2">
						<span class="font-mono text-caption text-text-3">{fmtDate(p.date, { weekday: 'short', day: 'numeric' })}</span>
						<Person name={memberName(ws, p.ownerId)} />
						<Pill tone={isTbd(p) ? 'warn' : p.status === 'posted' ? 'go' : 'info'} label={isTbd(p) ? 'Topic TBD' : p.status === 'posted' ? 'Posted' : 'Ready'} />
					</button>
				{:else}<p class="px-3 py-6 text-center text-caption text-text-3">No slots yet.</p>{/each}
			</div>
		</Section>

		<Section title="Top ideas">
			{#snippet action()}<a href="/ideas" class="text-caption text-text-2 hover:text-text">Board →</a>{/snippet}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each topIdeas as i (i.id)}
					<button type="button" onclick={() => (ui.idea = i)} class="flex w-full items-center gap-3 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0 hover:bg-surface-2">
						<span class="w-6 shrink-0 font-mono text-caption text-text-3">+{i.votes.length}</span><span class="truncate">{i.text}</span>
					</button>
				{:else}<p class="px-3 py-6 text-center text-caption text-text-3">Drop hooks and reference links on the Ideas board.</p>{/each}
			</div>
		</Section>

		<Section title="Launch gates">
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each gates as g (g.id)}
					<button type="button" onclick={() => (ui.item = { item: g })} class="flex w-full items-center gap-3 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0 hover:bg-surface-2">
						<Pill tone={ITEM_TONE[g.status]} label={ITEM_TEXT[g.status]} /><span class="truncate">{g.title}</span>
					</button>
				{/each}
			</div>
		</Section>

		<Section title="Activity">
			<ul class="flex flex-col gap-2.5">
				{#each ws.activity.slice(0, 10) as a (a.id)}
					<li class="flex items-start gap-2 text-caption">
						<Person name={memberName(ws, a.actorId) ?? '·'} hideName />
						<span class="min-w-0 flex-1 text-text-2">{#if a.href}<a href={a.href} class="hover:text-text">{a.summary}</a>{:else}{a.summary}{/if}</span>
						<span class="shrink-0 text-text-3">{timeAgo(a.at)}</span>
					</li>
				{:else}<li class="text-caption text-text-3">Changes the team makes show up here.</li>{/each}
			</ul>
		</Section>
	</div>
</div>
