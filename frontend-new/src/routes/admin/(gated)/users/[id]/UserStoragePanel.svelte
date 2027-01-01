<script lang="ts">
	import { Check, Copy, Download, ExternalLink, FileCode2, FileImage, FileText, FolderOpen, HardDrive, LoaderCircle, Trash2, X } from '@lucide/svelte';
	import { invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AdminUserProject, StorageFileItem, UserStorage } from '$lib/admin/api';
	import { dateTime, formatBytes, full } from '$lib/admin/format';
	import type { Loaded } from '$lib/server/admin';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';

	type Props = {
		userId: string;
		basePath?: string;
		storage: Loaded<UserStorage> | null;
		projects: Loaded<AdminUserProject[]> | null;
		activeCategory: string;
		activeProjectId: string;
		canDeleteFile: boolean;
	};
	let { userId, basePath = '/admin/users', storage, projects, activeCategory, activeProjectId, canDeleteFile }: Props = $props();

	const language = getLocale();
	const MAX_TEXT_PREVIEW_BYTES = 512 * 1024;

	let search = $state('');
	let selected = $state<StorageFileItem | null>(null);
	let previewText = $state<string | null>(null);
	let previewLoading = $state(false);
	let previewError = $state<string | null>(null);
	let copied = $state(false);
	let deleting = $state<StorageFileItem | null>(null);
	let confirmOpen = $state(false);
	let deleteBusy = $state(false);

	const projectList = $derived(projects?.ok ? projects.data : []);

	const filteredItems = $derived.by(() => {
		if (!storage?.ok) return [];
		const q = search.trim().toLowerCase();
		if (!q) return storage.data.items;
		return storage.data.items.filter(
			(item) =>
				item.name.toLowerCase().includes(q) ||
				item.path.toLowerCase().includes(q) ||
				item.storage_key.toLowerCase().includes(q) ||
				(item.project_name?.toLowerCase().includes(q) ?? false),
		);
	});

	const columns: TableColumn<StorageFileItem>[] = [
		{ key: 'name', label: m.admin_user_storage_col_file(), sort: (row) => row.path },
		{ key: 'category', label: m.admin_user_storage_col_category(), phone: false, sort: (row) => row.category },
		{ key: 'size', label: m.admin_user_storage_col_size(), align: 'end', sort: (row) => row.size_bytes },
		{ key: 'updated', label: m.admin_user_storage_col_updated(), phone: false, sort: (row) => row.updated_at ?? '' },
		{ key: 'actions', label: m.admin_col_actions(), align: 'end' },
	];

	function fileUrl(item: StorageFileItem, download = false): string {
		const params = new URLSearchParams({ source: item.source, key: item.storage_key });
		if (download) params.set('download', 'true');
		return `${basePath}/${encodeURIComponent(userId)}/storage/file?${params}`;
	}

	function filterHref(category: string, projectId = ''): string {
		const params = new URLSearchParams({ tab: 'storage' });
		if (category && category !== 'all') params.set('category', category);
		if (projectId) params.set('project', projectId);
		return `${basePath}/${encodeURIComponent(userId)}?${params}`;
	}

	function isImage(ct: string): boolean {
		return ct.startsWith('image/');
	}

	function isAudio(ct: string): boolean {
		return ct.startsWith('audio/');
	}

	function isTextPreviewable(item: StorageFileItem): boolean {
		const ct = item.content_type.toLowerCase();
		if (item.size_bytes > MAX_TEXT_PREVIEW_BYTES) return false;
		return (
			ct.startsWith('text/') ||
			ct.includes('json') ||
			ct.includes('xml') ||
			ct.includes('javascript') ||
			ct.includes('typescript') ||
			ct === 'image/svg+xml'
		);
	}

	function categoryLabel(category: string): string {
		if (category === 'project') return m.admin_user_storage_cat_project();
		if (category === 'asset') return m.admin_user_storage_cat_asset();
		if (category === 'design_artifact') return m.admin_user_storage_cat_design();
		return category;
	}

	function iconFor(item: StorageFileItem) {
		if (isImage(item.content_type)) return FileImage;
		if (item.category === 'project' || item.content_type.includes('javascript') || item.content_type.includes('typescript') || item.content_type.includes('json')) return FileCode2;
		return FileText;
	}

	async function openFile(item: StorageFileItem) {
		selected = item;
		previewText = null;
		previewError = null;
		copied = false;
		if (isImage(item.content_type) || isAudio(item.content_type)) return;
		if (!isTextPreviewable(item)) return;
		previewLoading = true;
		try {
			const response = await fetch(fileUrl(item));
			if (!response.ok) {
				previewError = `${response.status} ${response.statusText}`;
				return;
			}
			previewText = await response.text();
		} catch {
			previewError = m.admin_user_storage_preview_failed();
		} finally {
			previewLoading = false;
		}
	}

	async function copyContent() {
		if (previewText === null) return;
		await navigator.clipboard.writeText(previewText).catch(() => null);
		copied = true;
		setTimeout(() => (copied = false), 1500);
	}

	async function confirmDelete() {
		if (!deleting || deleteBusy) return;
		const target = deleting;
		confirmOpen = false;
		deleteBusy = true;
		try {
			const response = await fetch(fileUrl(target), { method: 'DELETE' });
			if (response.ok) {
				if (selected?.storage_key === target.storage_key && selected?.source === target.source) {
					selected = null;
					previewText = null;
				}
				toasts.show({ kind: 'success', title: m.admin_user_storage_deleted() });
				await invalidateAll();
			} else {
				toasts.show({ kind: 'error', title: m.admin_user_storage_delete_failed() });
			}
		} catch {
			toasts.show({ kind: 'error', title: m.admin_user_storage_delete_failed() });
		} finally {
			deleteBusy = false;
			deleting = null;
		}
	}
