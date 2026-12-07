<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Archive, Lock, Trash2, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { PROJECT_COLOR_STYLES, PROJECT_STATUS_META } from '$lib/domain/projects';
	import { PROJECT_COLORS, PROJECT_ICONS, PROJECT_STATUSES, type ProjectColor, type ProjectStatus } from '$lib/domain/types';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import { api, FieldErrors, ui } from '../client.svelte';
	import type { Workspace } from '../ws';
	import ProjectIcon from './ProjectIcon.svelte';

	const ws = $derived(page.data.ws as Workspace);
	const pm = $derived(page.data.pm as ProjectsWorkspace);
	const project = $derived(ui.editProject);

	let name = $state('');
	let description = $state('');
	let icon = $state<string>('folder-kanban');
	let color = $state<ProjectColor>('mint');
	let status = $state<ProjectStatus>('in_progress');
	let teamId = $state<number | null>(null);
	let leadId = $state<number | null>(null);
	let startDate = $state('');
	let dueDate = $state('');
	let isPrivate = $state(false);
	let errors = $state<Record<string, string>>({});
	let saving = $state(false);
	let confirmDelete = $state(false);

	$effect.pre(() => {
		const p = ui.editProject;
		if (!p) return;
		name = p.name;
		description = p.description;
		icon = p.icon;
		color = p.color;
		status = p.status;
		teamId = p.teamId;
		leadId = p.leadId;
		startDate = p.startDate ?? '';
		dueDate = p.dueDate ?? '';
		isPrivate = p.isPrivate;
		errors = {};
		confirmDelete = false;
	});

	function close() {
		ui.editProject = null;
	}

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function submit(e?: Event) {
		e?.preventDefault();
		if (!project || saving) return;
		saving = true;
		errors = {};
		try {
			await api(
				'PATCH',
				`/api/projects/${project.id}`,
				{
					name: name.trim(),
					description,
					icon,
					color,
					status,
					teamId,
					leadId,
					startDate: startDate || null,
					dueDate: dueDate || null,
					isPrivate,
				},
				`Saved ${name.trim() || project.name}`,
			);
			close();
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}

	async function deleteProj() {
		if (!project) return;
		const key = project.key;
		await api('DELETE', `/api/projects/${project.id}`, undefined, `Deleted ${key}`);
		close();
		if (page.url.pathname.startsWith(`/projects/${key}`)) goto('/projects');
	}
</script>

{#if project}
	<dialog
		use:modal
		aria-label="Edit project {project.name}"
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto w-[min(560px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<form onsubmit={submit} class="flex flex-col">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<ProjectIcon {icon} {color} size="sm" />
					<h2 class="text-ui font-semibold">Edit project</h2>
					<span class="font-mono text-label text-text-3">{project.key}</span>
				</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<div class="flex flex-col gap-4 p-5">
				<div>
					<label for="ep-name" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Project name</label>
					<input
						id="ep-name"
						bind:value={name}
						placeholder="Project name"
						class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent"
					/>
					{#if errors.name}<p class="mt-1 text-caption text-danger">{errors.name}</p>{/if}
				</div>

				<div>
					<label for="ep-desc" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Description</label>
					<textarea
						id="ep-desc"
						bind:value={description}
						rows="2"
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 text-ui outline-none focus:border-accent"
					></textarea>
				</div>

				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label for="ep-status" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Status</label>
						<select id="ep-status" bind:value={status} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							{#each PROJECT_STATUSES as st (st)}
								<option value={st}>{PROJECT_STATUS_META[st].label}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="ep-lead" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Lead</label>
						<select id="ep-lead" bind:value={leadId} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							<option value={null}>Unassigned</option>
							{#each ws.members.filter((m) => m.active) as m (m.id)}
								<option value={m.id}>{m.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="ep-team" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Team</label>
						<select id="ep-team" bind:value={teamId} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							<option value={null}>No team</option>
							{#each pm?.teams ?? [] as tm (tm.id)}
								<option value={tm.id}>{tm.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="ep-start" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Start date</label>
						<input id="ep-start" type="date" bind:value={startDate} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent" />
					</div>
					<div>
						<label for="ep-due" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Target date</label>
						<input id="ep-due" type="date" bind:value={dueDate} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent" />
					</div>
				</div>

				<div>
					<span class="mb-1.5 block font-mono text-label tracking-label text-text-3 uppercase">Icon & color</span>
					<div class="flex flex-wrap items-center gap-1.5">
						{#each PROJECT_COLORS as c (c)}
							<button
								type="button"
								aria-label={c}
								onclick={() => (color = c)}
								class={[
									'flex size-6 items-center justify-center rounded-full border transition-transform',
									color === c ? 'scale-110 border-text' : 'border-transparent hover:scale-105',
								]}
							>
								<span class={['size-3.5 rounded-full', PROJECT_COLOR_STYLES[c].dot]}></span>
							</button>
						{/each}
					</div>
					<div class="mt-2.5 flex flex-wrap gap-1.5">
						{#each PROJECT_ICONS as ic (ic)}
							<button
								type="button"
								onclick={() => (icon = ic)}
								class={[
									'rounded-sm border p-1 transition-colors',
									icon === ic ? 'border-accent bg-accent-bg' : 'border-border hover:border-border-strong',
								]}
							>
								<ProjectIcon icon={ic} {color} size="xs" />
							</button>
						{/each}
					</div>
				</div>

				<label class="flex cursor-pointer items-center gap-2.5 rounded-sm border border-border bg-bg px-3 py-2 text-caption">
					<input type="checkbox" bind:checked={isPrivate} class="accent-accent" />
					<Lock size={13} class="text-text-3" />
					<span class="text-text-2">Private project (visible only to project members & admins)</span>
				</label>
			</div>

			<div class="flex flex-wrap items-center justify-between gap-2 border-t border-border px-4 py-3">
				<div class="flex items-center gap-2 text-caption">
					<button
						type="button"
						onclick={async () => {
							await api('PATCH', `/api/projects/${project.id}`, { archived: !project.archived }, project.archived ? 'Project restored' : 'Project archived');
							close();
						}}
						class="inline-flex items-center gap-1 text-text-3 hover:text-text"
					>
						<Archive size={13} /> {project.archived ? 'Restore' : 'Archive'}
					</button>
					{#if confirmDelete}
						<Button variant="danger" label="Delete forever" onclick={deleteProj} />
						<button type="button" onclick={() => (confirmDelete = false)} class="text-text-3 hover:text-text">Keep</button>
					{:else}
						<button type="button" onclick={() => (confirmDelete = true)} class="inline-flex items-center gap-1 text-text-3 hover:text-danger">
							<Trash2 size={13} /> Delete
						</button>
					{/if}
				</div>
				<div class="flex items-center gap-2">
					<Button variant="ghost" label="Cancel" onclick={close} />
					<Button type="submit" label={saving ? 'Saving…' : 'Save changes'} disabled={saving} />
				</div>
			</div>
		</form>
	</dialog>
{/if}
