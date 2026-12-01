<script lang="ts">
	import { ChevronLeft, ChevronRight, Minus, Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { addDays, fmtDate, parse, weekStart } from '$lib/domain/dates';
	import { weekCounts, weekNeeds } from '$lib/domain/schedule';
	import FounderBoard from '$lib/ui/FounderBoard.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import PostRow from '$lib/ui/PostRow.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { api, openPost } from '$lib/ui/client.svelte';
	import { dmFor } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const t = $derived(ws.today);
	const me = $derived(ws.members.find((m) => m.id === data.user.memberId) ?? null);
	const tg = $derived(ws.settings.targets);
	let offset = $state(0);
	const ws0 = $derived(addDays(weekStart(t), offset * 7));
	const next0 = $derived(addDays(ws0, 7));

	const mine = $derived(me ? ws.posts.filter((p) => p.ownerId === me.id && p.date && p.date >= ws0 && p.date <= addDays(ws0, 6)) : []);

	// DMs: the number you type is saved a moment after you stop.
	let dm = $state(0);
	$effect.pre(() => {
		if (me) dm = dmFor(ws, me.id, t);
	});
	let timer: ReturnType<typeof setTimeout>;
	function setDm(n: number) {
		dm = Math.max(0, Math.min(1000, Math.round(n) || 0));
		clearTimeout(timer);
		timer = setTimeout(() => api('PUT', '/api/dms', { date: t, count: dm }), 500);
	}
	const presetFor = (date: string) => ({ date, ownerId: me?.id ?? null, account: me?.isFounder ? ('personal' as const) : ('nomi' as const), platform: me?.isFounder ? 'Instagram' : 'TikTok' });

	function meter(done: number, planned: number, target: number) {
		return Array.from({ length: target }, (_, i) => (i < done ? 'done' : i < done + planned ? 'plan' : 'none'));
	}
</script>

<PageHeader title="My week" sub={me ? `${me.name}${me.isFounder ? ' · founder: ' + tg.reels + ' reels + ' + tg.x + ' X posts a week, ' + tg.dm + ' DMs a day' : ' · content team'}` : 'Your account isn’t linked to a team member yet. Ask an admin on the Team page.'}>
	{#snippet actions()}
		<IconButton icon={ChevronLeft} label="Previous week" variant="ghost" onclick={() => offset--} />
		<Button variant="secondary" label={offset === 0 ? 'This week' : `Week of ${fmtDate(ws0)}`} onclick={() => (offset = 0)} />
		<IconButton icon={ChevronRight} label="Next week" variant="ghost" onclick={() => offset++} />
	{/snippet}
</PageHeader>

{#if me}
	<div class="flex flex-col gap-10">
		{#if me.isFounder}
			{@const needNext = weekNeeds(ws.posts, me.id, next0, tg)}
			{#if offset === 0 && needNext}
				<p class="rounded-sm bg-warning-bg px-3 py-2.5 text-ui text-warning">Schedule your personal posts for next week before Sunday: {needNext} still open.</p>
			{/if}
			<div class="grid gap-4 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,0.8fr)]">
				{#each [[ws0, offset === 0 ? 'This week' : 'Selected week'], [next0, offset === 0 ? 'Next week' : 'Week after']] as [w, label] (label)}
					{@const c = weekCounts(ws.posts, me.id, w)}
					{@const need = weekNeeds(ws.posts, me.id, w, tg)}
					<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
						<div class="flex items-start justify-between gap-2">
							<div class="flex flex-col"><span class="text-ui font-medium">{label}</span><span class="text-caption text-text-3">{fmtDate(w)} – {fmtDate(addDays(w, 6))}</span></div>
							<Pill tone={!need ? 'go' : addDays(w, 6) < t ? 'stop' : 'warn'} label={!need ? 'Complete' : `${need} to schedule`} />
						</div>
						{#each [['Reels', c.reels, tg.reels], ['X posts', c.x, tg.x]] as [l, v, n] (l)}
							{@const cc = v as { done: number; planned: number }}
							<div class="grid grid-cols-[64px_minmax(0,1fr)_36px] items-center gap-2 text-caption">
								<span class="text-text-2">{l}</span>
								<span class="flex h-2 gap-0.5" role="img" aria-label="{l}: {cc.done} posted, {cc.planned} scheduled of {n}">
									{#each meter(cc.done, cc.planned, n as number) as s, i (i)}<span class={['flex-1 rounded-2xs', s === 'done' ? 'bg-accent' : s === 'plan' ? 'bg-text-3' : 'bg-surface-2']}></span>{/each}
								</span>
								<span class="text-right font-mono">{cc.done + cc.planned}/{n}</span>
							</div>
						{/each}
						<span class="text-caption text-text-3">{c.days} of {tg.days} posting days · green posted, grey scheduled</span>
					</div>
				{/each}
				<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
					<span class="text-ui font-medium">DMs today</span>
					<div class="flex items-center gap-2">
						<IconButton icon={Minus} label="One fewer" onclick={() => setDm(dm - 1)} />
						<label for="dm" class="sr-only">DMs sent today</label>
						<input id="dm" type="number" min="0" value={dm} oninput={(e) => setDm(Number((e.currentTarget as HTMLInputElement).value))} class="h-8 w-16 rounded-sm border border-border-strong bg-surface text-center font-mono text-body outline-none focus:border-accent" />
						<IconButton icon={Plus} label="One more" onclick={() => setDm(dm + 1)} />
						<span class="text-caption text-text-3">of {tg.dm}</span>
					</div>
					<div class="flex gap-1" aria-label="DMs this week">
						{#each Array.from({ length: 7 }, (_, i) => addDays(weekStart(t), i)) as d (d)}
							{@const n = d === t ? dm : dmFor(ws, me.id, d)}
							<span title="{fmtDate(d, { weekday: 'short' })}: {n}" class={['flex size-6 items-center justify-center rounded-xs font-mono text-nano', n >= tg.dm ? 'bg-accent text-accent-ink' : n > 0 ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-3']}>{n || parse(d).toLocaleDateString('en-GB', { weekday: 'narrow' })}</span>
						{/each}
					</div>
				</div>
			</div>
		{/if}

		<Section title="Your posts" sub={me.isFounder ? 'Personal posts and the @nomibuild slots you’re on' : 'The @nomibuild slots you’re on'}>
			<div class="grid grid-cols-1 gap-2 md:grid-cols-7">
				{#each Array.from({ length: 7 }, (_, i) => addDays(ws0, i)) as d (d)}
					{@const list = mine.filter((p) => p.date === d)}
					<div class={['flex min-h-28 min-w-0 flex-col gap-1.5 rounded-md border bg-surface p-2', d === t ? 'border-accent' : 'border-border']}>
						<span class="text-caption font-medium text-text-2">{fmtDate(d, { weekday: 'short', day: 'numeric' })}</span>
						{#each list as p (p.id)}
							<button type="button" onclick={() => openPost(p)} class="rounded-xs border border-border px-1.5 py-1 text-left text-caption hover:border-border-strong">
								<span class="block truncate">{p.title.startsWith('@nomibuild post') ? '@nomibuild · topic?' : p.title}</span>
								<span class="font-mono text-nano text-text-3">{p.platform} {p.time}</span>
							</button>
						{/each}
						<button type="button" onclick={() => openPost(null, presetFor(d))} class="mt-auto rounded-xs border border-dashed border-border-strong py-1 text-caption text-text-3 hover:text-text">+ Add</button>
					</div>
				{/each}
			</div>
		</Section>

		<Section title="Founders" sub="Who still needs to schedule this week">
			<FounderBoard {ws0} />
		</Section>

		{#if mine.length}
			<Section title="List">
				<div class="overflow-hidden rounded-md border border-border bg-surface">{#each mine as p (p.id)}<PostRow post={p} />{/each}</div>
			</Section>
		{/if}
	</div>
{/if}
