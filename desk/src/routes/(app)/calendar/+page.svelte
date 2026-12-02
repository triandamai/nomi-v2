<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { ChevronLeft, ChevronRight, Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { addDays, dayName, fmtDate, iso, parse, parseSlotTime, weekStart } from '$lib/domain/dates';
	import { postState } from '$lib/domain/schedule';
	import { PLATFORM_SHORT, type Post } from '$lib/domain/types';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import { openPost } from '$lib/ui/client.svelte';
	import { isTbd, memberName } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const t = $derived(ws.today);
	let month = $state(page.url.searchParams.get('m') ?? '');
	const m0 = $derived(/^\d{4}-\d{2}$/.test(month) ? `${month}-01` : `${t.slice(0, 7)}-01`);
	const who = $derived(page.url.searchParams.get('who') ?? 'all');

	function shift(n: number) {
		const d = parse(m0);
		d.setMonth(d.getMonth() + n);
		month = iso(d).slice(0, 7);
	}
	function setWho(v: string) {
		const u = new URL(page.url);
		if (v === 'all') u.searchParams.delete('who');
		else u.searchParams.set('who', v);
		goto(u, { replaceState: true, noScroll: true, keepFocus: true });
	}

	const shown = $derived(ws.posts.filter((p) => who === 'all' || (who === 'nomi' ? p.account === 'nomi' : String(p.ownerId) === who)));
	const byDate = $derived.by(() => {
		const map = new Map<string, Post[]>();
		for (const p of shown) if (p.date) map.set(p.date, [...(map.get(p.date) ?? []), p]);
		return map;
	});
	const last = $derived(iso(new Date(parse(m0).getFullYear(), parse(m0).getMonth() + 1, 0)));
	const days = $derived.by(() => {
		const out: string[] = [];
		for (let d = weekStart(m0); d <= addDays(weekStart(last), 6); d = addDays(d, 1)) out.push(d);
		return out;
	});
	const slotOn = (d: string) => ws.settings.slots.find((s) => s.day === dayName(d));
	const openSlot = (d: string) => (who === 'all' || who === 'nomi') && d >= t && slotOn(d) && !(byDate.get(d) ?? []).some((p) => p.account === 'nomi');
	const chipCls: Record<string, string> = {
		posted: 'bg-accent-bg border-transparent',
		missed: 'border-danger',
		draft: 'border-dashed text-text-2',
		scheduled: 'border-border',
	};
	const filters = $derived([['all', 'Everyone'], ['nomi', '@nomibuild'], ...ws.members.filter((m) => m.active).map((m) => [String(m.id), m.name])]);
</script>

<PageHeader title="Calendar" sub="Everything the team posts, on every account. Click a day to schedule.">
	{#snippet actions()}<Button label="Schedule post" iconStart={Plus} onclick={() => openPost(null, { ownerId: data.user.memberId })} />{/snippet}
</PageHeader>

<div class="mb-4 flex flex-wrap items-center gap-3">
	<div class="flex items-center gap-1">
		<IconButton icon={ChevronLeft} label="Previous month" variant="ghost" onclick={() => shift(-1)} />
		<h2 class="min-w-36 text-center text-body font-medium">{parse(m0).toLocaleDateString('en-GB', { month: 'long', year: 'numeric' })}</h2>
		<IconButton icon={ChevronRight} label="Next month" variant="ghost" onclick={() => shift(1)} />
	</div>
	<Button variant="secondary" label="Today" onclick={() => (month = '')} />
	<span class="flex-1"></span>
	<div class="flex flex-wrap gap-1" role="group" aria-label="Show posts for">
		{#each filters as [k, l] (k)}
			<button type="button" aria-pressed={who === k} onclick={() => setWho(k)}
				class={['h-7 rounded-sm border px-2.5 text-caption', who === k ? 'border-text bg-text text-bg' : 'border-border text-text-2 hover:text-text']}>{l}</button>
		{/each}
	</div>
</div>

<!-- Month grid (wide screens) -->
<div class="hidden overflow-hidden rounded-md border border-border bg-border md:grid md:grid-cols-7 md:gap-px">
	{#each ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as d (d)}<div class="bg-surface px-2.5 py-1.5 font-mono text-label tracking-label text-text-3 uppercase">{d}</div>{/each}
	{#each days as d (d)}
		{@const list = byDate.get(d) ?? []}
		{@const out = d.slice(0, 7) !== m0.slice(0, 7)}
		<div
			role="button"
			tabindex="0"
			aria-label="{fmtDate(d, { weekday: 'long', day: 'numeric', month: 'long' })}, {list.length} post{list.length === 1 ? '' : 's'}"
			onclick={() => openPost(null, { date: d, ownerId: data.user.memberId })}
			onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && e.target === e.currentTarget && (e.preventDefault(), openPost(null, { date: d, ownerId: data.user.memberId }))}
			class={['group flex min-h-30 min-w-0 cursor-pointer flex-col gap-1 p-1.5 hover:bg-surface-2', out ? 'bg-bg' : 'bg-surface']}
		>
			<div class="flex items-center justify-between">
				<span class={['inline-flex size-5.5 items-center justify-center rounded-full font-mono text-caption', d === t ? 'bg-accent text-accent-ink' : out ? 'text-text-3' : 'text-text-2']}>{parse(d).getDate()}</span>
				<span class="text-text-3 opacity-0 group-hover:opacity-100"><Plus size={12} strokeWidth={1.5} /></span>
			</div>
			{#each list as p (p.id)}
				{@const st = postState(p, t)}
				<button type="button" onclick={(e) => { e.stopPropagation(); openPost(p); }} title="{memberName(ws, p.ownerId) ?? 'Unassigned'} · {p.platform} {p.format}"
					class={['flex w-full min-w-0 items-center gap-1 rounded-xs border bg-surface px-1 py-0.5 text-left text-caption hover:border-border-strong', chipCls[st]]}>
					<Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} hideName />
					<span class="font-mono text-nano text-text-3">{PLATFORM_SHORT[p.platform]}</span>
					<span class={['min-w-0 flex-1 truncate', isTbd(p) && 'text-text-3 italic']}>{isTbd(p) ? `${memberName(ws, p.ownerId) ?? 'Slot'} · topic?` : p.title}</span>
				</button>
			{/each}
			{#if openSlot(d)}
				{@const s = slotOn(d)!}
				<button type="button" onclick={(e) => { e.stopPropagation(); openPost(null, { account: 'nomi', date: d, time: parseSlotTime(s.time), platform: 'TikTok', format: 'Video' }); }}
					class="w-full rounded-xs border border-dashed border-border-strong px-1 py-0.5 text-left text-caption text-text-3 hover:text-text">+ @nomibuild {s.time}</button>
			{/if}
		</div>
	{/each}
</div>

<!-- Agenda (phones) -->
<div class="flex flex-col gap-4 md:hidden">
	{#each days.filter((d) => d.slice(0, 7) === m0.slice(0, 7) && ((byDate.get(d)?.length ?? 0) > 0 || d === t)) as d (d)}
		<div class="flex flex-col gap-1.5">
			<div class={['text-caption font-medium', d === t ? 'text-accent' : 'text-text-2']}>{fmtDate(d, { weekday: 'short', day: 'numeric', month: 'short' })}{d === t ? ' · Today' : ''}</div>
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each byDate.get(d) ?? [] as p (p.id)}
					<button type="button" onclick={() => openPost(p)} class="flex w-full items-center gap-2 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0">
						<Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} hideName />
						<span class="font-mono text-label text-text-3">{PLATFORM_SHORT[p.platform]}</span>
						<span class="min-w-0 flex-1 truncate">{isTbd(p) ? 'Topic not set yet' : p.title}</span>
						<span class="font-mono text-caption text-text-3">{p.time}</span>
					</button>
				{:else}<p class="px-3 py-2.5 text-caption text-text-3">Nothing scheduled</p>{/each}
			</div>
		</div>
	{/each}
</div>

<div class="mt-4 flex flex-wrap gap-4 text-caption text-text-2">
	<span class="inline-flex items-center gap-1.5"><span class="h-3 w-4 rounded-xs border border-border"></span>Scheduled</span>
	<span class="inline-flex items-center gap-1.5"><span class="h-3 w-4 rounded-xs bg-accent-bg"></span>Posted</span>
	<span class="inline-flex items-center gap-1.5"><span class="h-3 w-4 rounded-xs border border-dashed border-border-strong"></span>Draft or open slot</span>
	<span class="inline-flex items-center gap-1.5"><span class="h-3 w-4 rounded-xs border border-danger"></span>Day passed, not marked posted</span>
</div>
