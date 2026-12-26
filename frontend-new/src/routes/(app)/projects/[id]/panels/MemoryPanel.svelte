<script lang="ts">
	import { Building2, FileText, History, Layers, Plus, Trash2 } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type {
		MemoryDocRecord,
		MemoryDocRevision,
		MemoryDocScope,
		ProjectMemoryDocsOverview,
	} from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type EditorMode = 'rich' | 'markdown' | 'preview';

	type Props = {
		data: ProjectMemoryDocsOverview | null;
		loading: boolean;
		failed: boolean;
		saving: boolean;
		history: MemoryDocRevision[];
		historyLoading: boolean;
		canEdit: boolean;
		onretry: () => void;
		oncreate: (scope: MemoryDocScope, filename: string) => Promise<MemoryDocRecord | null>;
		onsave: (docId: string, content: string) => Promise<boolean>;
		ondelete: (docId: string) => Promise<boolean>;
		onloadhistory: (docId: string) => Promise<void>;
		onrestore: (docId: string, revId: string) => Promise<MemoryDocRecord | null>;
	};

	let {
		data,
		loading,
		failed,
		saving,
		history,
		historyLoading,
		canEdit,
		onretry,
		oncreate,
		onsave,
		ondelete,
		onloadhistory,
		onrestore,
	}: Props = $props();

	let selectedId = $state<string | null>(null);
	let draftContent = $state('');
	let syncedKey = $state<string | null>(null);
	let editorMode = $state<EditorMode>('rich');
	let createOpen = $state(false);
	let createScope = $state<MemoryDocScope>('app');
	let newFilename = $state('');
	let historyOpen = $state(false);

	const docs = $derived(data?.docs ?? []);
	const maxLines = $derived(data?.max_lines ?? 75);
	const appDocs = $derived(docs.filter((d) => d.scope === 'app'));
	const orgDocs = $derived(docs.filter((d) => d.scope === 'organization'));
	const activeDoc = $derived(docs.find((d) => d.id === selectedId) ?? docs[0] ?? null);

	$effect(() => {
		if (!activeDoc) return;
		const key = `${activeDoc.id}:${activeDoc.updated_at}`;
		if (key !== syncedKey) {
			syncedKey = key;
			draftContent = activeDoc.content;
		}
	});

	const lineCount = $derived(draftContent ? draftContent.split(/\r?\n/).length : 0);
	const overLimit = $derived(lineCount > maxLines);
	const isDirty = $derived(Boolean(activeDoc && draftContent !== activeDoc.content));

	const modeOptions = $derived([
		{ value: 'rich', label: m.showcase_mode_rich() },
		{ value: 'markdown', label: m.showcase_mode_markdown() },
		{ value: 'preview', label: m.showcase_mode_preview() },
	]);

	function openCreate(scope: MemoryDocScope) {
		createScope = scope;
		newFilename = '';
		createOpen = true;
	}

	async function submitCreate() {
		const trimmed = newFilename.trim();
		if (!trimmed) return;
		const created = await oncreate(createScope, trimmed);
		createOpen = false;
		if (created) {
			selectedId = created.id;
		}
	}

	async function openHistory() {
		if (!activeDoc) return;
		historyOpen = true;
		await onloadhistory(activeDoc.id);
	}

	async function handleRestore(revId: string) {
		if (!activeDoc) return;
		const restored = await onrestore(activeDoc.id, revId);
		if (restored) {
			draftContent = restored.content;
			historyOpen = false;
		}
	}

	function appendSnippet(snippet: string) {
		if (!canEdit) return;
		draftContent = draftContent ? `${draftContent}\n${snippet}` : snippet;
	}
</script>

