<script lang="ts">
	import { page } from '$app/state';
	import { addDays } from '$lib/domain/dates';
	import { weekCounts, weekNeeds } from '$lib/domain/schedule';
	import Person from './Person.svelte';
	import Pill from './Pill.svelte';
	import { dmFor, founders, type Workspace } from './ws';

	let { ws0 }: { ws0: string } = $props();
	const ws = $derived(page.data.ws as Workspace);
	const t = $derived(ws.settings.targets);
	const past = $derived(addDays(ws0, 6) < ws.today);
	const rows = $derived(
		founders(ws).map((m) => {
			const c = weekCounts(ws.posts, m.id, ws0);
			let dms = 0;
			for (let i = 0; i < 7; i++) dms += dmFor(ws, m.id, addDays(ws0, i));
			return { m, c, need: weekNeeds(ws.posts, m.id, ws0, t), dms };
		}),
	);
</script>

<div class="overflow-x-auto rounded-md border border-border bg-surface">
	<table class="w-full min-w-120 text-ui">
		<thead>
			<tr class="text-left font-mono text-label tracking-label text-text-3 uppercase">
				<th class="px-3 py-2 font-normal">Founder</th><th class="px-3 py-2 text-right font-normal">Reels</th><th class="px-3 py-2 text-right font-normal">X posts</th><th class="px-3 py-2 text-right font-normal">Posted</th><th class="px-3 py-2 text-right font-normal">DMs</th><th class="px-3 py-2 font-normal">Schedule</th>
			</tr>
		</thead>
		<tbody>
			{#each rows as r (r.m.id)}
				<tr class="border-t border-border">
					<td class="px-3 py-2"><Person name={r.m.name} /></td>
					<td class="px-3 py-2 text-right font-mono">{r.c.reels.done + r.c.reels.planned}/{t.reels}</td>
					<td class="px-3 py-2 text-right font-mono">{r.c.x.done + r.c.x.planned}/{t.x}</td>
					<td class="px-3 py-2 text-right font-mono">{r.c.reels.done + r.c.x.done}</td>
					<td class="px-3 py-2 text-right font-mono">{r.dms}/{t.dm * 7}</td>
					<td class="px-3 py-2"><Pill tone={!r.need ? 'go' : past ? 'stop' : 'warn'} label={!r.need ? 'Complete' : `${r.need} to schedule`} /></td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>
