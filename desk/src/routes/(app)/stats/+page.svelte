<script lang="ts">
	import { addDays, fmtDate } from '$lib/domain/dates';
	import { engagementRate, hasStats, interactions, statsDue } from '$lib/domain/schedule';
	import { PLATFORMS, PLATFORM_SHORT } from '$lib/domain/types';
	import Bars from '$lib/ui/Bars.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { openPost } from '$lib/ui/client.svelte';
	import { compact, memberName } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	let range = $state('30');
	let who = $state('all');
	let platform = $state('all');

	const since = $derived(range === 'all' ? '0000-00-00' : addDays(ws.today, -(Number(range) - 1)));
	const posted = $derived(ws.posts.filter((p) => p.status === 'posted' && (p.date ?? '') >= since && (who === 'all' || (who === 'nomi' ? p.account === 'nomi' : String(p.ownerId) === who)) && (platform === 'all' || p.platform === platform)));
	const withStats = $derived(posted.filter(hasStats));
	const views = $derived(withStats.reduce((a, p) => a + (p.stats?.views ?? 0), 0));
	const er = $derived(views ? withStats.reduce((a, p) => a + interactions(p.stats), 0) / views : 0);
	const best = $derived([...withStats].sort((a, b) => (b.stats?.views ?? 0) - (a.stats?.views ?? 0))[0]);
	const byPlatform = $derived(PLATFORMS.map((pl) => [pl, withStats.filter((p) => p.platform === pl).reduce((a, p) => a + (p.stats?.views ?? 0), 0)] as [string, number]).filter((r) => r[1] > 0).sort((a, b) => b[1] - a[1]));
	const byAccount = $derived.by(() => {
		const m = new Map<string, number>();
		for (const p of withStats) {
			const k = p.account === 'nomi' ? '@nomibuild' : (memberName(ws, p.ownerId) ?? 'Unassigned');
			m.set(k, (m.get(k) ?? 0) + (p.stats?.views ?? 0));
		}
		return [...m].sort((a, b) => b[1] - a[1]);
	});
	const due = $derived(posted.filter((p) => statsDue(p, ws.today)).length);
	const sel = 'h-8 rounded-sm border border-border-strong bg-surface px-2 text-ui outline-none focus:border-accent';
</script>

<PageHeader title="Stats" sub="Numbers come from each platform’s insights. Add them to a post a few days after it goes up." />

<div class="mb-6 flex flex-wrap gap-2">
	<select bind:value={range} aria-label="Range" class={sel}><option value="7">Last 7 days</option><option value="30">Last 30 days</option><option value="90">Last 90 days</option><option value="all">All time</option></select>
	<select bind:value={who} aria-label="Account" class={sel}><option value="all">Everyone</option><option value="nomi">@nomibuild</option>{#each ws.members as m (m.id)}<option value={String(m.id)}>{m.name}</option>{/each}</select>
	<select bind:value={platform} aria-label="Platform" class={sel}><option value="all">All platforms</option>{#each PLATFORMS as p (p)}<option>{p}</option>{/each}</select>
</div>

<div class="mb-10 grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-4">
	{#each [['Published', String(posted.length), `${withStats.length} with stats`], ['Views', compact(views), withStats.length ? `${compact(views / withStats.length)} per post` : '—'], ['Engagement', views ? `${(er * 100).toFixed(1)}%` : '–', 'Likes, comments, shares, saves ÷ views'], ['Top post', best ? compact(best.stats?.views) : '–', best ? best.title : '—']] as [l, v, s] (l)}
		<div class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">{l}</span>
			<span class="font-mono text-heading font-medium">{v}</span>
			<span class="truncate text-caption text-text-2">{s}</span>
		</div>
	{/each}
</div>

{#if due}<p class="mb-6 rounded-sm bg-warning-bg px-3 py-2.5 text-ui text-warning">{due} post{due > 1 ? 's were' : ' was'} published 2+ days ago without numbers. Open {due > 1 ? 'them' : 'it'} below to add stats.</p>{/if}

<div class="mb-10 grid gap-6 md:grid-cols-2">
	<Section title="Views by platform"><div class="rounded-md border border-border bg-surface p-4"><Bars rows={byPlatform} format={compact} /></div></Section>
	<Section title="Views by account"><div class="rounded-md border border-border bg-surface p-4"><Bars rows={byAccount} format={compact} /></div></Section>
</div>

<Section title="Posts" sub="Most viewed first">
	<div class="overflow-x-auto rounded-md border border-border bg-surface">
		<table class="w-full min-w-190 text-ui">
			<thead>
				<tr class="text-left font-mono text-label tracking-label text-text-3 uppercase">
					<th class="px-3 py-2 font-normal">Date</th><th class="px-3 py-2 font-normal">Post</th><th class="px-3 py-2 font-normal">Account</th>
					{#each ['Views', 'Likes', 'Comments', 'Shares', 'Saves', 'Eng.'] as h (h)}<th class="px-3 py-2 text-right font-normal">{h}</th>{/each}
				</tr>
			</thead>
			<tbody>
				{#each [...posted].sort((a, b) => (b.stats?.views ?? -1) - (a.stats?.views ?? -1)) as p (p.id)}
					<tr class="cursor-pointer border-t border-border hover:bg-surface-2" onclick={() => openPost(p)}>
						<td class="px-3 py-2.5 font-mono text-caption text-text-2">{fmtDate(p.date)}</td>
						<td class="max-w-72 px-3 py-2.5"><span class="mr-1.5 font-mono text-label text-text-3">{PLATFORM_SHORT[p.platform]}</span><span class="truncate">{p.title}</span></td>
						<td class="px-3 py-2.5 text-caption"><Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} /></td>
						{#if hasStats(p)}
							{#each [p.stats?.views, p.stats?.likes, p.stats?.comments, p.stats?.shares, p.stats?.saves] as v, i (i)}<td class="px-3 py-2.5 text-right font-mono">{compact(v)}</td>{/each}
							<td class="px-3 py-2.5 text-right font-mono">{(engagementRate(p.stats) * 100).toFixed(1)}%</td>
						{:else}
							<td colspan="6" class="px-3 py-2.5 text-right"><Pill tone={statsDue(p, ws.today) ? 'warn' : 'muted'} label={statsDue(p, ws.today) ? 'Add stats' : 'Stats after 2 days'} /></td>
						{/if}
					</tr>
				{:else}
					<tr><td colspan="9" class="px-3 py-10 text-center text-caption text-text-3">No published posts in this range. Mark a post posted from the calendar, then add its numbers here.</td></tr>
				{/each}
			</tbody>
		</table>
	</div>
</Section>
