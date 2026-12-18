<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import { Check, Copy, Download, Eye, File as FileIcon, Film, Folder, Music, Search, Trash2, Upload, X } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import StatTile from '$lib/ds/admin/StatTile.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { attachStreamVideo, isHlsSource, isVideoSource } from '$lib/media/hls';
	import type { PublicStorageItem } from './+page.server';

	let { data } = $props();

	const language = getLocale();
	const canManage = $derived(can(data.access, 'configuration', 'manage') || can(data.access, 'user', 'manage') || can(data.access, 'projects', 'manage') || can(data.access, 'waitlist', 'manage'));

	let folderInput = $state('');
	let selectedFile = $state<File | null>(null);
	let fileInputEl = $state<HTMLInputElement | null>(null);
	let uploading = $state(false);
	let uploadNotice = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

	let search = $state('');
	let activeFolder = $state<string>('__all__');
	let copiedPath = $state<string | null>(null);
	let confirmingDelete = $state<string | null>(null);
	let deletingPath = $state<string | null>(null);
	let previewItem = $state<PublicStorageItem | null>(null);

	const items = $derived(data.storage.ok ? data.storage.data.items : []);
	const folders = $derived(data.storage.ok ? data.storage.data.folders : []);
	const assetsOrigin = $derived(data.storage.ok ? data.storage.data.assets_origin : 'https://assets.nomi.build');

	const cleanFolder = $derived(folderInput.trim().replace(/^\/+|\/+$/g, ''));
	const previewTargetUrl = $derived(
		selectedFile
			? `${assetsOrigin}/${cleanFolder ? `${cleanFolder}/` : ''}${selectedFile.name}`
			: `${assetsOrigin}/${cleanFolder ? `${cleanFolder}/` : ''}<filename>`,
	);

	const filtered = $derived.by(() => {
		const q = search.trim().toLowerCase();
		return items.filter((item) => {
			if (activeFolder === '__root__' && item.folder !== '') return false;
			if (activeFolder !== '__all__' && activeFolder !== '__root__' && item.folder !== activeFolder) return false;
			if (!q) return true;
			return item.path.toLowerCase().includes(q) || item.name.toLowerCase().includes(q) || item.public_url.toLowerCase().includes(q);
		});
	});

	function formatBytes(bytes: number): string {
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
		if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
		return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
	}

	function isImage(ct: string): boolean {
		return ct.startsWith('image/');
	}

	let previewVideoEl = $state<HTMLVideoElement | undefined>(undefined);

	function isVideo(ct: string, path = ''): boolean {
		return ct.startsWith('video/') || ct === 'application/vnd.apple.mpegurl' || ct === 'application/x-mpegurl' || isVideoSource(path);
	}

	$effect(() => {
		const item = previewItem;
		const el = previewVideoEl;
		if (!item || !el || !isVideo(item.content_type, item.path)) return;
		const src = isHlsSource(item.public_url) ? item.public_url : fileProxyUrl(item.path);
		return attachStreamVideo(el, { src, autoplay: false });
	});

	function isAudio(ct: string): boolean {
		return ct.startsWith('audio/');
	}

	function fileProxyUrl(path: string, download = false): string {
		const params = new URLSearchParams({ path });
		if (download) params.set('download', '1');
		return `/admin/storage/public/file?${params.toString()}`;
	}

	function onFileChange(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		selectedFile = input.files?.[0] ?? null;
		uploadNotice = null;
	}

	async function uploadAsset(event: SubmitEvent) {
		event.preventDefault();
		if (!selectedFile || uploading) return;
		uploading = true;
		uploadNotice = null;
		try {
			const headers: Record<string, string> = {
				'content-type': selectedFile.type || 'application/octet-stream',
				'x-file-name': encodeURIComponent(selectedFile.name),
			};
			if (cleanFolder) headers['x-asset-folder'] = encodeURIComponent(cleanFolder);
			const res = await fetch('/admin/storage/public/upload', {
				method: 'POST',
				headers,
				body: selectedFile,
			});
			if (!res.ok) {
				uploadNotice = { kind: 'error', text: m.admin_public_storage_upload_failed() };
				return;
			}
			const created = (await res.json()) as PublicStorageItem;
			uploadNotice = { kind: 'success', text: m.admin_public_storage_upload_ok({ path: created.path }) };
			selectedFile = null;
			if (fileInputEl) fileInputEl.value = '';
			await invalidateAll();
		} catch {
			uploadNotice = { kind: 'error', text: m.admin_public_storage_upload_failed() };
		} finally {
			uploading = false;
		}
	}

	async function copyUrl(item: PublicStorageItem) {
		try {
			await navigator.clipboard.writeText(item.public_url);
			copiedPath = item.path;
			toasts.show({ kind: 'success', title: m.admin_public_storage_copied() });
			setTimeout(() => {
				if (copiedPath === item.path) copiedPath = null;
			}, 1800);
		} catch {
			toasts.show({ kind: 'error', title: m.admin_public_storage_failed() });
		}
	}

	async function deleteFile(item: PublicStorageItem) {
		deletingPath = item.path;
		try {
			const res = await fetch(fileProxyUrl(item.path), { method: 'DELETE' });
			if (!res.ok) {
				toasts.show({ kind: 'error', title: m.admin_public_storage_delete_failed() });
				return;
			}
			confirmingDelete = null;
			if (previewItem?.path === item.path) previewItem = null;
			toasts.show({ kind: 'success', title: m.admin_public_storage_deleted({ path: item.path }) });
			await invalidateAll();
		} catch {
			toasts.show({ kind: 'error', title: m.admin_public_storage_delete_failed() });
		} finally {
			deletingPath = null;
		}
	}
