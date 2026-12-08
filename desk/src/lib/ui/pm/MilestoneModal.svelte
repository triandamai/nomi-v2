<script lang="ts">
	import { page } from '$app/state';
	import { Diamond, Trash2, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import { api, FieldErrors, ui } from '$lib/ui/client.svelte';

	const pm = $derived(page.data.pm as ProjectsWorkspace);
	const editing = $derived(ui.milestone?.milestone ?? null);
	const project = $derived(ui.milestone ? (pm?.projects ?? []).find((p) => p.id === ui.milestone!.projectId) ?? null : null);

	let name = $state('');
	let dueDate = $state('');
	let done = $state(false);
	let errors = $state<Record<string, string>>({});
	let saving = $state(false);
	let confirmDelete = $state(false);

	const otherErrors = $derived(
		Object.entries(errors)
			.filter(([k]) => k !== 'name' && k !== 'dueDate')
			.map(([, v]) => v)
			.join(' '),
	);

	$effect.pre(() => {
		const m = ui.milestone;
		if (!m) return;
		name = m.milestone?.name ?? '';
		dueDate = m.milestone?.dueDate ?? m.dueDate ?? '';
		done = m.milestone?.status === 'done';
		errors = {};
		confirmDelete = false;
	});

	function close() {
		ui.milestone = null;
	}

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function submit(e?: Event) {
		e?.preventDefault();
		if (!project || saving) return;
		errors = {};
		if (!name.trim()) errors.name = 'Milestone name is required.';
		if (!dueDate) errors.dueDate = 'Pick a due date.';
		if (Object.keys(errors).length) return;
		saving = true;
		try {
			const payload = { name: name.trim(), dueDate, status: done ? 'done' : 'open' };
			if (editing) {
				await api('PATCH', `/api/projects/${project.id}/milestones/${editing.id}`, payload, `Saved ${payload.name}`);
			} else {
				await api('POST', `/api/projects/${project.id}/milestones`, payload, `Added milestone ${payload.name}`);
			}
			close();
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!project || !editing) return;
		await api('DELETE', `/api/projects/${project.id}/milestones/${editing.id}`, undefined, `Deleted ${editing.name}`);
		close();
	}
</script>

{#if ui.milestone && project}
	<dialog
		use:modal
		aria-label={editing ? `Edit milestone ${editing.name}` : 'New milestone'}
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto w-[min(440px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<form onsubmit={submit} class="flex flex-col" novalidate>
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<Diamond size={14} class="text-accent" />
					<h2 class="text-ui font-semibold">{editing ? 'Edit milestone' : 'New milestone'}</h2>
					<span class="font-mono text-label text-text-3">{project.key}</span>
				</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<div class="flex flex-col gap-4 p-5">
				<div>
					<label for="ms-name" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Name</label>
					<!-- svelte-ignore a11y_autofocus -->
					<input
						id="ms-name"
						bind:value={name}
						autofocus
						maxlength="140"
						placeholder="e.g. Public beta, Go Live"
						aria-invalid={errors.name ? 'true' : undefined}
						class="h-9 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent"
					/>
					{#if errors.name}<p class="mt-1 text-caption text-danger">{errors.name}</p>{/if}
				</div>
				<div>
					<label for="ms-due" class="mb-1 block font-mono text-label tracking-label text-text-3 uppercase">Due date</label>
					<input
						id="ms-due"
						type="date"
						bind:value={dueDate}
						aria-invalid={errors.dueDate ? 'true' : undefined}
						class="h-9 w-full rounded-sm border border-border bg-bg px-2.5 text-ui outline-none focus:border-accent"
					/>
					{#if errors.dueDate}<p class="mt-1 text-caption text-danger">{errors.dueDate}</p>{/if}
				</div>
				{#if editing}
					<label class="flex cursor-pointer items-center gap-2.5 rounded-sm border border-border bg-bg px-3 py-2.5 text-caption">
						<input type="checkbox" bind:checked={done} class="size-4 accent-accent" />
						<span>Reached — mark this milestone done</span>
					</label>
				{/if}
			</div>

			<div class="flex items-center justify-end gap-2 border-t border-border px-4 py-3">
				{#if editing}
					{#if confirmDelete}
						<span class="mr-auto text-caption text-text-2">Delete “{editing.name}”?</span>
						<Button variant="ghost" label="Keep" onclick={() => (confirmDelete = false)} />
						<Button variant="danger" label="Delete" onclick={remove} />
					{:else}
						<span class="mr-auto"><Button variant="ghost-danger" label="Delete" iconStart={Trash2} onclick={() => (confirmDelete = true)} /></span>
					{/if}
				{/if}
				{#if !confirmDelete}
					{#if otherErrors}<p class="mr-auto text-caption text-danger" role="alert">{otherErrors}</p>{/if}
					<Button variant="ghost" label="Cancel" onclick={close} />
					<Button type="submit" label={saving ? 'Saving…' : editing ? 'Save' : 'Add milestone'} disabled={saving} />
				{/if}
			</div>
		</form>
	</dialog>
{/if}
