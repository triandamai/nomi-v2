<script lang="ts">
	import { goto } from '$app/navigation';
	import { ChevronDown, ChevronUp, ExternalLink, Maximize2, Minimize2, Phone, PhoneOff } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import type { Member } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { chatUi } from './chat.svelte';
	import { callIn, callLabel, callUi, declineRing, leaveCall, openCallInNewWindow, startOrJoinCall } from './call.svelte';

	let { members }: { members: Member[] } = $props();

	const active = $derived(callUi.active);
	const live = $derived(active ? callIn(active.channelId) : null);
	const label = $derived(active ? callLabel(active.channelId) : '');
	const people = $derived((live?.participantIds ?? []).map((id) => members.find((m) => m.id === id)).filter((m): m is Member => !!m));

	let now = $state(Date.now());
	$effect(() => {
		if (!active) return;
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	function clock(fromIso: string | undefined, at: number) {
		if (!fromIso) return '00:00';
		const s = Math.max(0, Math.floor((at - new Date(fromIso).getTime()) / 1000));
		const h = Math.floor(s / 3600);
		const mm = String(Math.floor((s % 3600) / 60)).padStart(2, '0');
		const ss = String(s % 60).padStart(2, '0');
		return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
	}

	const ring = $derived(callUi.ring);
	const ringFrom = $derived(ring?.fromId ? (members.find((m) => m.id === ring.fromId)?.name ?? 'A teammate') : 'A teammate');
	const switchTo = $derived(callUi.switchTo);
	const ringSubtitle = $derived(ring ? (chatUi.overview.channels.find((c) => c.id === ring.channelId)?.kind === 'dm' ? 'Direct message' : callLabel(ring.channelId)) : '');

	function onKey(e: KeyboardEvent) {
		if (e.key === 'Escape' && callUi.expanded) callUi.expanded = false;
	}
</script>

<svelte:window onkeydown={onKey} />

{#if active}
	<section
		aria-label="Call in {label}"
		class={[
			'fixed z-40 flex flex-col overflow-hidden border border-border-strong bg-surface shadow-lg',
			callUi.expanded
				? 'inset-0 md:inset-6 md:rounded-md'
				: callUi.popped || callUi.minimized
					? 'right-4 bottom-18 left-4 rounded-md md:bottom-4 md:left-auto md:w-[400px]'
					: 'right-0 bottom-14 left-0 h-[70vh] rounded-t-md md:right-4 md:bottom-4 md:left-auto md:h-[min(460px,calc(100vh-6rem))] md:w-[min(600px,calc(100vw-2rem))] md:rounded-md',
		]}
	>
		<header class={['flex h-11 shrink-0 items-center gap-2 px-3', !callUi.minimized && 'border-b border-border']}>
			<span class="relative flex size-2 shrink-0">
				<span class="absolute inset-0 animate-ping rounded-full bg-accent opacity-60 motion-reduce:animate-none"></span>
				<span class="relative size-2 rounded-full bg-accent"></span>
			</span>
			<button type="button" class="min-w-0 truncate text-left text-ui font-medium hover:underline" onclick={() => goto(`/chat/${active.channelId}`)} title="Go to {label}">{label}</button>
			<span class="shrink-0 font-mono text-caption text-text-3" aria-label="Call length">{clock(live?.startedAt, now)}</span>
			<span class="flex shrink-0 -space-x-1" aria-label="{people.length} in call">
				{#each people.slice(0, 4) as p (p.id)}
					<Person name={p.name} src={p.avatarUrl} hideName />
				{/each}
			</span>
			<span class="flex-1"></span>
			{#if !callUi.popped}
				{#if !callUi.expanded}
					<IconButton icon={callUi.minimized ? ChevronUp : ChevronDown} label={callUi.minimized ? 'Show call' : 'Minimize call'} variant="ghost" onclick={() => (callUi.minimized = !callUi.minimized)} />
				{/if}
				<IconButton icon={ExternalLink} label="Open in new window" variant="ghost" onclick={openCallInNewWindow} />
				{#if !callUi.minimized}
					<IconButton icon={callUi.expanded ? Minimize2 : Maximize2} label={callUi.expanded ? 'Shrink call' : 'Expand call'} variant="ghost" onclick={() => (callUi.expanded = !callUi.expanded)} />
				{/if}
			{/if}
			<Button variant="danger" iconStart={PhoneOff} label="Leave" onclick={leaveCall} />
		</header>
		{#if callUi.popped}
			<div class="flex items-center justify-between gap-3 px-3 py-2.5 text-caption text-text-2">
				<span>The call is open in another window.</span>
				<button type="button" class="font-medium text-text underline-offset-2 hover:underline" onclick={() => (callUi.popped = false)}>Bring it back here</button>
			</div>
		{:else}
			{#key active.url}
				<iframe
					title="Call in {label}"
					src={active.url}
					allow="camera; microphone; display-capture; fullscreen; autoplay; clipboard-write"
					class={['w-full bg-bg', callUi.minimized ? 'pointer-events-none absolute h-px w-px opacity-0' : 'min-h-0 flex-1']}
					inert={callUi.minimized}
				></iframe>
			{/key}
		{/if}
	</section>
{/if}

{#if ring}
	<div role="alertdialog" aria-labelledby="ring-title" class="fixed top-16 right-4 left-4 z-50 rounded-md border border-border-strong bg-surface p-4 shadow-lg md:left-auto md:w-80">
		<div class="flex items-center gap-3">
			<Person name={ringFrom} size="md" hideName />
			<div class="min-w-0">
				<p id="ring-title" class="truncate text-ui font-semibold">{ringFrom} is calling you</p>
				<p class="truncate text-caption text-text-3">{ringSubtitle}</p>
			</div>
		</div>
		<div class="mt-3 flex justify-end gap-2">
			<Button variant="secondary" label="Decline" onclick={declineRing} />
			<Button variant="primary" iconStart={Phone} label="Join" loading={callUi.busyChannelId === ring.channelId} onclick={() => startOrJoinCall(ring.channelId)} />
		</div>
	</div>
{/if}

{#if switchTo && active}
	<div role="alertdialog" aria-labelledby="switch-title" class="fixed inset-x-4 top-16 z-50 rounded-md border border-border-strong bg-surface p-4 shadow-lg md:left-1/2 md:w-96 md:-translate-x-1/2">
		<p id="switch-title" class="text-ui font-semibold">Leave the call in {callLabel(active.channelId)}?</p>
		<p class="mt-1 text-caption text-text-3">You can be in one call at a time. Joining {callLabel(switchTo.channelId)} ends your part in this one.</p>
		<div class="mt-3 flex justify-end gap-2">
			<Button variant="secondary" label="Stay" onclick={() => (callUi.switchTo = null)} />
			<Button variant="primary" label="Leave and join" onclick={() => startOrJoinCall(switchTo.channelId, { switching: true })} />
		</div>
	</div>
{/if}
