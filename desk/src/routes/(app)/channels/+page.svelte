<script lang="ts">
	import { ArrowDown, ArrowUp } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { rotationDates } from '$lib/domain/rotation';
	import { fmtDate } from '$lib/domain/dates';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { api } from '$lib/ui/client.svelte';
	import { founders, memberName } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const s = $derived(ws.settings);
	const isAdmin = $derived(data.user.role === 'admin');
	let order = $state<number[]>([]);
	let voice = $state('');
	let voiceDirty = $state(false);
	$effect.pre(() => {
		if (!voiceDirty) voice = s.voice ?? '';
	});
	async function saveVoice() {
		await api('PUT', '/api/settings/voice', { voice }, 'Team voice saved');
		voiceDirty = false;
	}
	let editing = $state(false);
	$effect.pre(() => {
		if (!editing) order = [...s.rotation];
	});
	const preview = $derived(rotationDates({ ...s, rotation: order }, ws.today, 3).slice(0, 8));
	function move(i: number, d: number) {
		const j = i + d;
		if (j < 0 || j >= order.length) return;
		[order[i], order[j]] = [order[j], order[i]];
		editing = true;
	}
	const toggle = (id: number) => {
		order = order.includes(id) ? order.filter((x) => x !== id) : [...order, id];
		editing = true;
	};
	async function saveOrder() {
		await api('PUT', '/api/rotation', { order }, 'Rotation updated');
		editing = false;
	}
</script>

<PageHeader title="Channels" sub="Who posts what, where, and how often." />

<div class="flex flex-col gap-10">
	<div class="grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-4">
		{#each [[String(s.slots.length), 'posts a week on @nomibuild', 'Instagram & TikTok'], [String(s.targets.reels + s.targets.x), 'posts a week per founder', `${s.targets.reels} reels + ${s.targets.x} X posts`], [String(s.targets.days), 'posting days a week', 'per founder'], [String(s.targets.dm), 'DMs a day', 'per founder']] as [n, l, sub] (l)}
			<div class="flex flex-col gap-0.5 bg-surface px-4 py-3.5"><span class="font-mono text-heading">{n}</span><span class="text-caption text-text">{l}</span><span class="text-caption text-text-3">{sub}</span></div>
		{/each}
	</div>

	<div class="grid gap-10 lg:grid-cols-2">
		<Section title="@nomibuild rotation" sub="Each slot goes to the next person">
			{#snippet action()}{#if isAdmin && editing}<Button label="Save order" onclick={saveOrder} />{/if}{/snippet}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each order as id, i (id)}
					<div class="flex items-center gap-2 border-t border-border px-3 py-2 first:border-t-0">
						<span class="w-5 font-mono text-caption text-text-3">{i + 1}</span>
						<span class="min-w-0 flex-1 text-ui"><Person name={memberName(ws, id)} /></span>
						{#if isAdmin}
							<IconButton icon={ArrowUp} label="Move up" variant="ghost" iconSize={14} disabled={i === 0} onclick={() => move(i, -1)} />
							<IconButton icon={ArrowDown} label="Move down" variant="ghost" iconSize={14} disabled={i === order.length - 1} onclick={() => move(i, 1)} />
							<button type="button" onclick={() => toggle(id)} class="text-caption text-text-3 hover:text-danger">Remove</button>
						{/if}
					</div>
				{/each}
			</div>
			{#if isAdmin}
				{@const out = ws.members.filter((m) => m.active && !order.includes(m.id))}
				{#if out.length}<div class="flex flex-wrap gap-1.5">{#each out as m (m.id)}<button type="button" onclick={() => toggle(m.id)} class="h-7 rounded-sm border border-dashed border-border-strong px-2.5 text-caption text-text-2 hover:text-text">+ {m.name}</button>{/each}</div>{/if}
			{/if}
			<p class="text-caption text-text-3">Slots: {s.slots.map((x) => `${x.day} ${x.time}`).join(' · ')}. New slots fill in on their own, five weeks ahead. Slots whose topic isn’t set yet follow a new order.</p>
		</Section>

		<Section title="Coming up" sub={editing ? 'With the new order' : 'Next slots'}>
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each preview as p (p.date)}
					<div class="grid grid-cols-[96px_64px_minmax(0,1fr)] items-center gap-2 border-t border-border px-3 py-2 text-ui first:border-t-0">
						<span class="font-mono text-caption text-text-2">{fmtDate(p.date, { weekday: 'short', day: 'numeric', month: 'short' })}</span>
						<span class="font-mono text-caption text-text-3">{p.time}</span>
						<Person name={memberName(ws, p.ownerId)} />
					</div>
				{/each}
			</div>
		</Section>
	</div>

	<Section title="Team voice" sub="Nomi writes every script and caption in this voice">
		{#snippet action()}{#if isAdmin && voiceDirty}<Button label="Save voice" onclick={saveVoice} />{/if}{/snippet}
		{#if isAdmin}
			<label for="voice" class="sr-only">Team voice</label>
			<textarea id="voice" bind:value={voice} oninput={() => (voiceDirty = true)} rows="7" class="w-full rounded-md border border-border bg-surface px-3 py-2.5 text-ui leading-relaxed outline-none focus:border-accent"></textarea>
		{:else}
			<p class="rounded-md border border-border bg-surface px-3 py-2.5 text-ui leading-relaxed whitespace-pre-wrap text-text-2">{s.voice}</p>
		{/if}
	</Section>

	<div class="grid gap-10 lg:grid-cols-2">
		{#each [['nomi', 'Nomi account', '@nomibuild · brand, UGC, daily life'], ['personal', 'Founder accounts', founders(ws).map((m) => m.name).join(', ')]] as [acct, title, sub] (acct)}
			<Section {title} {sub}>
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					{#each ws.channels.filter((c) => c.account === acct) as c (c.id)}
						<div class="grid grid-cols-[96px_minmax(0,1fr)] gap-3 border-t border-border px-3 py-2.5 first:border-t-0">
							<div class="flex flex-col"><span class="text-ui font-medium">{c.platform}</span>{#if c.best}<span class="font-mono text-nano text-text-3">{c.best}</span>{/if}</div>
							<div class="flex flex-wrap gap-1">
								{#each c.focus as x (x)}<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 text-caption text-text-2">{x}</span>{/each}
								{#each c.actions as x (x)}<span class="rounded-xs bg-warning-bg px-1.5 py-0.5 text-caption text-warning">{x}</span>{/each}
							</div>
						</div>
					{/each}
				</div>
			</Section>
		{/each}
	</div>
</div>
