<script lang="ts">
	import { LoaderCircle, Phone } from '@lucide/svelte';
	import type { Member } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { chatUi } from './chat.svelte';
	import { callIn, callUi, startOrJoinCall } from './call.svelte';

	let { channelId, members }: { channelId: number; members: Member[] } = $props();

	const live = $derived(callIn(channelId));
	const mine = $derived(callUi.active?.channelId === channelId);
	const busy = $derived(callUi.busyChannelId === channelId);
	const people = $derived((live?.participantIds ?? []).map((id) => members.find((m) => m.id === id)).filter((m): m is Member => !!m));
</script>

{#if chatUi.overview.callsEnabled}
	{#if mine}
		<button
			type="button"
			onclick={() => {
				callUi.popped = false;
				callUi.minimized = false;
			}}
			class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-accent/60 bg-accent/15 px-2 text-caption font-medium text-text"
		>
			<span class="size-1.5 rounded-full bg-accent"></span>
			In call
		</button>
	{:else if live}
		<button
			type="button"
			onclick={() => startOrJoinCall(channelId)}
			disabled={busy}
			class="inline-flex h-7 items-center gap-1.5 rounded-sm bg-accent px-2 text-caption font-medium text-accent-ink disabled:opacity-60"
		>
			{#if busy}<LoaderCircle size={13} class="animate-spin motion-reduce:animate-none" />{:else}<Phone size={13} />{/if}
			<span>Join call</span>
			<span class="font-mono text-label">· {live.participantIds.length}</span>
			<span class="hidden -space-x-1 sm:flex" aria-hidden="true">
				{#each people.slice(0, 3) as p (p.id)}<Person name={p.name} src={p.avatarUrl} hideName />{/each}
			</span>
		</button>
	{:else}
		<button
			type="button"
			onclick={() => startOrJoinCall(channelId)}
			disabled={busy}
			title="Start a call"
			class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 hover:border-border-strong hover:text-text disabled:opacity-60"
		>
			{#if busy}<LoaderCircle size={13} class="animate-spin motion-reduce:animate-none" />{:else}<Phone size={13} />{/if}
			<span class="sr-only sm:not-sr-only">{busy ? 'Starting…' : 'Call'}</span>
		</button>
	{/if}
{/if}
