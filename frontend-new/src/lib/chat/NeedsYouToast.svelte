<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { Bell } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { CREW } from '$lib/ds/agents/crew';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { crewOf } from '$lib/adapters/shell';
	import { topLayer } from '$lib/ds/overlays/topLayer';
	import { newNeedsYou, type NeedsYou } from './needsYou';

	type Props = {
		changes: number;
		openChat: string | null;
		titleOf: (sessionId: string) => string;
		onopen: (sessionId: string) => void;
	};
	let { changes, openChat, titleOf, onopen }: Props = $props();

	const seen = new Set<string>();
	let shown = $state<NeedsYou | null>(null);
	let focused = $state(false);
	let ready = false;

	async function look(announce: boolean) {
		const response = await fetch('/chat/needs-you').catch(() => null);
		if (!response?.ok) return;
		const items = (await response.json()) as NeedsYou[];
		const fresh = newNeedsYou(seen, items, openChat);
		for (const item of items) seen.add(item.key);
		if (announce && fresh[0]) shown = fresh[0];
	}

	onMount(() => {
		void look(false).then(() => (ready = true));
	});
	$effect(() => {
		void changes;
		untrack(() => ready && void look(true));
	});
	$effect(() => {
		if (!shown || focused) return;
		const timer = setTimeout(() => (shown = null), 6000);
		return () => clearTimeout(timer);
	});

	const agentName = (type: string) =>
		CREW.find((member) => member.id === crewOf(type))?.name ?? type.charAt(0).toUpperCase() + type.slice(1);
</script>

{#if shown}
	{@const item = shown}
	<div class="contents">
		<div
			{@attach topLayer}
			popover="manual"
			class="nyt-wrap"
			onfocusin={() => (focused = true)}
			onfocusout={() => (focused = false)}
		>
			<div class="nyt-card" role="status">
				<span class="nyt-ic" aria-hidden="true">
					<Icon icon={Bell} size={16} />
				</span>
				<span class="nyt-title">
					{m.phone_notify_toast({ chat: titleOf(item.sessionId), agent: agentName(item.agent) })}
				</span>
				<button
					type="button"
					class="nyt-act"
					onclick={() => {
						const sessionId = item.sessionId;
						shown = null;
						onopen(sessionId);
					}}
				>
					{m.notification_open()}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.nyt-wrap {
		position: fixed;
		inset-inline: 14px;
		top: calc(10px + env(safe-area-inset-top, 0px));
		bottom: auto;
		margin: 0;
		width: auto;
		overflow: visible;
		border: 0;
		background: transparent;
		padding: 0;
	}

	.nyt-card {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 46px;
		padding: 10px 12px;
		border-radius: 16px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 42%, var(--nv-border-strong));
		background: color-mix(in oklab, var(--nv-elevated) 92%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.nyt-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.nyt-title {
		flex: 1;
		min-width: 0;
		font-size: 13.5px;
		font-weight: 500;
		line-height: 1.35;
		color: var(--nv-text);
	}

	.nyt-act {
		flex-shrink: 0;
		min-height: 32px;
		padding: 0 12px;
		border: 0;
		border-radius: 999px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 12.5px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
	}
</style>
