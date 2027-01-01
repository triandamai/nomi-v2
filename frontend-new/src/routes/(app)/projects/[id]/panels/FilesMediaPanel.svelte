<script lang="ts">
	import {
		Copy,
		ExternalLink,
		FileText,
		Film,
		Folder,
		Image as ImageIcon,
		LayoutGrid,
		List,
		Trash2,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectMediaItem, ProjectMediaList } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { toasts } from '$lib/toasts';

	export type FilesMediaPanelProps = {
		media: ProjectMediaList | null;
		loading?: boolean;
		failed?: boolean;
		canEdit?: boolean;
		onRetry?: () => void;
		onOpenFolder?: (folder: string) => void;
		onUpload?: (files: File[]) => void;
		onCreateFolder?: (name: string) => Promise<boolean> | boolean;
		onDelete?: (ids: string[]) => void;
		class?: string;
	};

	let {
		media,
		loading = false,
		failed = false,
		canEdit = true,
		onRetry,
		onOpenFolder,
		onUpload,
		onCreateFolder,
		onDelete,
		class: className = '',
	}: FilesMediaPanelProps = $props();

	let searchQuery = $state('');
	let typeFilter = $state<'all' | 'image' | 'document' | 'media' | 'other'>('all');
	let viewMode = $state<'list' | 'grid'>('list');
	let selectedIds = $state<string[]>([]);
	let folderModalOpen = $state(false);
	let newFolderName = $state('');
	let creatingFolder = $state(false);
	let previewItem = $state<ProjectMediaItem | null>(null);
	let fileInput = $state<HTMLInputElement>();

	const filteredItems = $derived.by(() => {
		const items = media?.items ?? [];
		const q = searchQuery.trim().toLowerCase();
		return items.filter((item) => {
			if (typeFilter !== 'all' && !item.is_folder && item.category !== typeFilter) return false;
			if (q && !item.name.toLowerCase().includes(q)) return false;
			return true;
		});
	});

	const breadcrumbs = $derived.by(() => {
		const folder = media?.folder ?? '';
		if (!folder) return [] as { label: string; path: string }[];
		const parts = folder.split('/');
		return parts.map((label, idx) => ({
			label,
			path: parts.slice(0, idx + 1).join('/'),
		}));
	});

	const allSelected = $derived(
		filteredItems.length > 0 && filteredItems.every((item) => selectedIds.includes(item.id)),
	);

	const toggleSelectAll = () => {
		selectedIds = allSelected ? [] : filteredItems.map((item) => item.id);
	};

	const toggleSelect = (id: string) => {
		selectedIds = selectedIds.includes(id)
			? selectedIds.filter((x) => x !== id)
			: [...selectedIds, id];
	};

	const openFolderItem = (item: ProjectMediaItem) => {
		const next = item.folder ? `${item.folder}/${item.name}` : item.name;
		selectedIds = [];
		onOpenFolder?.(next);
	};

	export const pickFiles = () => fileInput?.click();

	export const newFolder = () => {
		folderModalOpen = true;
	};

	const handleFiles = (event: Event) => {
		const input = event.currentTarget as HTMLInputElement;
		const files = input.files ? Array.from(input.files) : [];
		input.value = '';
		if (files.length) onUpload?.(files);
	};

	const submitFolder = async () => {
		if (!newFolderName.trim() || creatingFolder) return;
		creatingFolder = true;
		const ok = await onCreateFolder?.(newFolderName.trim());
		creatingFolder = false;
		if (ok) {
			newFolderName = '';
			folderModalOpen = false;
		}
	};

	const resolvePublicUrl = (raw: string | null | undefined): string | null => {
		if (!raw) return null;
		if (/^(?:https?:|data:|blob:)/i.test(raw)) return raw;
		if (typeof window !== 'undefined') {
			return new URL(raw, window.location.origin).href;
		}
		return raw;
	};

	const isVideo = (item: ProjectMediaItem): boolean => {
		const ct = item.content_type.toLowerCase();
		const name = item.name.toLowerCase();
		return ct.startsWith('video/') || /\.(mp4|webm|mov|m4v)$/.test(name);
	};

	const isAudio = (item: ProjectMediaItem): boolean => {
		const ct = item.content_type.toLowerCase();
		const name = item.name.toLowerCase();
		return ct.startsWith('audio/') || /\.(mp3|wav|ogg)$/.test(name);
	};

	const canPreview = (item: ProjectMediaItem): boolean =>
		Boolean(item.public_url) && (item.category === 'image' || isVideo(item) || isAudio(item));

	const copyLink = async (item: ProjectMediaItem) => {
		const fullUrl = resolvePublicUrl(item.public_url);
		if (!fullUrl) return;
		try {
			await navigator.clipboard.writeText(fullUrl);
			toasts.show({ kind: 'success', title: m.media_url_copied() });
		} catch {
			if (typeof document === 'undefined') return;
			const input = document.createElement('textarea');
			input.value = fullUrl;
			input.setAttribute('readonly', '');
			input.style.position = 'fixed';
			input.style.opacity = '0';
			document.body.appendChild(input);
			input.select();
			const ok = document.execCommand('copy');
			input.remove();
			if (ok) toasts.show({ kind: 'success', title: m.media_url_copied() });
		}
	};

	const formatBytes = (bytes: number): string => {
		if (bytes <= 0) return '—';
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
		return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
	};

	const formatDate = (iso: string): string => {
		const ts = Date.parse(iso);
		if (Number.isNaN(ts)) return iso;
		return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
	};

	const typeLabel = (item: ProjectMediaItem): string => {
		if (item.is_folder) return 'Folder';
		if (item.category === 'image') return 'Image';
		if (item.category === 'document') return 'Document';
		if (item.category === 'media') return 'Media';
		return 'File';
	};
