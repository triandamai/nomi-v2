<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Hash, Lock, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { slugifyChannel } from '$lib/domain/chat';
	import type { ChatChannelSummary, Member } from '$lib/domain/types';
	import { toast } from '$lib/ui/client.svelte';
	import { chatUi, refreshChatOverview } from './chat.svelte';

	const members = $derived((page.data.ws?.members ?? []) as Member[]);
	const meId = $derived((page.data.user?.memberId ?? null) as number | null);

	let name = $state('');
	let topic = $state('');
	let kind = $state<'public' | 'private'>('public');
	let selectedMembers = $state<number[]>([]);
	let saving = $state(false);
	let err = $state('');

	const slugPreview = $derived(slugifyChannel(name) || 'channel-name');

	function reset() {
		name = '';
		topic = '';
		kind = 'public';
		selectedMembers = meId ? [meId] : [];
		err = '';
	}

	$effect(() => {
		if (chatUi.newChannelModal) reset();
	});

	function toggleMember(id: number) {
		if (selectedMembers.includes(id)) selectedMembers = selectedMembers.filter((m) => m !== id);
		else selectedMembers = [...selectedMembers, id];
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!name.trim()) return (err = 'Channel name is required.');
		saving = true;
		err = '';
		try {
			const res = await fetch('/api/chat/channels', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					name: name.trim(),
					topic: topic.trim(),
					kind,
					memberIds: kind === 'private' ? selectedMembers : [],
				}),
			});
			const json = (await res.json().catch(() => ({}))) as { channel?: ChatChannelSummary; message?: string; errors?: Record<string, string> };
			if (!res.ok || !json.channel) {
				err = json.errors?.name ?? json.message ?? 'Could not create channel.';
				return;
			}
			chatUi.newChannelModal = false;
			await refreshChatOverview();
			toast(`Created #${json.channel.name}`);
			goto(`/chat/${json.channel.id}`);
		} finally {
			saving = false;
		}
	}
</script>

{#if chatUi.newChannelModal}
	<div class="fixed inset-0 z-50 flex items-center justify-center bg-overlay p-4">
		<div role="dialog" aria-label="Create channel" class="w-full max-w-md overflow-hidden rounded-md border border-border-strong bg-surface shadow-float">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<h2 class="text-ui font-semibold">Create a channel</h2>
				<button type="button" onclick={() => (chatUi.newChannelModal = false)} class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text" aria-label="Close">
					<X size={15} />
				</button>
			</div>

			<form onsubmit={submit} class="flex flex-col gap-4 p-4">
				<div>
					<label for="new-ch-name" class="mb-1 block text-caption font-medium text-text-2">Channel name</label>
					<div class="flex items-center gap-2 rounded-sm border border-border bg-bg px-2.5 py-2 focus-within:border-accent">
						{#if kind === 'private'}<Lock size={14} class="text-text-3" />{:else}<Hash size={14} class="text-text-3" />{/if}
						<input
							id="new-ch-name"
							bind:value={name}
							placeholder="e.g. design-review, doku-launch"
							class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3"
						/>
					</div>
					<p class="mt-1 font-mono text-label text-text-3">#{slugPreview}</p>
				</div>

				<div>
					<label for="new-ch-topic" class="mb-1 block text-caption font-medium text-text-2">Topic <span class="text-text-3">(optional)</span></label>
					<input
						id="new-ch-topic"
						bind:value={topic}
						placeholder="What is this channel for?"
						class="w-full rounded-sm border border-border bg-bg px-2.5 py-2 text-ui outline-none placeholder:text-text-3 focus:border-accent"
					/>
				</div>

				<div>
					<span class="mb-1.5 block text-caption font-medium text-text-2">Visibility</span>
					<div class="grid grid-cols-2 gap-2">
						<button
							type="button"
							onclick={() => (kind = 'public')}
							class={['flex items-start gap-2 rounded-sm border p-2.5 text-left transition-colors', kind === 'public' ? 'border-accent bg-accent-bg/20 text-text' : 'border-border bg-bg text-text-2 hover:border-border-strong']}
						>
							<Hash size={14} class="mt-0.5 shrink-0" />
							<span>
								<span class="block text-caption font-medium">Public</span>
								<span class="block text-label text-text-3">Everyone on Nomi can join</span>
							</span>
						</button>
						<button
							type="button"
							onclick={() => (kind = 'private')}
							class={['flex items-start gap-2 rounded-sm border p-2.5 text-left transition-colors', kind === 'private' ? 'border-accent bg-accent-bg/20 text-text' : 'border-border bg-bg text-text-2 hover:border-border-strong']}
						>
							<Lock size={14} class="mt-0.5 shrink-0" />
							<span>
								<span class="block text-caption font-medium">Private</span>
								<span class="block text-label text-text-3">Invited members only</span>
							</span>
						</button>
					</div>
				</div>

				{#if kind === 'private'}
					<div>
						<span class="mb-1.5 block text-caption font-medium text-text-2">Members</span>
						<div class="flex flex-wrap gap-1.5">
							{#each members.filter((m) => m.active) as m (m.id)}
								{@const picked = selectedMembers.includes(m.id)}
								<button
									type="button"
									onclick={() => toggleMember(m.id)}
									class={['rounded-full border px-2.5 py-1 text-caption transition-colors', picked ? 'border-accent bg-accent-bg/30 font-medium text-text' : 'border-border bg-bg text-text-3 hover:text-text']}
								>
									{m.name}
								</button>
							{/each}
						</div>
					</div>
				{/if}

				{#if err}
					<p class="text-caption text-danger">{err}</p>
				{/if}

				<div class="flex items-center justify-end gap-2 border-t border-border pt-3">
					<Button type="button" variant="ghost" label="Cancel" onclick={() => (chatUi.newChannelModal = false)} />
					<Button type="submit" label={saving ? 'Creating…' : 'Create channel'} disabled={saving} />
				</div>
			</form>
		</div>
	</div>
{/if}
