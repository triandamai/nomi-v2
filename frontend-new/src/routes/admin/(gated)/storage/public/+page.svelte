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
	import { attachStreamVideo, isVideoSource } from '$lib/media/hls';
	import type { PublicStorageItem } from './+page.server';

	let { data } = $props();

	const language = getLocale();
	const canManage = $derived(can(data.access, 'configuration', 'manage') || can(data.access, 'user', 'manage') || can(data.access, 'projects', 'manage') || can(data.access, 'waitlist', 'manage'));

	const MAX_UPLOAD_BYTES = 500 * 1024 * 1024;
	const MULTIPART_THRESHOLD_BYTES = 8 * 1024 * 1024;
	const DEFAULT_PART_SIZE_BYTES = 8 * 1024 * 1024;

	let folderInput = $state('');
	let selectedFile = $state<File | null>(null);
	let fileInputEl = $state<HTMLInputElement | null>(null);
	let uploading = $state(false);
	let uploadLoaded = $state(0);
	let uploadTotal = $state(0);
	let uploadPhase = $state<'uploading' | 'saving'>('uploading');
	let activeXhr = $state<XMLHttpRequest | null>(null);
	let uploadAborted = $state(false);
	let uploadNotice = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

	const uploadPercent = $derived(uploadTotal > 0 ? Math.min(100, Math.round((uploadLoaded / uploadTotal) * 100)) : 0);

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
		const src = `/public/assets/${item.path}`;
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
		const file = input.files?.[0] ?? null;
		selectedFile = file;
		uploadNotice = file && file.size > MAX_UPLOAD_BYTES ? { kind: 'error', text: m.admin_public_storage_upload_too_large() } : null;
	}

	function cancelUpload() {
		uploadAborted = true;
		activeXhr?.abort();
	}

	function sendXhr<T>(url: string, headers: Record<string, string>, body: Blob, onProgress: (loaded: number) => void): Promise<T> {
		return new Promise<T>((resolve, reject) => {
			const xhr = new XMLHttpRequest();
			activeXhr = xhr;
			xhr.open('POST', url);
			for (const [k, v] of Object.entries(headers)) {
				xhr.setRequestHeader(k, v);
			}
			xhr.upload.onprogress = (progressEvent) => {
				if (progressEvent.lengthComputable) {
					onProgress(progressEvent.loaded);
				}
			};
			xhr.onload = () => {
				if (xhr.status >= 200 && xhr.status < 300) {
					try {
						resolve(JSON.parse(xhr.responseText) as T);
					} catch {
						reject(new Error('failed'));
					}
					return;
				}
				if (xhr.status === 401 || xhr.status === 403) {
					reject(new Error('expired'));
					return;
				}
				if (xhr.status === 413) {
					reject(new Error('too_large'));
					return;
				}
				reject(new Error('failed'));
			};
			xhr.onerror = () => reject(new Error('failed'));
			xhr.onabort = () => reject(new Error('canceled'));
			xhr.send(body);
		});
	}

	async function uploadMultipart(file: File): Promise<PublicStorageItem> {
		const initRes = await fetch('/admin/storage/public/multipart/init', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				name: file.name,
				folder: cleanFolder || undefined,
				content_type: file.type || undefined,
				size_bytes: file.size,
			}),
		});
		if (!initRes.ok) {
			if (initRes.status === 401 || initRes.status === 403) throw new Error('expired');
			if (initRes.status === 413) throw new Error('too_large');
			throw new Error('failed');
		}
		const init = (await initRes.json()) as {
			upload_id: string;
			path: string;
			content_type: string;
			part_size: number;
		};
		const partSize = init.part_size > 0 ? init.part_size : DEFAULT_PART_SIZE_BYTES;
		const parts: { part_number: number; etag: string }[] = [];
		let completedBytes = 0;

		try {
			let partNumber = 1;
			for (let offset = 0; offset < file.size; offset += partSize) {
				if (uploadAborted) throw new Error('canceled');
				const slice = file.slice(offset, Math.min(offset + partSize, file.size));
				const uploaded = await sendXhr<{ part_number: number; etag: string }>(
					'/admin/storage/public/multipart/part',
					{
						'content-type': 'application/octet-stream',
						'x-upload-id': encodeURIComponent(init.upload_id),
						'x-part-number': String(partNumber),
						'x-asset-path': encodeURIComponent(init.path),
					},
					slice,
					(partLoaded) => {
						uploadLoaded = Math.min(file.size, completedBytes + Math.min(partLoaded, slice.size));
					},
				);
				parts.push(uploaded);
				completedBytes += slice.size;
				uploadLoaded = Math.min(file.size, completedBytes);
				partNumber += 1;
			}

			if (uploadAborted) throw new Error('canceled');
			uploadPhase = 'saving';
			const completeRes = await fetch('/admin/storage/public/multipart/complete', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					upload_id: init.upload_id,
					path: init.path,
					content_type: init.content_type,
					size_bytes: file.size,
					parts,
				}),
			});
			if (!completeRes.ok) {
				if (completeRes.status === 401 || completeRes.status === 403) throw new Error('expired');
				throw new Error('failed');
			}
			return (await completeRes.json()) as PublicStorageItem;
		} catch (err) {
			void fetch('/admin/storage/public/multipart/abort', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ upload_id: init.upload_id, path: init.path }),
			}).catch(() => {});
			throw err;
		}
	}

	async function uploadAsset(event: SubmitEvent) {
		event.preventDefault();
		if (!selectedFile || uploading) return;
		if (selectedFile.size > MAX_UPLOAD_BYTES) {
			uploadNotice = { kind: 'error', text: m.admin_public_storage_upload_too_large() };
			return;
		}
		const file = selectedFile;
		uploading = true;
		uploadAborted = false;
		uploadLoaded = 0;
		uploadTotal = file.size;
		uploadPhase = 'uploading';
		uploadNotice = null;
		try {
			const created =
				file.size > MULTIPART_THRESHOLD_BYTES
					? await uploadMultipart(file)
					: await sendXhr<PublicStorageItem>(
							'/admin/storage/public/upload',
							{
								'content-type': file.type || 'application/octet-stream',
								'x-file-name': encodeURIComponent(file.name),
								...(cleanFolder ? { 'x-asset-folder': encodeURIComponent(cleanFolder) } : {}),
							},
							file,
							(loaded) => {
								uploadLoaded = Math.min(file.size, loaded);
								if (loaded >= file.size) uploadPhase = 'saving';
							},
						);
			uploadNotice = { kind: 'success', text: m.admin_public_storage_upload_ok({ path: created.path }) };
			selectedFile = null;
			if (fileInputEl) fileInputEl.value = '';
			await invalidateAll();
		} catch (err) {
			const reason = err instanceof Error ? err.message : 'failed';
			const text =
				reason === 'canceled'
					? m.admin_public_storage_upload_canceled()
					: reason === 'too_large'
						? m.admin_public_storage_upload_too_large()
						: reason === 'expired'
							? m.admin_public_storage_upload_session_expired()
							: m.admin_public_storage_upload_failed();
			uploadNotice = { kind: 'error', text };
		} finally {
			activeXhr = null;
			uploadAborted = false;
			uploading = false;
			uploadLoaded = 0;
			uploadTotal = 0;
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
				<div class="flex items-center gap-2">
					{#if uploading}
						<Button label={m.admin_public_storage_upload_cancel()} variant="ghost" type="button" onclick={cancelUpload} />
					{/if}
					<Button
						label={uploading ? m.admin_public_storage_uploading() : m.admin_public_storage_upload_btn()}
						variant="inverse"
						type="submit"
						disabled={!selectedFile || uploading || selectedFile.size > MAX_UPLOAD_BYTES}
					/>
				</div>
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
							disabled={uploading}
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
									disabled={uploading}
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
						{#if uploading}
							<div class="flex flex-col gap-2 rounded-md bg-surface-2 px-3 py-2.5" role="status" aria-live="polite">
								<div class="flex items-center justify-between gap-2 text-caption">
									<span class="font-medium text-text">
										{uploadPhase === 'saving'
											? m.admin_public_storage_upload_saving()
											: m.admin_public_storage_upload_progress({
													percent: String(uploadPercent),
													loaded: formatBytes(uploadLoaded),
													total: formatBytes(uploadTotal),
												})}
									</span>
									<span class="font-mono text-text-2 tabular-nums">{uploadPercent}%</span>
								</div>
								<div class="h-2 w-full overflow-hidden rounded-full bg-surface">
									<div class="ps-progress-fill h-full rounded-full bg-accent" style="width: {uploadPercent}%"></div>
								</div>
							</div>
						{/if}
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
		background: var(--color-overlay);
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

	.ps-progress-fill {
		transition: width 150ms ease-out;
	}
</style>