</script>

<div class="fm-root {className}">
	<input
		bind:this={fileInput}
		type="file"
		multiple
		class="fm-hidden-input"
		onchange={handleFiles}
	/>

	<div class="fm-toolbar">
		<div class="fm-search">
			<Input
				type="search"
				placeholder={m.media_search()}
				bind:value={searchQuery}
			/>
		</div>
		<div class="fm-actions">
			<div class="fm-filter-wrap">
				<Select
					bind:value={typeFilter}
					options={[
						{ value: 'all', label: m.media_filter_all() },
						{ value: 'image', label: m.media_filter_image() },
						{ value: 'document', label: m.media_filter_document() },
						{ value: 'media', label: m.media_filter_media() },
						{ value: 'other', label: m.media_filter_other() },
					]}
				/>
			</div>
			<Segmented
				role="group"
				ariaLabel="View mode"
				size="md"
				value={viewMode}
				options={[
					{ value: 'list', label: 'List view', icon: List, iconOnly: true },
					{ value: 'grid', label: 'Grid view', icon: LayoutGrid, iconOnly: true },
				]}
				onchange={(next) => (viewMode = next as 'list' | 'grid')}
			/>
		</div>
	</div>

	{#if breadcrumbs.length > 0 || selectedIds.length > 0}
		<div class="fm-subbar">
			<nav class="fm-crumbs" aria-label="Folder path">
				<button
					type="button"
					class="fm-crumb"
					onclick={() => {
						selectedIds = [];
						onOpenFolder?.('');
					}}
				>
					{m.media_root()}
				</button>
				{#each breadcrumbs as crumb (crumb.path)}
					<span class="fm-crumb-sep" aria-hidden="true">/</span>
					<button
						type="button"
						class="fm-crumb"
						onclick={() => {
							selectedIds = [];
							onOpenFolder?.(crumb.path);
						}}
					>
						{crumb.label}
					</button>
				{/each}
			</nav>
			{#if selectedIds.length > 0 && canEdit}
				<Button
					variant="danger"
					size="sm"
					onclick={() => {
						onDelete?.(selectedIds);
						selectedIds = [];
					}}
				>
					<Icon icon={Trash2} size={14} />
					{m.media_delete_selected()} ({selectedIds.length})
				</Button>
			{/if}
		</div>
	{/if}

	{#if loading && !media}
		<div class="fm-skeleton">
			<Skeleton shape="line" width="100%" height="44px" />
			<Skeleton shape="line" width="100%" height="44px" />
			<Skeleton shape="line" width="100%" height="44px" />
		</div>
	{:else if failed && !media}
		<StateBanner
			kind="error"
			title={m.media_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.action_retry()}
			onAction={onRetry}
		/>
	{:else if filteredItems.length === 0}
		<StateBanner
			kind="empty"
			title={m.media_empty_title()}
			detail={m.media_empty_body()}
			actionLabel={canEdit ? m.media_upload() : undefined}
			onAction={canEdit ? pickFiles : undefined}
		/>
	{:else if viewMode === 'list'}
		<div class="fm-table-wrap" data-nv-scroll>
			<table class="fm-table">
				<thead>
					<tr>
						<th class="fm-col-check">
							<input
								type="checkbox"
								aria-label="Select all files"
								checked={allSelected}
								onchange={toggleSelectAll}
							/>
						</th>
						<th>{m.media_col_name()}</th>
						<th>{m.media_col_type()}</th>
						<th>{m.media_col_size()}</th>
						<th>{m.media_col_uploaded()}</th>
						<th class="fm-col-actions"></th>
					</tr>
				</thead>
				<tbody>
					{#each filteredItems as item (item.id)}
						{@const fullUrl = resolvePublicUrl(item.public_url)}
						<tr>
							<td class="fm-col-check">
								<input
									type="checkbox"
									aria-label={`Select ${item.name}`}
									checked={selectedIds.includes(item.id)}
									onchange={() => toggleSelect(item.id)}
								/>
							</td>
							<td>
								<div class="fm-name-cell">
									{#if item.category === 'image' && fullUrl}
										<button type="button" class="fm-thumb-btn" onclick={() => (previewItem = item)}>
											<img class="fm-thumb" src={fullUrl} alt={item.name} />
										</button>
									{:else}
										<span class="fm-file-icon">
											{#if item.is_folder}
												<Icon icon={Folder} size={16} />
											{:else if item.category === 'image'}
												<Icon icon={ImageIcon} size={16} />
											{:else if item.category === 'media'}
												<Icon icon={Film} size={16} />
											{:else}
												<Icon icon={FileText} size={16} />
											{/if}
										</span>
									{/if}
									{#if item.is_folder}
										<button type="button" class="fm-name-btn" onclick={() => openFolderItem(item)}>
											{item.name}
										</button>
									{:else if canPreview(item)}
										<button type="button" class="fm-name-btn" onclick={() => (previewItem = item)}>
											{item.name}
										</button>
									{:else if fullUrl}
										<a class="fm-name-btn" href={fullUrl} target="_blank" rel="noopener noreferrer">
											{item.name}
										</a>
									{:else}
										<span class="fm-name-text">{item.name}</span>
									{/if}
								</div>
							</td>
							<td class="fm-muted">{typeLabel(item)}</td>
							<td class="fm-num fm-muted">{formatBytes(item.size_bytes)}</td>
							<td class="fm-muted">{formatDate(item.created_at)}</td>
							<td class="fm-col-actions">
								<div class="fm-row-actions">
									{#if !item.is_folder && fullUrl}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											href={fullUrl}
											target="_blank"
											ariaLabel={m.media_open_url()}
										>
											<Icon icon={ExternalLink} size={14} />
										</Button>
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.media_copy_url()}
											onclick={() => void copyLink(item)}
										>
											<Icon icon={Copy} size={14} />
										</Button>
									{/if}
									{#if canEdit}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.media_delete()}
											onclick={() => onDelete?.([item.id])}
										>
											<Icon icon={Trash2} size={14} />
										</Button>
									{/if}
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{:else}
		<div class="fm-grid">
			{#each filteredItems as item (item.id)}
				{@const fullUrl = resolvePublicUrl(item.public_url)}
				<div class="fm-tile">
					<div class="fm-tile-preview">
						{#if item.category === 'image' && fullUrl}
							<button type="button" class="fm-tile-img-btn" onclick={() => (previewItem = item)}>
								<img class="fm-tile-img" src={fullUrl} alt={item.name} />
							</button>
						{:else if item.is_folder}
							<button type="button" class="fm-tile-icon-btn" onclick={() => openFolderItem(item)}>
								<Icon icon={Folder} size={26} />
							</button>
						{:else if canPreview(item)}
							<button type="button" class="fm-tile-icon-btn" onclick={() => (previewItem = item)}>
								<Icon icon={Film} size={26} />
							</button>
						{:else if fullUrl}
							<a class="fm-tile-icon-btn" href={fullUrl} target="_blank" rel="noopener noreferrer" aria-label={item.name}>
								<Icon icon={FileText} size={26} />
							</a>
						{:else}
							<span class="fm-tile-icon">
								<Icon icon={FileText} size={26} />
							</span>
						{/if}
					</div>
					<div class="fm-tile-meta">
						<span class="fm-tile-name">{item.name}</span>
						<div class="fm-tile-footer">
							<span class="fm-tile-size fm-num">{item.is_folder ? 'Folder' : formatBytes(item.size_bytes)}</span>
							{#if !item.is_folder && (fullUrl || canEdit)}
								<div class="fm-tile-actions">
									{#if fullUrl}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											href={fullUrl}
											target="_blank"
											ariaLabel={m.media_open_url()}
										>
											<Icon icon={ExternalLink} size={14} />
										</Button>
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.media_copy_url()}
											onclick={() => void copyLink(item)}
										>
											<Icon icon={Copy} size={14} />
										</Button>
									{/if}
									{#if canEdit}
										<Button
											variant="ghost"
											size="sm"
											iconOnly
											ariaLabel={m.media_delete()}
											onclick={() => onDelete?.([item.id])}
										>
											<Icon icon={Trash2} size={14} />
										</Button>
									{/if}
								</div>
							{/if}
						</div>
					</div>
				</div>
			{/each}
		</div>
	{/if}

	<Dialog bind:open={folderModalOpen} title={m.media_new_folder()} size="sm">
		<div class="fm-modal-body">
			<Input
				label={m.media_folder_prompt()}
				placeholder="menu-photos"
				bind:value={newFolderName}
			/>
		</div>
		{#snippet footer()}
			<Button variant="secondary" size="sm" onclick={() => (folderModalOpen = false)}>
				{m.action_cancel()}
			</Button>
			<Button variant="primary" size="sm" loading={creatingFolder} onclick={submitFolder}>
				{m.media_folder_create()}
			</Button>
		{/snippet}
	</Dialog>

	<Dialog
		open={Boolean(previewItem)}
		onclose={() => (previewItem = null)}
		title={previewItem?.name ?? ''}
		size="md"
	>
		{@const fullPreviewUrl = resolvePublicUrl(previewItem?.public_url)}
		{#if previewItem && fullPreviewUrl}
			<div class="fm-lightbox">
				{#if isVideo(previewItem)}
					<video class="fm-lightbox-media" src={fullPreviewUrl} controls playsinline preload="metadata">
						<track kind="captions" />
					</video>
				{:else if isAudio(previewItem)}
					<audio class="fm-lightbox-audio" src={fullPreviewUrl} controls preload="metadata"></audio>
				{:else}
					<img class="fm-lightbox-img" src={fullPreviewUrl} alt={previewItem.name} />
				{/if}
			</div>
		{/if}
		{#snippet footer()}
			{#if previewItem}
				{@const fullPreviewUrl = resolvePublicUrl(previewItem.public_url)}
				{#if fullPreviewUrl}
					<Button variant="secondary" size="sm" href={fullPreviewUrl} target="_blank">
						<Icon icon={ExternalLink} size={14} />
						{m.media_open_url()}
					</Button>
				{/if}
				<Button variant="secondary" size="sm" onclick={() => previewItem && void copyLink(previewItem)}>
					<Icon icon={Copy} size={14} />
					{m.media_copy_url()}
				</Button>
			{/if}
		{/snippet}
	</Dialog>
</div>

<style>
	.fm-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.fm-hidden-input {
		display: none;
	}

	.fm-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.fm-search {
		flex: 1 1 200px;
		min-width: 0;
	}

	.fm-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.fm-filter-wrap {
		width: 132px;
	}

	.fm-subbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.fm-crumbs {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-wrap: wrap;
	}

	.fm-crumb {
		background: transparent;
		border: none;
		padding: 4px;
		color: var(--nv-text);
		font-size: var(--nv-text-sm);
		cursor: pointer;
	}

	.fm-crumb:hover {
		text-decoration: underline;
	}

	.fm-crumb-sep {
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
	}

	.fm-skeleton {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.fm-table-wrap {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow-x: auto;
	}

	.fm-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-md);
	}

	.fm-table th,
	.fm-table td {
		padding: 12px 16px;
		text-align: left;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.fm-table th {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text-2);
		background: var(--nv-surface-2);
	}

	.fm-col-check {
		width: 36px;
	}

	.fm-col-actions {
		width: 108px;
		text-align: right;
	}

	.fm-name-cell {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.fm-thumb-btn {
		padding: 0;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-xs);
		overflow: hidden;
		width: 32px;
		height: 32px;
		background: var(--nv-surface-2);
		cursor: pointer;
		flex-shrink: 0;
	}

	.fm-thumb {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.fm-file-icon {
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.fm-name-btn {
		background: transparent;
		border: none;
		padding: 0;
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-weight: 500;
		cursor: pointer;
		text-decoration: none;
	}

	.fm-name-btn:hover {
		text-decoration: underline;
	}

	.fm-name-text {
		color: var(--nv-text);
	}

	.fm-muted {
		color: var(--nv-text-2);
	}

	.fm-num {
		font-variant-numeric: tabular-nums;
	}

	.fm-row-actions {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.fm-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
		gap: 12px;
	}

	.fm-tile {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.fm-tile-preview {
		height: 112px;
		background: var(--nv-surface-2);
		display: grid;
		place-items: center;
	}

	.fm-tile-img-btn,
	.fm-tile-icon-btn {
		width: 100%;
		height: 100%;
		border: none;
		background: transparent;
		padding: 0;
		display: grid;
		place-items: center;
		cursor: pointer;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.fm-tile-img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.fm-tile-icon {
		color: var(--nv-text-2);
	}

	.fm-tile-meta {
		padding: 12px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.fm-tile-name {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.fm-tile-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		min-height: 28px;
	}

	.fm-tile-size {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.fm-tile-actions {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.fm-modal-body {
		padding: 8px 0;
	}

	.fm-lightbox {
		display: grid;
		place-items: center;
		background: var(--nv-surface-2);
		border-radius: var(--nv-r-md);
		padding: 12px;
	}

	.fm-lightbox-img,
	.fm-lightbox-media {
		max-width: 100%;
		max-height: 420px;
		border-radius: var(--nv-r-sm);
		display: block;
	}

	.fm-lightbox-audio {
		width: 100%;
	}

	@container (max-width: 600px) {
		.fm-toolbar {
			flex-direction: column;
			align-items: stretch;
		}

		.fm-search {
			flex: 0 0 auto;
		}

		.fm-filter-wrap {
			flex: 1 1 120px;
			width: auto;
		}
	}
</style>