<div class="mm-root">
	{#if loading && !data}
		<div class="mm-loading">
			<Skeleton shape="line" width="160px" height="20px" />
			<Skeleton shape="card" height="260px" />
		</div>
	{:else if failed && !data}
		<StateBanner
			kind="error"
			title={m.memory_docs_load_failed()}
			detail={m.files_try_again()}
			actionLabel={m.files_try_again()}
			onAction={onretry}
		/>
	{:else}
		<div class="mm-split">
			<aside class="mm-sidebar" aria-label={m.memory_title()}>
				<div class="mm-group">
					<div class="mm-group-head">
						<span class="mm-group-label">
							<Icon icon={Layers} size={13} />
							{m.memory_scope_app()}
						</span>
						{#if canEdit}
							<Button
								variant="ghost"
								size="sm"
								ariaLabel={m.memory_new_file()}
								onclick={() => openCreate('app')}
							>
								<Icon icon={Plus} size={14} />
							</Button>
						{/if}
					</div>
					<div class="mm-file-list">
						{#each appDocs as doc (doc.id)}
							<button
								type="button"
								class="mm-file-row"
								data-active={activeDoc?.id === doc.id}
								onclick={() => (selectedId = doc.id)}
							>
								<Icon icon={FileText} size={14} />
								<span class="mm-file-name">{doc.filename}</span>
							</button>
						{/each}
					</div>
				</div>

				<div class="mm-group mm-group-sep">
					<div class="mm-group-head">
						<span class="mm-group-label">
							<Icon icon={Building2} size={13} />
							{m.memory_scope_org()}
						</span>
						{#if canEdit}
							<Button
								variant="ghost"
								size="sm"
								ariaLabel={m.memory_new_file()}
								onclick={() => openCreate('organization')}
							>
								<Icon icon={Plus} size={14} />
							</Button>
						{/if}
					</div>
					<div class="mm-file-list">
						{#each orgDocs as doc (doc.id)}
							<button
								type="button"
								class="mm-file-row"
								data-active={activeDoc?.id === doc.id}
								onclick={() => (selectedId = doc.id)}
							>
								<Icon icon={FileText} size={14} />
								<span class="mm-file-name">{doc.filename}</span>
							</button>
						{/each}
					</div>
				</div>
			</aside>

			<section class="mm-editor-pane">
				{#if activeDoc}
					<div class="mm-editor-head">
						<div class="mm-doc-title">
							<h2 class="mm-filename">{activeDoc.filename}</h2>
							<Badge tone="neutral">
								{activeDoc.scope === 'app' ? m.memory_scope_app() : m.memory_scope_org()}
							</Badge>
						</div>

						<div class="mm-head-actions">
							<Button variant="secondary" size="sm" onclick={() => void openHistory()}>
								<Icon icon={History} size={14} />
								{m.memory_version_history()}
							</Button>
							{#if canEdit && activeDoc.filename.toLowerCase() !== 'memory.md'}
								<Button
									variant="ghost"
									size="sm"
									ariaLabel={m.files_remove()}
									onclick={() => void ondelete(activeDoc.id)}
								>
									<Icon icon={Trash2} size={14} />
								</Button>
							{/if}
							{#if canEdit}
								<Button
									variant="ghost"
									size="sm"
									disabled={!isDirty || saving}
									onclick={() => (draftContent = activeDoc.content)}
								>
									{m.common_cancel()}
								</Button>
								<Button
									variant="primary"
									size="sm"
									disabled={!isDirty || saving || overLimit}
									onclick={() => void onsave(activeDoc.id, draftContent)}
								>
									{saving ? m.showcase_saving() : m.showcase_save()}
								</Button>
							{/if}
						</div>
					</div>

					<div class="mm-toolbar">
						<div class="mm-fmt-group">
							<button type="button" class="mm-fmt-btn" disabled={!canEdit} onclick={() => appendSnippet('## Heading')}>
								H2
							</button>
							<button type="button" class="mm-fmt-btn" disabled={!canEdit} onclick={() => appendSnippet('- Durable note')}>
								List
							</button>
							<button type="button" class="mm-fmt-btn" disabled={!canEdit} onclick={() => appendSnippet('`value`')}>
								Code
							</button>
						</div>
						<Segmented
							ariaLabel={`${activeDoc.filename} mode`}
							options={modeOptions}
							value={editorMode}
							onchange={(v: string) => (editorMode = v as EditorMode)}
						/>
					</div>

					{#if editorMode === 'preview'}
						<div class="mm-preview">
							{#if !draftContent.trim()}
								<p class="mm-muted">{m.memory_placeholder()}</p>
							{:else}
								{#each draftContent.split(/\r?\n/) as line, idx (idx)}
									<p class="mm-preview-line">{line || '\u00a0'}</p>
								{/each}
							{/if}
						</div>
					{:else}
						<textarea
							class="mm-textarea"
							data-mono={editorMode === 'markdown'}
							aria-label={activeDoc.filename}
							placeholder={m.memory_placeholder()}
							disabled={!canEdit}
							bind:value={draftContent}
						></textarea>
					{/if}

					<div class="mm-foot">
						<span class="mm-line-count" data-over={overLimit}>
							{m.memory_lines_count({ count: lineCount, max: maxLines })}
						</span>
					</div>
				{/if}
			</section>
		</div>
	{/if}
</div>

<Dialog open={createOpen} title={m.memory_new_file()} onclose={() => (createOpen = false)}>
	<div class="mm-dialog-body">
		<Input
			label={m.memory_filename_label()}
			placeholder={m.memory_filename_placeholder()}
			bind:value={newFilename}
		/>
	</div>
	{#snippet footer()}
		<Button variant="ghost" onclick={() => (createOpen = false)}>{m.common_cancel()}</Button>
		<Button variant="primary" disabled={!newFilename.trim()} onclick={() => void submitCreate()}>
			{m.memory_create_file()}
		</Button>
	{/snippet}
</Dialog>

<Dialog open={historyOpen} title={m.memory_version_history()} onclose={() => (historyOpen = false)}>
	<div class="mm-history-list">
		{#if historyLoading}
			<Skeleton shape="line" width="100%" height="36px" />
			<Skeleton shape="line" width="100%" height="36px" />
		{:else if history.length === 0}
			<p class="mm-muted">{m.memory_no_history()}</p>
		{:else}
			{#each history as rev (rev.id)}
				<div class="mm-rev-row">
					<div class="mm-rev-copy">
						<span class="mm-rev-date">{new Date(rev.created_at).toLocaleString()}</span>
						<span class="mm-muted">{m.memory_lines_count({ count: rev.line_count, max: maxLines })}</span>
					</div>
					{#if canEdit}
						<Button variant="secondary" size="sm" onclick={() => void handleRestore(rev.id)}>
							{m.memory_restore()}
						</Button>
					{/if}
				</div>
			{/each}
		{/if}
	</div>
</Dialog>

<style>
	.mm-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		color: var(--nv-text);
	}

	.mm-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.mm-split {
		display: grid;
		grid-template-columns: 224px minmax(0, 1fr);
		flex: 1;
		min-height: 420px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.mm-sidebar {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 12px;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.mm-group {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mm-group-sep {
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.mm-group-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.mm-group-label {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.mm-file-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.mm-file-row {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		min-height: 32px;
		padding: 4px 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-family: inherit;
		text-align: start;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.mm-file-row:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.mm-file-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		font-weight: 500;
	}

	.mm-file-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mm-editor-pane {
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}

	.mm-editor-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
		flex-wrap: wrap;
	}

	.mm-doc-title {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.mm-filename {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.mm-head-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.mm-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
		flex-wrap: wrap;
	}

	.mm-fmt-group {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.mm-fmt-btn {
		height: 28px;
		padding: 0 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-family: inherit;
		cursor: pointer;
	}

	.mm-fmt-btn:hover:not(:disabled) {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.mm-textarea {
		flex: 1;
		width: 100%;
		min-height: 260px;
		padding: 16px;
		border: 0;
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-family: var(--nv-font-sans);
		line-height: 1.55;
		resize: none;
	}

	.mm-textarea[data-mono='true'] {
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-sm);
	}

	.mm-textarea:focus-visible {
		outline: none;
	}

	.mm-preview {
		flex: 1;
		min-height: 260px;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
	}

	.mm-preview-line {
		margin: 0;
		font-size: var(--nv-text-md);
		line-height: 1.55;
		color: var(--nv-text);
	}

	.mm-foot {
		display: flex;
		justify-content: flex-end;
		padding: 8px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.mm-line-count {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mm-line-count[data-over='true'] {
		color: var(--nv-danger);
	}

	.mm-muted {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-3);
	}

	.mm-dialog-body,
	.mm-history-list {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mm-rev-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 8px 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
	}

	.mm-rev-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.mm-rev-date {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text);
	}

	@container (max-width: 680px) {
		.mm-split {
			grid-template-columns: 1fr;
		}

		.mm-sidebar {
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
		}
	}
</style>
