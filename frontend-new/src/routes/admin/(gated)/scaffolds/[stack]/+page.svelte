<script lang="ts">
	import { FileCode2, Plus, RotateCcw, Trash2 } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import type { AdminScaffoldFile } from '$lib/admin/api';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	let { data, form } = $props();

	const canWrite = $derived(can(data.access, 'projects', 'write'));

	let name = $state('');
	let description = $state('');
	let files = $state<AdminScaffoldFile[]>([]);
	let selectedPath = $state('');
	let newPath = $state('');
	let syncedKey = '';

	$effect(() => {
		if (!data.scaffold.ok) return;
		const tpl = data.scaffold.data;
		const key = `${tpl.stack}:${tpl.updated_at ?? 'default'}:${tpl.files.length}`;
		if (key === syncedKey) return;
		syncedKey = key;
		name = tpl.name;
		description = tpl.description;
		files = tpl.files.map((f) => ({ ...f }));
		selectedPath = tpl.files[0]?.path ?? '';
	});

	const selectedIndex = $derived(files.findIndex((f) => f.path === selectedPath));
	const filesJson = $derived(JSON.stringify(files));

	function addFile() {
		const path = newPath.trim().replace(/^\/+/, '');
		if (!path || files.some((f) => f.path === path)) return;
		files = [...files, { path, content: '' }];
		selectedPath = path;
		newPath = '';
	}

	function removeFile(path: string) {
		if (files.length <= 1) return;
		files = files.filter((f) => f.path !== path);
		if (selectedPath === path) selectedPath = files[0]?.path ?? '';
	}
</script>

{#if data.scaffold.ok}
	<PageHeader
		title={data.scaffold.data.name}
		intro={data.scaffold.data.description}
		meta={data.scaffold.data.stack}
		back={{ href: '/admin/scaffolds', label: m.admin_scaffolds_back() }}
	/>

	<Outcome {form} action="save" done={m.admin_scaffolds_saved()} failed={m.admin_scaffolds_save_failed()} />
	<Outcome {form} action="reset" done={m.admin_scaffolds_reset_done()} failed={m.admin_scaffolds_reset_failed()} />

	<div class="flex flex-col gap-5">
		<div class="flex flex-wrap items-center justify-between gap-3">
			<Tag
				kind={data.scaffold.data.is_custom ? 'go' : 'neutral'}
				label={data.scaffold.data.is_custom ? m.admin_scaffolds_custom() : m.admin_scaffolds_default()}
			/>
			{#if canWrite && data.scaffold.data.is_custom}
				<form method="POST" action="?/reset" use:enhance>
					<Button type="submit" variant="ghost" iconStart={RotateCcw} label={m.admin_scaffolds_reset()} />
				</form>
			{/if}
		</div>

		<form method="POST" action="?/save" use:enhance class="flex flex-col gap-5">
			<input type="hidden" name="files_json" value={filesJson} />

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<label class="flex flex-col gap-1">
					<span class="text-caption font-medium text-text-2">{m.admin_scaffolds_name()}</span>
					<input
						type="text"
						name="name"
						bind:value={name}
						disabled={!canWrite}
						class="h-8.5 rounded-sm bg-bg px-2.5 text-ui text-text outline -outline-offset-1 outline-border-strong focus:outline-accent disabled:opacity-60"
					/>
				</label>
				<label class="flex flex-col gap-1">
					<span class="text-caption font-medium text-text-2">{m.admin_scaffolds_description()}</span>
					<input
						type="text"
						name="description"
						bind:value={description}
						disabled={!canWrite}
						class="h-8.5 rounded-sm bg-bg px-2.5 text-ui text-text outline -outline-offset-1 outline-border-strong focus:outline-accent disabled:opacity-60"
					/>
				</label>
			</div>

			<div class="grid grid-cols-1 gap-4 lg:grid-cols-4">
				<aside class="flex flex-col gap-2 rounded-sm bg-surface p-3 outline -outline-offset-1 outline-border">
					<span class="font-mono text-label tracking-label text-text-3 uppercase">{m.admin_scaffolds_files()}</span>
					<ul class="flex flex-col gap-1">
						{#each files as file (file.path)}
							<li class="flex items-center gap-1">
								<button
									type="button"
									onclick={() => (selectedPath = file.path)}
									class={[
										'flex min-w-0 flex-1 cursor-pointer items-center gap-1.5 rounded-xs px-2 py-1.5 text-left font-mono text-label',
										selectedPath === file.path ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2',
									]}
								>
									<span class="inline-flex shrink-0 text-text-3"><Icon icon={FileCode2} size={13} /></span>
									<span class="truncate">{file.path}</span>
								</button>
								{#if canWrite && files.length > 1}
									<button
										type="button"
										aria-label={m.admin_scaffolds_remove_file()}
										onclick={() => removeFile(file.path)}
										class="inline-flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-danger"
									>
										<Icon icon={Trash2} size={13} />
									</button>
								{/if}
							</li>
						{/each}
					</ul>
					{#if canWrite}
						<div class="mt-2 flex gap-1.5 border-t border-border pt-2">
							<input
								type="text"
								bind:value={newPath}
								placeholder={m.admin_scaffolds_new_path()}
								class="h-7.5 min-w-0 flex-1 rounded-xs bg-bg px-2 font-mono text-label text-text outline -outline-offset-1 outline-border-strong placeholder:text-text-3 focus:outline-accent"
							/>
							<Button type="button" variant="secondary" iconStart={Plus} label={m.admin_scaffolds_add_file()} onclick={addFile} />
						</div>
					{/if}
				</aside>

				<div class="flex flex-col gap-2 lg:col-span-3">
					{#if selectedIndex >= 0}
						<div class="flex items-center justify-between">
							<span class="font-mono text-label text-text-2">{files[selectedIndex].path}</span>
						</div>
						<textarea
							bind:value={files[selectedIndex].content}
							rows="22"
							disabled={!canWrite}
							spellcheck="false"
							class="w-full rounded-sm bg-bg p-3 font-mono text-label text-text outline -outline-offset-1 outline-border-strong focus:outline-accent disabled:opacity-70"
						></textarea>
					{/if}
				</div>
			</div>

			{#if canWrite}
				<div class="flex justify-end border-t border-border pt-3">
					<Button type="submit" label={m.admin_scaffolds_save()} />
				</div>
			{/if}
		</form>
	</div>
{:else}
	<PageHeader title={m.admin_page_scaffolds()} back={{ href: '/admin/scaffolds', label: m.admin_scaffolds_back() }} />
	<LoadFailed title={m.admin_scaffolds_failed()} problem={data.scaffold.problem} />
{/if}
