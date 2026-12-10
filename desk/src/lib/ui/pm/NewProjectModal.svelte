<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Lock, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { normalizeProjectKey, PROJECT_COLOR_STYLES, PROJECT_STATUS_META } from '$lib/domain/projects';
	import { PROJECT_COLORS, PROJECT_ICONS, PROJECT_STATUSES, type ProjectColor, type ProjectStatus } from '$lib/domain/types';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import { api, FieldErrors, ui } from '../client.svelte';
	import type { Workspace } from '../ws';
	import ProjectIcon from './ProjectIcon.svelte';

	const ws = $derived(page.data.ws as Workspace);
	const pm = $derived(page.data.pm as ProjectsWorkspace);
	const meId = $derived(page.data.user?.memberId ?? null);

	let name = $state('');
	let key = $state('');
	let keyTouched = $state(false);
	let description = $state('');
	let icon = $state<string>('folder-kanban');
	let color = $state<ProjectColor>('mint');
	let status = $state<ProjectStatus>('in_progress');
	let teamId = $state<number | null>(null);
	let leadId = $state<number | null>(null);
	let dueDate = $state('');
	let isPrivate = $state(false);
	let errors = $state<Record<string, string>>({});
	const otherErrors = $derived(
		Object.entries(errors)
			.filter(([k]) => k !== 'name' && k !== 'key')
			.map(([, v]) => v)
			.join(' '),
	);
	let saving = $state(false);

	$effect.pre(() => {
		if (!ui.newProject) return;
		name = '';
		key = '';
		keyTouched = false;
		description = '';
		icon = 'folder-kanban';
		color = 'mint';
		status = 'in_progress';
		teamId = null;
		leadId = meId;
		dueDate = '';
		isPrivate = false;
		errors = {};
	});

	function onNameInput(val: string) {
		name = val;
		if (!keyTouched) {
			const words = val.trim().split(/\s+/).filter(Boolean);
			const auto = words.length > 1 ? words.map((w) => w[0]).join('') : val.slice(0, 3);
			key = normalizeProjectKey(auto);
		}
	}

	function close() {
		ui.newProject = false;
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
			const created = await api<{ key: string }>(
				'POST',
				'/api/projects',
				{
					key: normalizeProjectKey(key),
					name,
					description,
					icon,
					color,
					status,
					teamId,
					leadId,
					dueDate: dueDate || null,
					isPrivate,
				},
				`Created project ${normalizeProjectKey(key)}`,
			);
			close();
			goto(`/projects/${created.key}`);
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}
</script>

{#if ui.newProject}
	<dialog
		use:modal
		aria-label="New project"
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto w-[min(560px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<form onsubmit={submit} class="flex flex-col">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<ProjectIcon {icon} {color} size="sm" />
					<h2 class="text-ui font-semibold">New project</h2>
				</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<div class="flex flex-col gap-4 p-5">
				<div class="grid gap-3 sm:grid-cols-[minmax(0,1fr)_120px]">
					<div>
						<label for="np-name" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Project name</label>
						<input
							id="np-name"
							value={name}
							oninput={(e) => onNameInput((e.currentTarget as HTMLInputElement).value)}
							placeholder="e.g. Mobile App, Design System"
							class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent"
						/>
						{#if errors.name}<p class="mt-1 text-caption text-danger">{errors.name}</p>{/if}
					</div>
					<div>
						<label for="np-key" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Key</label>
						<input
							id="np-key"
							value={key}
							oninput={(e) => {
								keyTouched = true;
								key = normalizeProjectKey((e.currentTarget as HTMLInputElement).value);
							}}
							placeholder="MOB"
							maxlength="10"
							class="h-9 w-full rounded-sm border border-border bg-bg px-3 font-mono text-ui uppercase outline-none focus:border-accent"
						/>
						{#if errors.key}<p class="mt-1 text-caption text-danger">{errors.key}</p>{/if}
					</div>
				</div>

				<div>
					<label for="np-desc" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Description</label>
					<textarea
						id="np-desc"
						bind:value={description}
						rows="2"
						placeholder="What this project delivers and why it matters"
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 text-ui outline-none focus:border-accent"
					></textarea>
				</div>

				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label for="np-status" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Status</label>
						<select id="np-status" bind:value={status} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							{#each PROJECT_STATUSES as st (st)}
								<option value={st}>{PROJECT_STATUS_META[st].label}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="np-team" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Team</label>
						<select id="np-team" bind:value={teamId} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							<option value={null}>No team</option>
							{#each pm?.teams ?? [] as tm (tm.id)}
								<option value={tm.id}>{tm.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="np-lead" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Lead</label>
						<select id="np-lead" bind:value={leadId} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent">
							<option value={null}>Unassigned</option>
							{#each ws.members.filter((m) => m.active) as m (m.id)}
								<option value={m.id}>{m.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="np-due" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Target date</label>
						<input id="np-due" type="date" bind:value={dueDate} class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent" />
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

			<div class="flex items-center justify-end gap-2 border-t border-border px-4 py-3">
				{#if otherErrors}<p class="mr-auto text-caption text-danger" role="alert">{otherErrors}</p>{/if}
				<Button variant="ghost" label="Cancel" onclick={close} />
				<Button type="submit" label={saving ? 'Creating…' : 'Create project'} disabled={saving} />
			</div>
		</form>
	</dialog>
{/if}
