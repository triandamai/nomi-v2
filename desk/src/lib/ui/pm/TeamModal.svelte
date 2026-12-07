<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Trash2, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { TEAM_ICONS } from '$lib/domain/types';
	import { api, FieldErrors, ui } from '../client.svelte';
	import type { Workspace } from '../ws';
	import TeamIcon from './TeamIcon.svelte';

	const ws = $derived(page.data.ws as Workspace);
	const editing = $derived(ui.teamModal?.team ?? null);

	let name = $state('');
	let description = $state('');
	let icon = $state<string>('users');
	let memberIds = $state<number[]>([]);
	let errors = $state<Record<string, string>>({});
	let saving = $state(false);
	let confirmDelete = $state(false);

	$effect.pre(() => {
		if (!ui.teamModal) return;
		const t = ui.teamModal.team;
		name = t?.name ?? '';
		description = t?.description ?? '';
		icon = t?.icon ?? 'users';
		memberIds = t ? [...t.memberIds] : [];
		errors = {};
		confirmDelete = false;
	});

	function toggleMember(id: number) {
		memberIds = memberIds.includes(id) ? memberIds.filter((x) => x !== id) : [...memberIds, id];
	}

	function close() {
		ui.teamModal = null;
	}

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function submit(e?: Event) {
		e?.preventDefault();
		if (saving) return;
		saving = true;
		errors = {};
		try {
			if (editing) {
				await api('PATCH', `/api/teams/${editing.id}`, { name: name.trim(), description, icon, memberIds }, `Updated ${name.trim()}`);
				close();
			} else {
				const created = await api<{ slug: string }>(
					'POST',
					'/api/teams',
					{ name: name.trim(), description, icon, memberIds },
					`Created team ${name.trim()}`,
				);
				close();
				goto(`/teams/${created.slug}`);
			}
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}

	async function removeTeam() {
		if (!editing) return;
		const slug = editing.slug;
		await api('DELETE', `/api/teams/${editing.id}`, undefined, `Deleted ${editing.name}`);
		close();
		if (page.url.pathname === `/teams/${slug}`) goto('/projects');
	}
</script>

{#if ui.teamModal}
	<dialog
		use:modal
		aria-label={editing ? `Edit team ${editing.name}` : 'New team'}
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto w-[min(520px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<form onsubmit={submit} class="flex flex-col">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div class="flex items-center gap-2.5">
					<TeamIcon {icon} boxed size={16} />
					<h2 class="text-ui font-semibold">{editing ? 'Edit team' : 'New team'}</h2>
				</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<div class="flex flex-col gap-4 p-5">
				<div>
					<label for="tm-name" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Team name</label>
					<input id="tm-name" bind:value={name} placeholder="e.g. Design, Engineering, Growth" class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
					{#if errors.name}<p class="mt-1 text-caption text-danger">{errors.name}</p>{/if}
				</div>

				<div>
					<label for="tm-desc" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Description</label>
					<input id="tm-desc" bind:value={description} placeholder="What this team owns" class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
				</div>

				<div>
					<span class="mb-1.5 block font-mono text-label tracking-label text-text-3 uppercase">Icon</span>
					<div class="flex flex-wrap gap-1.5">
						{#each TEAM_ICONS as ic (ic)}
							<button
								type="button"
								onclick={() => (icon = ic)}
								class={[
									'inline-flex size-8 items-center justify-center rounded-sm border transition-colors',
									icon === ic ? 'border-accent bg-accent-bg text-accent' : 'border-border bg-bg text-text-2 hover:border-border-strong hover:text-text',
								]}
							>
								<TeamIcon icon={ic} size={15} />
							</button>
						{/each}
					</div>
				</div>

				<div>
					<span class="mb-1.5 block font-mono text-label tracking-label text-text-3 uppercase">Members</span>
					<div class="grid grid-cols-2 gap-1.5">
						{#each ws.members.filter((m) => m.active) as m (m.id)}
							<label class="flex cursor-pointer items-center gap-2 rounded-sm border border-border bg-bg px-2.5 py-1.5 text-caption hover:border-border-strong">
								<input type="checkbox" checked={memberIds.includes(m.id)} onchange={() => toggleMember(m.id)} class="accent-accent" />
								<span class="truncate text-text">{m.name}</span>
							</label>
						{/each}
					</div>
				</div>
			</div>

			<div class="flex items-center justify-between gap-2 border-t border-border px-4 py-3">
				<div>
					{#if editing}
						{#if confirmDelete}
							<div class="flex items-center gap-2 text-caption">
								<Button variant="danger" label="Delete team" onclick={removeTeam} />
								<button type="button" onclick={() => (confirmDelete = false)} class="text-text-3 hover:text-text">Keep</button>
							</div>
						{:else}
							<button type="button" onclick={() => (confirmDelete = true)} class="inline-flex items-center gap-1 text-caption text-text-3 hover:text-danger">
								<Trash2 size={13} /> Delete
							</button>
						{/if}
					{/if}
				</div>
				<div class="flex items-center gap-2">
					<Button variant="ghost" label="Cancel" onclick={close} />
					<Button type="submit" label={saving ? 'Saving…' : editing ? 'Save changes' : 'Create team'} disabled={saving} />
				</div>
			</div>
		</form>
	</dialog>
{/if}