</script>

{#if storage?.ok}
	{@const data = storage.data}
	{@const categories = [
		{ id: 'all', label: m.admin_user_storage_cat_all(), count: data.total_files },
		{ id: 'project', label: m.admin_user_storage_cat_projects(), count: data.counts.project },
		{ id: 'asset', label: m.admin_user_storage_cat_assets(), count: data.counts.asset },
		{ id: 'design_artifact', label: m.admin_user_storage_cat_designs(), count: data.counts.design_artifact },
	]}

	<div class="flex flex-wrap items-center justify-between gap-3 rounded-md bg-surface px-4 py-3 outline -outline-offset-1 outline-border">
		<div class="flex flex-wrap items-center gap-2 text-ui">
			<span class="inline-flex text-text-3"><Icon icon={HardDrive} size={15} /></span>
			<span class="font-medium text-text">
				{data.backend === 's3' ? m.admin_user_storage_backend_s3() : m.admin_user_storage_backend_disk()}
			</span>
			{#if data.bucket}
				<Tag kind="neutral" label={data.bucket} />
			{/if}
		</div>
		<div class="flex flex-wrap items-center gap-3 font-mono text-label text-text-2">
			<span>{m.admin_user_storage_summary({ files: full(data.total_files, language), size: formatBytes(data.total_bytes, language) })}</span>
		</div>
	</div>

	<div class="flex flex-wrap items-center justify-between gap-3">
		<div role="tablist" aria-label={m.admin_user_storage_categories()} class="flex flex-wrap items-center gap-1.5">
			{#each categories as cat (cat.id)}
				{@const active = activeCategory === cat.id}
				<a
					href={filterHref(cat.id, cat.id === 'project' || cat.id === 'all' ? activeProjectId : '')}
					class={[
						'inline-flex h-8 items-center gap-1.5 rounded-sm px-2.5 text-ui transition-colors',
						active ? 'bg-text font-medium text-bg' : 'border border-border bg-bg text-text-2 hover:bg-surface-2 hover:text-text',
					]}
				>
					<span>{cat.label}</span>
					<span class={['font-mono text-label', active ? 'text-bg/80' : 'text-text-3']}>{full(cat.count, language)}</span>
				</a>
			{/each}
		</div>

		<div class="flex flex-wrap items-center gap-2">
			{#if projectList.length > 0 && (activeCategory === 'all' || activeCategory === 'project')}
				<select
					aria-label={m.admin_user_storage_filter_project()}
					value={activeProjectId}
					onchange={(e) => {
						const next = (e.currentTarget as HTMLSelectElement).value;
						location.href = filterHref(activeCategory, next);
					}}
					class="h-8 rounded-sm border border-border-strong bg-bg px-2.5 text-ui text-text outline-offset-0 focus:outline-2 focus:outline-focus"
				>
					<option value="">{m.admin_user_storage_all_projects()}</option>
					{#each projectList as project (project.id)}
						<option value={project.id}>{project.name}</option>
					{/each}
				</select>
			{/if}
			<input
				type="search"
				bind:value={search}
				placeholder={m.admin_user_storage_search_placeholder()}
				aria-label={m.admin_user_storage_search()}
				class="h-8 w-56 rounded-sm border border-border-strong bg-bg px-2.5 text-ui text-text placeholder:text-text-3 outline-offset-0 focus:outline-2 focus:outline-focus max-sm:w-full"
			/>
		</div>
	</div>

	{#if selected}
		<section aria-label={selected.name} class="flex flex-col overflow-hidden rounded-md bg-bg outline -outline-offset-1 outline-border">
			<header class="flex flex-wrap items-center justify-between gap-3 border-b border-border bg-surface px-4 py-3">
				<div class="flex min-w-0 flex-col gap-0.5">
					<div class="flex flex-wrap items-center gap-2">
						<span class="font-mono font-medium text-text">{selected.name}</span>
						<Tag kind="neutral" label={categoryLabel(selected.category)} />
						{#if selected.project_name}
							<span class="text-caption text-text-3">{selected.project_name}</span>
						{/if}
					</div>
					<span class="truncate font-mono text-label text-text-3">
						{selected.storage_key} · {selected.content_type} · {formatBytes(selected.size_bytes, language)}
					</span>
				</div>
				<div class="flex flex-wrap items-center gap-1.5">
					{#if previewText !== null}
						<Button variant="ghost" iconStart={copied ? Check : Copy} label={copied ? m.admin_copied() : m.admin_copy()} onclick={copyContent} />
					{/if}
					<Button href={fileUrl(selected)} external variant="secondary" iconStart={ExternalLink} label={m.admin_user_storage_open_raw()} />
					<Button href={fileUrl(selected, true)} variant="secondary" iconStart={Download} label={m.admin_user_storage_download()} />
					{#if canDeleteFile && selected.source !== 'design_artifact_db'}
						<Button
							variant="ghost-danger"
							iconStart={Trash2}
							label={m.admin_user_storage_delete()}
							disabled={deleteBusy}
							onclick={() => {
								deleting = selected;
								confirmOpen = true;
							}}
						/>
					{/if}
					<Button variant="ghost" iconStart={X} label={m.admin_close()} onclick={() => (selected = null)} />
				</div>
			</header>

			<div class="p-4">
				{#if isImage(selected.content_type)}
					<div class="flex max-h-128 items-center justify-center overflow-auto rounded-sm bg-surface p-4">
						<img src={fileUrl(selected)} alt={selected.name} class="max-h-112 max-w-full rounded-xs object-contain" />
					</div>
				{:else if isAudio(selected.content_type)}
					<audio controls src={fileUrl(selected)} class="w-full"></audio>
				{:else if previewLoading}
					<div class="flex items-center gap-2 py-8 text-ui text-text-2">
						<span class="inline-flex animate-spin"><Icon icon={LoaderCircle} size={16} /></span>
						<span>{m.admin_user_storage_loading_preview()}</span>
					</div>
				{:else if previewError}
					<Notice kind="error" text={previewError} />
				{:else if previewText !== null}
					<pre class="max-h-128 overflow-auto rounded-sm bg-surface p-3.5 font-mono text-caption leading-relaxed text-text">{previewText}</pre>
				{:else}
					<p class="py-4 text-ui text-text-2">{m.admin_user_storage_binary_note()}</p>
				{/if}
			</div>
		</section>
	{/if}

	{#if filteredItems.length === 0}
		<EmptyState icon={FolderOpen} title={m.admin_user_storage_empty_title()} body={m.admin_user_storage_empty_body()} />
	{:else}
		<AdminTable label={m.admin_user_storage_table()} {columns} rows={filteredItems} rowKey={(row) => `${row.source}:${row.storage_key}`}>
			{#snippet cell(row, column)}
				{#if column.key === 'name'}
					{@const FileIcon = iconFor(row)}
					<button
						type="button"
						onclick={() => openFile(row)}
						class="flex max-w-full cursor-pointer items-start gap-2 rounded-xs text-left outline-offset-2 hover:underline"
					>
						<span class="mt-0.5 inline-flex shrink-0 text-text-3"><Icon icon={FileIcon} size={14} /></span>
						<span class="flex min-w-0 flex-col">
							<span class="truncate font-mono font-medium text-text">{row.name}</span>
							<span class="truncate font-mono text-label text-text-3">{row.path}</span>
						</span>
					</button>
				{:else if column.key === 'category'}
					<span class="flex flex-wrap items-center gap-1.5">
						<Tag kind="neutral" label={categoryLabel(row.category)} />
						{#if row.project_name}
							<span class="truncate text-caption text-text-3">{row.project_name}</span>
						{/if}
					</span>
				{:else if column.key === 'size'}
					<span class="font-mono text-label text-text-2">{formatBytes(row.size_bytes, language)}</span>
				{:else if column.key === 'updated'}
					<span class="font-mono text-label text-text-2">{dateTime(row.updated_at, language)}</span>
				{:else if column.key === 'actions'}
					<div class="flex items-center justify-end gap-1.5">
						<Button variant="secondary" label={m.admin_user_storage_open()} onclick={() => openFile(row)} />
						<Button href={fileUrl(row, true)} variant="ghost" iconStart={Download} label={m.admin_user_storage_download()} />
					</div>
				{/if}
			{/snippet}
		</AdminTable>
	{/if}
{:else if storage}
	<LoadFailed title={m.admin_user_storage_failed()} problem={storage.problem} />
{/if}

<ConfirmDialog
	bind:open={confirmOpen}
	title={m.admin_user_storage_delete_title({ name: deleting?.name ?? '' })}
	body={m.admin_user_storage_delete_body()}
	confirmLabel={m.admin_user_storage_delete()}
	cancelLabel={m.admin_cancel()}
	onconfirm={confirmDelete}
/>
