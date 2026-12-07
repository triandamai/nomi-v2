<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Check, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { ChatChannelSummary, Member } from '$lib/domain/types';
	import { chatUi, refreshChatOverview } from './chat.svelte';

	const members = $derived((page.data.ws?.members ?? []) as Member[]);
	const meId = $derived((page.data.user?.memberId ?? null) as number | null);
	const onlineSet = $derived(new Set(chatUi.overview.onlineMemberIds));

	let selected = $state<number[]>([]);
	let saving = $state(false);

	$effect(() => {
		if (chatUi.newDmModal) selected = [];
	});

	function toggle(id: number) {
		if (selected.includes(id)) selected = selected.filter((x) => x !== id);
		else selected = [...selected, id];
	}

	async function startDm() {
		if (!selected.length) return;
		saving = true;
		try {
			const res = await fetch('/api/chat/dm', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ memberIds: selected }),
			});
			if (res.ok) {
				const json = (await res.json()) as { channel: ChatChannelSummary };
				chatUi.newDmModal = false;
				await refreshChatOverview();
				goto(`/chat/${json.channel.id}`);
			}
		} finally {
			saving = false;
		}
	}
</script>

{#if chatUi.newDmModal}
	<div class="fixed inset-0 z-50 flex items-center justify-center bg-overlay p-4">
		<div role="dialog" aria-label="New direct message" class="w-full max-w-sm overflow-hidden rounded-md border border-border-strong bg-surface shadow-float">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<h2 class="text-ui font-semibold">New direct message</h2>
				<button type="button" onclick={() => (chatUi.newDmModal = false)} class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text" aria-label="Close">
					<X size={15} />
				</button>
			</div>

			<div class="flex flex-col gap-1 p-3">
				<p class="px-1.5 pb-1 text-caption text-text-3">Pick one teammate for a 1:1 DM, or several for a group DM.</p>
				{#each members.filter((m) => m.active) as m (m.id)}
					{@const picked = selected.includes(m.id)}
					<button
						type="button"
						onclick={() => toggle(m.id)}
						class={['flex items-center gap-2.5 rounded-sm px-2.5 py-2 text-left transition-colors', picked ? 'bg-accent-bg/25 text-text' : 'text-text-2 hover:bg-surface-2']}
					>
						<span class="relative inline-flex size-6 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-label font-semibold text-text">
							{m.name.slice(0, 1).toUpperCase()}
							{#if onlineSet.has(m.id)}
								<span class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full border border-surface bg-accent"></span>
							{/if}
						</span>
						<span class="min-w-0 flex-1 truncate text-ui">
							{m.name}{#if m.id === meId} <span class="text-caption text-text-3">(Notes to self)</span>{/if}
						</span>
						{#if picked}<Check size={14} class="text-accent" />{/if}
					</button>
				{/each}
			</div>

			<div class="flex items-center justify-end gap-2 border-t border-border px-4 py-3">
				<Button type="button" variant="ghost" label="Cancel" onclick={() => (chatUi.newDmModal = false)} />
				<Button type="button" label={saving ? 'Opening…' : selected.length > 1 ? `Start group (${selected.length})` : 'Open DM'} disabled={!selected.length || saving} onclick={startDm} />
			</div>
		</div>
	</div>
{/if}
