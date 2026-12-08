<script lang="ts">
	import { LoaderCircle, Phone, PhoneOff } from '@lucide/svelte';
	import type { ChatCallRecord, Member } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { callIn, callUi, startOrJoinCall } from './call.svelte';

	let { channelId, record, members }: { channelId: number; record: ChatCallRecord; members: Member[] } = $props();

	const live = $derived.by(() => {
		const c = callIn(channelId);
		return c && c.id === record.id && !record.endedAt ? c : null;
	});
	const mine = $derived(callUi.active?.channelId === channelId && !!live);
	const busy = $derived(callUi.busyChannelId === channelId);
	const ids = $derived(live ? live.participantIds : (record.participantIds ?? []));
	const people = $derived(ids.map((id) => members.find((m) => m.id === id)).filter((m): m is Member => !!m));

	let now = $state(Date.now());
	$effect(() => {
		if (!live) return;
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	function length(sec: number) {
		if (sec < 60) return `${sec} sec`;
		const m = Math.round(sec / 60);
		return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${m % 60} min`;
	}
	function clock(fromIso: string, at: number) {
		const s = Math.max(0, Math.floor((at - new Date(fromIso).getTime()) / 1000));
		return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
	}
	const names = $derived(people.map((p) => p.name).join(', '));
</script>

<div class={['mt-1 flex max-w-md items-center gap-3 rounded-md border px-3 py-2.5', live ? 'border-accent/60 bg-accent/10' : 'border-border bg-surface']}>
	<span class={['inline-flex size-8 shrink-0 items-center justify-center rounded-sm', live ? 'bg-accent text-accent-ink' : 'bg-surface-2 text-text-3']}>
		{#if live}<Phone size={15} />{:else}<PhoneOff size={15} />{/if}
	</span>
	<div class="min-w-0 flex-1">
		{#if live}
			<p class="text-ui font-medium text-text">Call in progress <span class="font-mono text-caption text-text-2">· {clock(live.startedAt, now)}</span></p>
			<p class="truncate text-caption text-text-3">{people.length ? `${names} ${people.length === 1 ? 'is' : 'are'} in the call` : 'Nobody is in the call right now'}</p>
		{:else if record.endedAt}
			<p class="text-ui font-medium text-text">Call ended <span class="font-mono text-caption text-text-2">· {length(record.durationSec ?? 0)}</span></p>
			<p class="truncate text-caption text-text-3">{names || 'Nobody joined'}</p>
		{:else}
			<p class="text-ui font-medium text-text">Call ended</p>
		{/if}
	</div>
	{#if live}
		<span class="hidden -space-x-1 sm:flex" aria-hidden="true">
			{#each people.slice(0, 4) as p (p.id)}<Person name={p.name} src={p.avatarUrl} hideName />{/each}
		</span>
		{#if mine}
			<span class="shrink-0 text-caption font-medium text-text-2">You're in</span>
		{:else}
			<button
				type="button"
				onclick={() => startOrJoinCall(channelId)}
				disabled={busy}
				class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded-sm bg-accent px-2.5 text-caption font-medium text-accent-ink disabled:opacity-60"
			>
				{#if busy}<LoaderCircle size={13} class="animate-spin motion-reduce:animate-none" />{/if}
				Join
			</button>
		{/if}
	{/if}
</div>