</script>

<PageHeader title={m.admin_page_public_storage()} intro={m.admin_public_storage_intro()} />

{#if data.storage.ok}
	{@const s = data.storage.data}
	<div class="flex flex-col gap-6">
		<div class="grid gap-3 sm:grid-cols-3">
			<StatTile label={m.admin_public_storage_files_stat()} value={String(s.total_files)} note={s.bucket ? `${s.backend.toUpperCase()} · ${s.bucket}` : s.backend.toUpperCase()} />
			<StatTile label={m.admin_public_storage_size_stat()} value={formatBytes(s.total_bytes)} />
			<StatTile label={m.admin_public_storage_folders_stat()} value={String(s.folders.length)} note={s.assets_origin} />
		</div>

		{#if canManage}
			{#snippet uploadFooter()}
				<Button
					label={uploading ? m.admin_public_storage_uploading() : m.admin_public_storage_upload_btn()}
					variant="inverse"
					type="submit"
					disabled={!selectedFile || uploading}
				/>
			{/snippet}
			<form onsubmit={uploadAsset}>
				<FormSection title={m.admin_public_storage_upload_title()} description={m.admin_public_storage_upload_desc()} footer={uploadFooter}>
					{#snippet aside()}
						<Status kind={s.backend === 's3' ? 'live' : 'attention'} label={s.backend.toUpperCase()} />
					{/snippet}
					<div class="flex flex-col gap-4">
						<TextField
							label={m.admin_public_storage_folder_label()}
							name="folder"
							bind:value={folderInput}
							placeholder={m.admin_public_storage_folder_placeholder()}
							helper={m.admin_public_storage_folder_helper()}
							mono
							autocomplete="off"
						/>
						<div class="flex flex-col gap-1.5">
							<label for="public-asset-file" class="text-caption font-medium text-text">{m.admin_public_storage_file_label()}</label>
							<div class="flex flex-wrap items-center gap-3">
								<input
									id="public-asset-file"
									bind:this={fileInputEl}
									type="file"
									onchange={onFileChange}
									class="ps-file-input"
								/>
								{#if selectedFile}
									<span class="font-mono text-caption text-text-2">{selectedFile.name} ({formatBytes(selectedFile.size)})</span>
								{/if}
							</div>
						</div>
						<div class="flex flex-col gap-1 rounded-md bg-surface-2 px-3 py-2">
							<span class="text-label text-text-3">{m.admin_public_storage_target_url()}</span>
							<span class="break-all font-mono text-caption text-text">{previewTargetUrl}</span>
						</div>
					</div>
					{#if uploadNotice}
						<Notice kind={uploadNotice.kind} text={uploadNotice.text} />
					{/if}
				</FormSection>
			</form>
		{/if}

		<section class="flex flex-col gap-4 rounded-md bg-bg p-5 outline -outline-offset-1 outline-border">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<div class="flex flex-wrap items-center gap-1.5">
					<button
						type="button"
						class={['ps-pill', activeFolder === '__all__' && 'ps-pill-active']}
						onclick={() => (activeFolder = '__all__')}
					>
						{m.admin_public_storage_all_folders()}
					</button>
					<button
						type="button"
						class={['ps-pill', activeFolder === '__root__' && 'ps-pill-active']}
						onclick={() => (activeFolder = '__root__')}
					>
						{m.admin_public_storage_root_folder()}
					</button>
					{#each folders as folder (folder)}
						<button
							type="button"
							class={['ps-pill', activeFolder === folder && 'ps-pill-active']}
							onclick={() => (activeFolder = folder)}
						>
							<Folder size={13} aria-hidden="true" />
							<span>{folder}</span>
						</button>
					{/each}
				</div>
				<div class="ps-search">
					<Search size={14} aria-hidden="true" />
					<input
						type="search"
						bind:value={search}
						placeholder={m.admin_public_storage_search()}
						aria-label={m.admin_public_storage_search()}
					/>
				</div>
			</div>

			{#if items.length === 0}
				<div class="flex flex-col items-center gap-2 py-12 text-center">
					<span class="flex size-10 items-center justify-center rounded-full bg-surface-2 text-text-3">
						<Upload size={18} aria-hidden="true" />
					</span>
					<p class="text-ui font-medium text-text">{m.admin_public_storage_empty_title()}</p>
					<p class="max-w-sm text-caption text-text-2">{m.admin_public_storage_empty_body()}</p>
				</div>
			{:else if filtered.length === 0}
				<p class="py-8 text-center text-caption text-text-2">{m.admin_public_storage_no_match()}</p>
			{:else}
				<div class="flex flex-col divide-y divide-border">
					{#each filtered as item (item.storage_key)}
						<div class="ps-row">
							<div class="flex min-w-0 items-center gap-3">
								{#if isImage(item.content_type)}
									<img src={fileProxyUrl(item.path)} alt={item.name} class="ps-thumb" loading="lazy" />
								{:else}
									<span class="ps-icon" aria-hidden="true">
										{#if isVideo(item.content_type)}
											<Film size={16} />
										{:else if isAudio(item.content_type)}
											<Music size={16} />
										{:else}
											<FileIcon size={16} />
										{/if}
									</span>
								{/if}
								<div class="flex min-w-0 flex-col gap-0.5">
									<div class="flex flex-wrap items-center gap-2">
										<span class="truncate text-ui font-medium text-text">{item.name}</span>
										{#if item.folder}
											<span class="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-label text-text-2">{item.folder}</span>
										{/if}
									</div>
									<span class="truncate font-mono text-caption text-accent">{item.public_url}</span>
									<span class="font-mono text-label text-text-3">
										{formatBytes(item.size_bytes)} · {item.content_type}
										{#if item.updated_at}
											· {dateTime(item.updated_at, language)}
										{/if}
									</span>
								</div>
							</div>

							<div class="flex flex-wrap items-center gap-1.5">
								<button type="button" class="ps-action" onclick={() => copyUrl(item)}>
									{#if copiedPath === item.path}
										<Check size={14} aria-hidden="true" />
										<span>{m.admin_public_storage_copied()}</span>
									{:else}
										<Copy size={14} aria-hidden="true" />
										<span>{m.admin_public_storage_copy_url()}</span>
									{/if}
								</button>
								{#if isImage(item.content_type) || isVideo(item.content_type) || isAudio(item.content_type)}
									<button type="button" class="ps-action" onclick={() => (previewItem = item)}>
										<Eye size={14} aria-hidden="true" />
										<span>{m.admin_public_storage_preview()}</span>
									</button>
								{/if}
								<a class="ps-action" href={fileProxyUrl(item.path, true)} download={item.name}>
									<Download size={14} aria-hidden="true" />
									<span>{m.admin_public_storage_download()}</span>
								</a>
								{#if canManage}
									{#if confirmingDelete === item.path}
										<button
											type="button"
											class="ps-action ps-action-danger"
											disabled={deletingPath === item.path}
											onclick={() => deleteFile(item)}
										>
											<Trash2 size={14} aria-hidden="true" />
											<span>{m.admin_public_storage_confirm_delete()}</span>
										</button>
									{:else}
										<button type="button" class="ps-action ps-action-danger" onclick={() => (confirmingDelete = item.path)}>
											<Trash2 size={14} aria-hidden="true" />
											<span>{m.admin_public_storage_delete()}</span>
										</button>
									{/if}
								{/if}
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</section>
	</div>
{:else}
	<LoadFailed title={m.admin_public_storage_failed()} problem={data.storage.problem} />
{/if}

{#if previewItem}
	<div class="ps-modal-backdrop" role="dialog" aria-modal="true" aria-label={previewItem.name}>
		<div class="ps-modal">
			<header class="flex items-center justify-between gap-3 border-b border-border px-4 py-3">
				<div class="min-w-0">
					<p class="truncate text-ui font-medium text-text">{previewItem.name}</p>
					<p class="truncate font-mono text-label text-text-3">{previewItem.public_url}</p>
				</div>
				<button type="button" class="ps-action" onclick={() => (previewItem = null)} aria-label={m.admin_public_storage_close()}>
					<X size={16} aria-hidden="true" />
				</button>
			</header>
			<div class="ps-modal-body">
				{#if isImage(previewItem.content_type)}
					<img src={fileProxyUrl(previewItem.path)} alt={previewItem.name} class="ps-modal-media" />
				{:else if isVideo(previewItem.content_type, previewItem.path)}
					<video bind:this={previewVideoEl} controls controlslist="nodownload" playsinline preload="none" class="ps-modal-media">
						<track kind="captions" />
					</video>
				{:else if isAudio(previewItem.content_type)}
					<audio src={fileProxyUrl(previewItem.path)} controls></audio>
				{/if}
			</div>
		</div>
	</div>
{/if}

<style>
	.ps-file-input {
		font-size: 0.875rem;
		color: var(--nm-text-2);
	}

	.ps-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		border-radius: 999px;
		padding: 0.375rem 0.75rem;
		font-size: 0.75rem;
		color: var(--nm-text-2);
		border: 1px solid var(--nm-border);
		background: transparent;
		cursor: pointer;
	}

	.ps-pill:hover {
		color: var(--nm-text);
	}

	.ps-pill-active {
		background: var(--nm-surface-2);
		color: var(--nm-text);
		border-color: var(--nm-border-strong);
	}

	.ps-search {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		border-radius: 0.5rem;
		border: 1px solid var(--nm-border);
		background: var(--nm-surface);
		padding: 0.375rem 0.625rem;
		color: var(--nm-text-3);
		min-width: 14rem;
	}

	.ps-search input {
		width: 100%;
		border: 0;
		background: transparent;
		color: var(--nm-text);
		font-size: 0.8125rem;
		outline: none;
	}

	.ps-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.875rem 0;
	}

	.ps-thumb {
		width: 2.5rem;
		height: 2.5rem;
		border-radius: 0.5rem;
		object-fit: cover;
		border: 1px solid var(--nm-border);
		flex-shrink: 0;
	}

	.ps-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 2.5rem;
		height: 2.5rem;
		border-radius: 0.5rem;
		background: var(--nm-surface-2);
		color: var(--nm-text-2);
		flex-shrink: 0;
	}

	.ps-action {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		border-radius: 0.5rem;
		border: 1px solid var(--nm-border);
		background: var(--nm-surface);
		color: var(--nm-text-2);
		padding: 0.375rem 0.625rem;
		font-size: 0.75rem;
		text-decoration: none;
		cursor: pointer;
	}

	.ps-action:hover {
		color: var(--nm-text);
		border-color: var(--nm-border-strong);
	}

	.ps-action-danger:hover {
		color: var(--nm-danger);
		border-color: var(--nm-danger);
	}

	.ps-modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: 60;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 1rem;
		background: var(--nm-overlay);
	}

	.ps-modal {
		width: min(48rem, 100%);
		overflow: hidden;
		border-radius: 0.75rem;
		border: 1px solid var(--nm-border-strong);
		background: var(--nm-surface);
	}

	.ps-modal-body {
		display: flex;
		max-height: 70vh;
		align-items: center;
		justify-content: center;
		overflow: auto;
		background: var(--nm-surface-2);
		padding: 1rem;
	}

	.ps-modal-media {
		max-height: 62vh;
		max-width: 100%;
		border-radius: 0.5rem;
	}
</style>
