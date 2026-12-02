<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { api, ui } from '$lib/ui/client.svelte';
	import { ITEM_TEXT } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const AREAS = [
		['launch', 'Launch gates', 'Platform readiness before the public launch'],
		['content', 'Content & social', 'Accounts, calendar, founder posting'],
		['tools', 'Tools & spend', 'Subscriptions to buy'],
		['ops', 'Legal & operations', 'Legal docs, payments, office'],
	];
	let show = $state<'open' | 'all'>('open');
	let owner = $state('all');
	const owners = $derived([...new Set(ws.items.map((i) => i.owner))]);
	const items = $derived(ws.items.filter((i) => (show === 'all' || i.status !== 'done') && (owner === 'all' || i.owner === owner)));
	const tone: Record<string, string> = { todo: 'bg-surface-2 text-text-2', doing: 'bg-surface-2 text-text', blocked: 'bg-danger-bg text-danger', done: 'bg-accent-bg text-accent' };
	const meetingLink = (s: number | null) => (s != null && ws.settings.meetingUrl ? `${ws.settings.meetingUrl}?timestamp=${s}` : null);
</script>

<PageHeader title="Plan" sub="Everything agreed in the go-to-market meeting, with owners. Change a status right in the list.">
	{#snippet actions()}<Button label="Add item" iconStart={Plus} onclick={() => (ui.item = { item: null })} />{/snippet}
</PageHeader>

<div class="mb-6 flex flex-wrap items-center gap-1.5">
	{#each [['open', 'Open'], ['all', 'All']] as [k, l] (k)}
		<button type="button" aria-pressed={show === k} onclick={() => (show = k as 'open')} class={['h-7 rounded-sm border px-2.5 text-caption', show === k ? 'border-text bg-text text-bg' : 'border-border text-text-2 hover:text-text']}>{l}</button>
	{/each}
	<span class="mx-1 h-4 w-px bg-border"></span>
	{#each ['all', ...owners] as o (o)}
		<button type="button" aria-pressed={owner === o} onclick={() => (owner = o)} class={['h-7 rounded-sm border px-2.5 text-caption', owner === o ? 'border-text bg-text text-bg' : 'border-border text-text-2 hover:text-text']}>{o === 'all' ? 'Everyone' : o}</button>
	{/each}
</div>

<div class="flex flex-col gap-10">
	{#each AREAS as [area, name, hint] (area)}
		{@const rows = items.filter((i) => i.area === area)}
		{@const all = ws.items.filter((i) => i.area === area)}
		{#if rows.length}
			<Section title={name} sub="{all.filter((i) => i.status === 'done').length}/{all.length} done · {hint}">
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					{#each rows as it (it.id)}
						{@const late = it.status !== 'done' && it.due && it.due < ws.today}
						<div class="grid grid-cols-[104px_minmax(0,1fr)] items-start gap-3 border-t border-border px-3 py-2.5 first:border-t-0 sm:grid-cols-[104px_minmax(0,1fr)_auto]">
							<label class="sr-only" for="st-{it.id}">Status of {it.title}</label>
							<select id="st-{it.id}" value={it.status} onchange={(e) => api('PATCH', `/api/items/${it.id}`, { status: (e.currentTarget as HTMLSelectElement).value })}
								class={['h-6.5 w-full appearance-none rounded-xs px-2 font-mono text-label tracking-label uppercase outline-none focus:shadow-focus', tone[it.status]]}>
								{#each Object.entries(ITEM_TEXT) as [k, l] (k)}<option value={k}>{l}</option>{/each}
							</select>
							<button type="button" onclick={() => (ui.item = { item: it })} class="min-w-0 text-left">
								<span class={['block text-ui', it.status === 'done' ? 'text-text-3 line-through' : 'text-text']}>{it.title}</span>
								{#if it.notes}<span class="mt-0.5 block text-caption leading-normal text-text-2">{it.notes}</span>{/if}
							</button>
							<span class="col-start-2 flex items-center gap-3 text-caption whitespace-nowrap text-text-3 sm:col-start-auto">
								<span class="text-text-2">{it.owner}</span>
								{#if it.due}<span class={late ? 'text-danger' : ''}>{late ? 'Overdue · ' : 'Due '}{fmtDate(it.due)}</span>{/if}
								{#if meetingLink(it.source)}<a href={meetingLink(it.source)} target="_blank" rel="noopener" class="underline decoration-border-strong hover:text-text" title="Open this moment in the meeting recording">▶ {Math.floor(it.source! / 60)}:{String(it.source! % 60).padStart(2, '0')}</a>{/if}
							</span>
						</div>
					{/each}
				</div>
			</Section>
		{/if}
	{/each}
	{#if !items.length}<p class="rounded-md border border-dashed border-border-strong px-6 py-12 text-center text-caption text-text-2">Nothing open here. Everything’s done, or change the filters.</p>{/if}
</div>
