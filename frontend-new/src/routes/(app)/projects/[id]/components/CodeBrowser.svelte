<script lang="ts" module>
	import type { PeerCursorTone, PeerCursorUnit } from '$lib/ui/blocks/PeerCursor.svelte';

	export const FILE_DRAG_TYPE = 'application/x-nomi-file';

	export type CodeTokenKind = 'keyword' | 'string' | 'fn' | 'number' | 'type' | 'comment' | 'punct';
	export type CodeToken = { text: string; kind?: CodeTokenKind };
	export type CodeLine = CodeToken[];

	export type CodeBrowserEntry = {
		name: string;
		depth: number;
		kind: 'folder' | 'file' | 'database' | 'text';
		active?: boolean;
		path?: string;
	};

	export type CodeImportResult = { ok: boolean; imported?: number; error?: string };
	export type CodeBrowserState = 'auto' | 'empty' | 'loading' | 'error' | 'populated';

	export type CodeBrowserCursor = {
		id: string;
		name: string;
		x: number;
		y: number;
		unit?: PeerCursorUnit;
		tone?: PeerCursorTone;
		active?: boolean;
	};
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import {
		Check,
		ChevronDown,
		ChevronRight,
		Copy,
		Database,
		FileCode,
		FilePlus,
		FileText,
		Folder,
		FolderOpen,
		GitBranch,
		Link,
		Lock,
		Pencil,
		Save,
		Trash2,
		Upload,
		WrapText,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import PeerCursor from '$lib/ui/blocks/PeerCursor.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type Props = {
		branch?: string;
		tree: CodeBrowserEntry[];
		path: string;
		meta?: string;
		lines: CodeLine[];
		selection?: [number, number];
		editable?: boolean;
		content?: string | null;
		binary?: boolean;
		saving?: boolean;
		state?: CodeBrowserState;
		error?: string | null;
		followLine?: number | null;
		followName?: string | null;
		followTone?: PeerCursorTone;
		cursors?: CodeBrowserCursor[];
		onOpen?: (index: number) => void;
		onAskFile?: () => void;
		onAskLines: (from: number, to: number) => void;
		onSave?: (path: string, content: string) => Promise<boolean> | boolean | void;
		onCreate?: (path: string) => Promise<boolean> | boolean | void;
		onDelete?: (path: string) => Promise<boolean> | boolean | void;
		onImportFiles?: (files: FileList, folder: string) => Promise<CodeImportResult>;
		onImportUrl?: (url: string, path: string) => Promise<CodeImportResult>;
		onImportGit?: (repo: string, ref: string) => Promise<CodeImportResult>;
		onFocusLine?: (line: number) => void;
		onRetry?: () => void;
		onFocusChat?: () => void;
		class?: string;
	};

	let {
		branch,
		tree,
		path,
		meta,
		lines,
		selection,
		editable = false,
		content = null,
		binary = false,
		saving = false,
		state: browserState = 'auto',
		error = null,
		followLine = null,
		followName = null,
		followTone = 'teal',
		cursors = [],
		onOpen,
		onAskLines,
		onSave,
		onCreate,
		onDelete,
		onImportFiles,
		onImportUrl,
		onImportGit,
		onFocusLine,
		onRetry,
		onFocusChat,
		class: className = '',
	}: Props = $props();

	const ICONS = { folder: Folder, file: FileCode, database: Database, text: FileText } as const;

	const initialSelection = () => selection;
	let range = $state<[number, number] | undefined>(initialSelection());
	let anchor = $state<number | undefined>(initialSelection()?.[0]);
	let focusedTreeIdx = $state(0);
	let treeItemEls = $state<HTMLElement[]>([]);
	let lineButtonEls = $state<HTMLButtonElement[]>([]);
	let treeCollapsed = $state(false);
	let mobilePickerOpen = $state(false);
	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	let editing = $state(false);
	let wrapLines = $state(false);
	let canScrollRight = $state(false);
	let draft = $state('');
	let draftForPath = $state<string | null>(null);
	let saveStatus = $state<'idle' | 'saved' | 'error'>('idle');
	let editorGutter = $state<HTMLElement>();
	let editorArea = $state<HTMLTextAreaElement>();
	let codeScrollEl = $state<HTMLDivElement>();
	let muteScrollUntil = 0;

	let addingFile = $state(false);
	let newFilePath = $state('');
	let creatingFile = $state(false);
	let newFileError = $state('');

	let confirmDeletePath = $state<string | null>(null);
	let deletingPath = $state<string | null>(null);

	type ImportTab = 'upload' | 'link' | 'git';
	let importOpen = $state(false);
	let importTab = $state<ImportTab>('upload');
	let importFolder = $state('');
	let importUrl = $state('');
	let importUrlPath = $state('');
	let importGitRepo = $state('');
	let importGitRef = $state('');
	let importFilesList = $state<FileList | null>(null);
	let importing = $state(false);
	let importError = $state('');
	let importSuccess = $state('');

	const closedFolders = new SvelteSet<string>();

	const keyOf = (entry: CodeBrowserEntry, index: number) => entry.path ?? `${index}:${entry.name}`;

	const visibleTree = $derived.by(() => {
		const out: { entry: CodeBrowserEntry; index: number; open: boolean }[] = [];
		let hiddenBelow = Infinity;
		tree.forEach((entry, index) => {
			if (entry.depth > hiddenBelow) return;
			hiddenBelow = Infinity;
			const open = entry.kind === 'folder' && !closedFolders.has(keyOf(entry, index));
			if (entry.kind === 'folder' && !open) hiddenBelow = entry.depth;
			out.push({ entry, index, open });
		});
		return out;
	});

	const resolvedLines = $derived.by<CodeLine[]>(() => {
		if (lines.length > 0) return lines;
		if (content !== null && content.length > 0) {
			return content.split('\n').map((text) => (text ? [{ text }] : []));
		}
		return [];
	});

	const rawText = $derived(
		content !== null
			? content
			: resolvedLines.map((line) => line.map((token) => token.text).join('')).join('\n'),
	);

	const canImport = $derived(Boolean(editable && (onImportFiles || onImportUrl || onImportGit)));
	const dirty = $derived(editing && content !== null && draft !== content);
	const draftLineCount = $derived(Math.max(1, draft.split('\n').length));

	const effectiveState = $derived<Exclude<CodeBrowserState, 'auto'>>(
		browserState !== 'auto'
			? browserState
			: error
				? 'error'
				: !path && tree.length === 0
					? 'empty'
					: path && !binary && content === null && resolvedLines.length === 0
						? 'loading'
						: 'populated',
	);

	const rangeLabel = $derived(
		range ? (range[0] === range[1] ? String(range[0]) : `${range[0]}–${range[1]}`) : '',
	);

	const importTabs = $derived([
		{ value: 'upload', label: m.code_import_upload() },
		{ value: 'link', label: m.code_import_link() },
		{ value: 'git', label: m.code_import_git() },
	]);

	function sanitizeHumanError(raw: string | null | undefined, fallback: string): string {
		if (!raw) return fallback;
		const trimmed = raw.trim();
		if (
			!trimmed ||
			/\b[45]\d{2}\b/.test(trimmed) ||
			/\bERR_[A-Z0-9_]+\b/.test(trimmed) ||
			/\b[a-z]+_[a-z_]+\b/.test(trimmed)
		) {
			return fallback;
		}
		return trimmed;
	}

	const sanitizedError = $derived(
		sanitizeHumanError(error, 'Couldn’t open this file right now. Try again.'),
	);

	$effect(() => {
		const currentPath = path;
		const currentContent = content;
		if (draftForPath !== currentPath) {
			draftForPath = currentPath;
			draft = currentContent ?? '';
			editing = false;
			saveStatus = 'idle';
			confirmDeletePath = null;
			range = selection;
			anchor = selection?.[0];
		} else if (!editing && currentContent !== null && draft !== currentContent) {
			draft = currentContent;
		}
	});

	function resetEditorScroll() {
		if (editorArea) {
			editorArea.scrollLeft = 0;
			editorArea.scrollTop = 0;
		}
		if (editorGutter) {
			editorGutter.scrollTop = 0;
		}
	}

	function updateScrollFade() {
		if (!codeScrollEl || wrapLines || editing) {
			canScrollRight = false;
			return;
		}
		canScrollRight = codeScrollEl.scrollWidth - codeScrollEl.scrollLeft - codeScrollEl.clientWidth > 2;
	}

	function observeScrollFade(node: HTMLElement) {
		const update = () => updateScrollFade();
		const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(update) : null;
		ro?.observe(node);
		queueMicrotask(update);
		return {
			destroy() {
				ro?.disconnect();
			},
		};
	}

	$effect(() => {
		if (!editing) return;
		void tick().then(() => {
			resetEditorScroll();
		});
	});

	$effect(() => {
		void resolvedLines.length;
		void wrapLines;
		void editing;
		void treeCollapsed;
		void path;
		void tick().then(() => updateScrollFade());
	});

	$effect(() => {
		const target = followLine;
		if (!target || !codeScrollEl || resolvedLines.length === 0) return;
		const clamped = Math.max(1, Math.min(resolvedLines.length, target));
		const lineHeight = 24;
		const top = Math.max(
			0,
			(clamped - 1) * lineHeight - codeScrollEl.clientHeight / 2 + lineHeight / 2,
		);
		muteScrollUntil = Date.now() + 260;
		const reduced =
			typeof window !== 'undefined' &&
			window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		codeScrollEl.scrollTo({ top, behavior: reduced ? 'auto' : 'smooth' });
	});

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}

	function toggleFolder(entry: CodeBrowserEntry, index: number, open?: boolean) {
		const key = keyOf(entry, index);
		if (open ?? closedFolders.has(key)) closedFolders.delete(key);
		else closedFolders.add(key);
	}

	function chooseEntry(entry: CodeBrowserEntry, index: number) {
		if (entry.kind === 'folder') {
			toggleFolder(entry, index);
		} else {
			mobilePickerOpen = false;
			onOpen?.(index);
		}
	}

	function handleTreeDragStart(event: DragEvent, entry: CodeBrowserEntry) {
		if (!entry.path || !event.dataTransfer) return;
		event.dataTransfer.effectAllowed = 'copy';
		event.dataTransfer.setData(FILE_DRAG_TYPE, entry.path);
		event.dataTransfer.setData('text/plain', entry.path);
	}

	function handleTreeKeyDown(event: KeyboardEvent, at: number) {
		const row = visibleTree[at];
		if (!row) return;
		const next = event.key === 'ArrowDown' ? at + 1 : event.key === 'ArrowUp' ? at - 1 : -1;
		if (next >= 0 && next < visibleTree.length) {
			event.preventDefault();
			focusedTreeIdx = next;
			treeItemEls[next]?.focus();
		} else if (event.key === 'Enter' || event.key === ' ') {
			event.preventDefault();
			chooseEntry(row.entry, row.index);
		} else if (
			row.entry.kind === 'folder' &&
			(event.key === 'ArrowRight' || event.key === 'ArrowLeft')
		) {
			event.preventDefault();
			toggleFolder(row.entry, row.index, event.key === 'ArrowRight');
		}
	}

	function selected(line: number): boolean {
		return Boolean(range && line >= range[0] && line <= range[1]);
	}

	function pickLine(line: number, extend: boolean) {
		if (extend && anchor !== undefined) {
			range = [Math.min(anchor, line), Math.max(anchor, line)];
		} else {
			anchor = line;
			range = [line, line];
		}
		onFocusLine?.(line);
	}

	function handleRowClick(event: MouseEvent, line: number) {
		if (typeof window !== 'undefined' && window.getSelection()?.toString()) return;
		pickLine(line, event.shiftKey);
	}

	function askFromLine(line: number) {
		if (range && line >= range[0] && line <= range[1]) {
			onAskLines(range[0], range[1]);
			return;
		}
		anchor = line;
		range = [line, line];
		onFocusLine?.(line);
		onAskLines(line, line);
	}

	function handleLineKeyDown(event: KeyboardEvent, line: number) {
		if (event.key === 'Escape' && range) {
			event.preventDefault();
			range = undefined;
			anchor = undefined;
			return;
		}
		const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
		if (!step) return;
		const next = Math.min(resolvedLines.length, Math.max(1, line + step));
		event.preventDefault();
		if (event.shiftKey) {
			if (anchor === undefined) anchor = line;
			range = [Math.min(anchor, next), Math.max(anchor, next)];
			onFocusLine?.(next);
		}
		lineButtonEls[next - 1]?.focus();
	}

	function triggerCopy() {
		if (typeof navigator !== 'undefined') {
			void navigator.clipboard?.writeText(rawText).catch(() => undefined);
		}
		copied = true;
		clearTimeout(copyTimer);
		copyTimer = setTimeout(() => {
			copied = false;
		}, 1800);
	}

	function startEditing() {
		if (!editable || binary || content === null) return;
		draft = content;
		editing = true;
		saveStatus = 'idle';
		void tick().then(() => {
			resetEditorScroll();
			editorArea?.focus({ preventScroll: true });
			resetEditorScroll();
		});
	}

	async function saveDraft() {
		if (!editable || !onSave || !path || saving || !dirty) return;
		saveStatus = 'idle';
		const ok = await onSave(path, draft);
		saveStatus = ok === false ? 'error' : 'saved';
	}

	function handleEditorKeyDown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's') {
			event.preventDefault();
			void saveDraft();
			return;
		}
		if (event.key === 'Escape') {
			event.preventDefault();
			editorArea?.blur();
			return;
		}
		if (event.key === 'Tab' && !event.shiftKey && editorArea) {
			event.preventDefault();
			const start = editorArea.selectionStart;
			const end = editorArea.selectionEnd;
			draft = `${draft.slice(0, start)}  ${draft.slice(end)}`;
			void tick().then(() => {
				if (!editorArea) return;
				editorArea.selectionStart = editorArea.selectionEnd = start + 2;
			});
		}
	}

	function emitCodeScrollLine() {
		updateScrollFade();
		if (!onFocusLine || !codeScrollEl || Date.now() < muteScrollUntil || resolvedLines.length === 0) {
			return;
		}
		const centerLine = Math.max(
			1,
			Math.min(
				resolvedLines.length,
				Math.floor((codeScrollEl.scrollTop + codeScrollEl.clientHeight / 2) / 24) + 1,
			),
		);
		onFocusLine(centerLine);
	}

	function emitEditorCursorLine() {
		if (!onFocusLine || !editorArea) return;
		const pos = editorArea.selectionStart ?? 0;
		const line = draft.slice(0, pos).split('\n').length;
		onFocusLine(line);
	}

	async function submitNewFile(event?: SubmitEvent) {
		event?.preventDefault();
		const target = newFilePath.trim().replace(/^\/+/, '');
		if (!target || target.includes('..') || target.endsWith('/')) {
			newFileError = m.code_new_file_placeholder();
			return;
		}
		if (!onCreate) return;
		creatingFile = true;
		newFileError = '';
		const ok = await onCreate(target);
		creatingFile = false;
		if (ok === false) {
			newFileError = 'Couldn’t create that file. Try another path.';
			return;
		}
		addingFile = false;
		newFilePath = '';
		draftForPath = target;
		draft = '';
		editing = true;
		void tick().then(() => {
			resetEditorScroll();
			editorArea?.focus({ preventScroll: true });
			resetEditorScroll();
		});
	}

	async function confirmDelete(target: string) {
		if (!onDelete || deletingPath) return;
		deletingPath = target;
		const ok = await onDelete(target);
		deletingPath = null;
		if (ok !== false) {
			confirmDeletePath = null;
			if (target === path) editing = false;
		}
	}

	function openImport(tab: ImportTab = 'upload') {
		importTab = tab;
		importError = '';
		importSuccess = '';
		importOpen = true;
	}

	async function submitImport(event: SubmitEvent) {
		event.preventDefault();
		if (importing) return;
		importError = '';
		importSuccess = '';
		importing = true;
		let res: CodeImportResult = { ok: false };
		try {
			if (importTab === 'upload') {
				if (!importFilesList?.length || !onImportFiles) {
					importError = m.code_import_upload_hint();
					return;
				}
				res = await onImportFiles(importFilesList, importFolder.trim());
			} else if (importTab === 'link') {
				if (!importUrl.trim() || !onImportUrl) {
					importError = m.code_import_link_placeholder();
					return;
				}
				res = await onImportUrl(importUrl.trim(), importUrlPath.trim());
			} else {
				if (!importGitRepo.trim() || !onImportGit) {
					importError = m.code_import_git_placeholder();
					return;
				}
				res = await onImportGit(importGitRepo.trim(), importGitRef.trim());
			}
		} finally {
			importing = false;
		}
		if (!res.ok) {
			importError = sanitizeHumanError(res.error, 'Couldn’t import those files right now. Try again.');
			return;
		}
		importSuccess = m.code_import_done({ count: res.imported ?? 1 });
		importUrl = '';
		importUrlPath = '';
		importGitRepo = '';
		importGitRef = '';
		importFilesList = null;
		setTimeout(() => {
			importOpen = false;
			importSuccess = '';
		}, 900);
	}
</script>

<div
	class={`cb-shell ${className}`.trim()}
	data-tree-collapsed={treeCollapsed ? 'true' : undefined}
	data-editing={editing ? 'true' : 'false'}
>
	{#if !treeCollapsed}
		<aside class="cb-sidebar" aria-label={m.files_title()}>
			<div class="cb-side-head">
				<span class="cb-side-title">
					<span class="cb-side-caps">{m.files_title()}</span>
					{#if branch}
						<span class="cb-branch">· {branch}</span>
					{/if}
				</span>
				{#if editable}
					<div class="cb-side-actions">
						{#if onCreate}
							<button
								type="button"
								class="cb-icon-btn"
								title={m.code_new_file()}
								aria-label={m.code_new_file()}
								onclick={() => {
									addingFile = true;
									newFileError = '';
								}}
							>
								<Icon icon={FilePlus} size={14} />
							</button>
						{/if}
						{#if canImport}
							<button
								type="button"
								class="cb-icon-btn"
								title={m.code_import()}
								aria-label={m.code_import()}
								onclick={() => openImport('upload')}
							>
								<Icon icon={Upload} size={14} />
							</button>
						{/if}
					</div>
				{/if}
			</div>

			{#if addingFile}
				<form class="cb-new-form" onsubmit={(e) => void submitNewFile(e)}>
					<Input
						bind:value={newFilePath}
						label={m.code_new_file()}
						size="sm"
						placeholder={m.code_new_file_placeholder()}
						error={newFileError || undefined}
					/>
					<div class="cb-new-actions">
						<Button variant="ghost" size="sm" onclick={() => (addingFile = false)}>
							<span>{m.code_cancel()}</span>
						</Button>
						<Button type="submit" variant="primary" size="sm" loading={creatingFile}>
							<span>{m.code_create()}</span>
						</Button>
					</div>
				</form>
			{/if}

			<div role="tree" aria-label={m.files_title()} class="cb-tree" data-nv-scroll use:keyboardScroll>
				{#each visibleTree as { entry, index, open }, at (keyOf(entry, index))}
					<div
						bind:this={treeItemEls[at]}
						role="treeitem"
						aria-level={entry.depth + 1}
						aria-selected={entry.active ?? false}
						aria-expanded={entry.kind === 'folder' ? open : undefined}
						tabindex={at === focusedTreeIdx ? 0 : -1}
						draggable={entry.kind !== 'folder' && Boolean(entry.path)}
						class="cb-tree-row"
						data-active={entry.active ? 'true' : undefined}
						style:padding-inline-start={`${8 + Math.min(entry.depth, 5) * 12}px`}
						onclick={() => chooseEntry(entry, index)}
						onkeydown={(event) => handleTreeKeyDown(event, at)}
						ondragstart={(event) => handleTreeDragStart(event, entry)}
					>
						<span class="cb-tree-ic" aria-hidden="true">
							<Icon icon={entry.kind === 'folder' && open ? FolderOpen : ICONS[entry.kind]} size={14} />
						</span>
						<span class="cb-tree-name">{entry.name}</span>
						{#if editable && onDelete && entry.kind !== 'folder' && entry.path}
							{#if confirmDeletePath === entry.path}
								<button
									type="button"
									class="cb-del-confirm"
									disabled={deletingPath === entry.path}
									onclick={(event) => {
										event.stopPropagation();
										void confirmDelete(entry.path!);
									}}
								>
									{m.code_delete_file()}
								</button>
							{:else}
								<button
									type="button"
									class="cb-row-del"
									aria-label={`${m.code_delete_file()} ${entry.path}`}
									onclick={(event) => {
										event.stopPropagation();
										confirmDeletePath = entry.path!;
									}}
								>
									<Icon icon={Trash2} size={12} />
								</button>
							{/if}
						{/if}
					</div>
				{/each}
			</div>
		</aside>
	{/if}

	<div class="cb-main">
		<div class="cb-mobile-picker-bar">
			<button
				type="button"
				class="cb-mobile-picker-btn"
				aria-expanded={mobilePickerOpen}
				onclick={() => (mobilePickerOpen = !mobilePickerOpen)}
			>
				<Icon icon={mobilePickerOpen ? ChevronDown : ChevronRight} size={15} />
				<span class="cb-mobile-picker-label">{m.files_title()}</span>
			</button>
			{#if editable && (onCreate || canImport)}
				<div class="cb-mobile-picker-acts">
					{#if onCreate}
						<button
							type="button"
							class="cb-mobile-act-btn"
							aria-label={m.code_new_file()}
							onclick={() => {
								mobilePickerOpen = true;
								addingFile = true;
							}}
						>
							<Icon icon={FilePlus} size={16} />
						</button>
					{/if}
					{#if canImport}
						<button
							type="button"
							class="cb-mobile-act-btn"
							aria-label={m.code_import()}
							onclick={() => openImport('upload')}
						>
							<Icon icon={Upload} size={16} />
						</button>
					{/if}
				</div>
			{/if}
		</div>

		{#if mobilePickerOpen}
			<div class="cb-mobile-drawer" data-nv-scroll use:keyboardScroll>
				{#if addingFile}
					<form class="cb-new-form" onsubmit={(e) => void submitNewFile(e)}>
						<Input
							bind:value={newFilePath}
							label={m.code_new_file()}
							size="md"
							placeholder={m.code_new_file_placeholder()}
							error={newFileError || undefined}
						/>
						<div class="cb-new-actions">
							<Button variant="secondary" size="sm" onclick={() => (addingFile = false)}>
								<span>{m.code_cancel()}</span>
							</Button>
							<Button type="submit" variant="primary" size="sm" loading={creatingFile}>
								<span>{m.code_create()}</span>
							</Button>
						</div>
					</form>
				{/if}
				<div class="cb-mobile-list">
					{#each visibleTree as { entry, index, open } (keyOf(entry, index))}
						<button
							type="button"
							class="cb-mobile-row"
							data-active={entry.active ? 'true' : undefined}
							style:padding-inline-start={`${12 + Math.min(entry.depth, 4) * 12}px`}
							onclick={() => chooseEntry(entry, index)}
						>
							<Icon icon={entry.kind === 'folder' && open ? FolderOpen : ICONS[entry.kind]} size={15} />
							<span class="cb-tree-name">{entry.name}</span>
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<header class="cb-head">
			<div class="cb-head-id">
				<button
					type="button"
					class="cb-tree-toggle"
					aria-label={treeCollapsed ? 'Show file tree' : 'Hide file tree'}
					aria-pressed={!treeCollapsed}
					onclick={() => (treeCollapsed = !treeCollapsed)}
				>
					<Icon icon={treeCollapsed ? ChevronRight : ChevronDown} size={14} />
				</button>
				<span class="cb-file-ic" aria-hidden="true"><Icon icon={FileCode} size={14} /></span>
				<span class="cb-path">
					{path || m.files_title()}
					{#if dirty}
						<span class="cb-dirty" title={m.code_unsaved()}>●</span>
					{/if}
				</span>
				{#if saveStatus === 'saved'}
					<Badge tone="accent">{m.code_saved()}</Badge>
				{:else if saveStatus === 'error'}
					<Badge tone="danger">Couldn’t save</Badge>
				{:else if meta}
					<span class="cb-meta">{meta}</span>
				{/if}
				{#if path && !binary && effectiveState === 'populated'}
					<button
						type="button"
						class="cb-wrap-btn"
						aria-label={wrapLines ? 'Disable wrap' : 'Wrap lines'}
						aria-pressed={wrapLines}
						data-active={wrapLines ? 'true' : undefined}
						title={wrapLines ? 'Disable wrap' : 'Wrap lines'}
						onclick={() => (wrapLines = !wrapLines)}
					>
						<Icon icon={WrapText} size={13} />
						<span class="cb-wrap-label">Wrap</span>
					</button>
				{/if}
				{#if editable && onDelete && path && confirmDeletePath !== path}
					<button
						type="button"
						class="cb-delete-icon"
						aria-label={m.code_delete_file()}
						title={m.code_delete_file()}
						onclick={() => (confirmDeletePath = path)}
					>
						<Icon icon={Trash2} size={14} />
					</button>
				{/if}
			</div>

			<div
				class="cb-head-actions"
				data-single-top={!(editing || (editable && !binary && content !== null && onSave)) ? 'true' : undefined}
			>
				{#if path && !binary && effectiveState === 'populated' && !editing}
					<button
						type="button"
						class="cb-copy-btn"
						data-code-copy=""
						data-copied={copied ? 'true' : undefined}
						aria-label={copied ? m.copy_done() : m.code_copy()}
						onclick={triggerCopy}
					>
						<span class="cb-swap-wrap" aria-hidden="true">
							<span class="cb-swap-icon" data-shown={!copied ? 'true' : 'false'}>
								<Icon icon={Copy} size={13} />
							</span>
							<span class="cb-swap-icon" data-shown={copied ? 'true' : 'false'}>
								<Icon icon={Check} size={13} />
							</span>
						</span>
						<span class="cb-copy-label">{copied ? m.copy_done() : m.code_copy()}</span>
					</button>
				{/if}

				{#if editable && !binary && content !== null && onSave}
					{#if editing}
						<Button variant="primary" size="sm" class="cb-save-btn" disabled={!dirty} loading={saving} onclick={() => void saveDraft()}>
							<Icon icon={Save} size={13} />
							<span>{saving ? m.code_saving() : m.code_save()}</span>
						</Button>
						<Button
							variant="secondary"
							size="sm"
							onclick={() => {
								editing = false;
								draft = content ?? '';
							}}
						>
							<Icon icon={Check} size={13} />
							<span>{m.code_done_editing()}</span>
						</Button>
					{:else}
						<Button variant="secondary" size="sm" class="cb-edit-btn" ariaLabel={m.code_edit()} onclick={startEditing}>
							<Icon icon={Pencil} size={13} />
							<span class="cb-edit-label">{m.code_edit()}</span>
						</Button>
					{/if}
				{/if}
			</div>
		</header>

		{#if editable && onDelete && path && confirmDeletePath === path}
			<div class="cb-delete-bar" role="alert">
				<span class="cb-delete-prompt">{m.code_delete_file()}?</span>
				<div class="cb-delete-actions">
					<Button variant="ghost" size="sm" onclick={() => (confirmDeletePath = null)}>
						<span>{m.code_cancel()}</span>
					</Button>
					<Button
						variant="danger"
						size="sm"
						loading={deletingPath === path}
						onclick={() => void confirmDelete(path)}
					>
						<Icon icon={Trash2} size={13} />
						<span>{m.code_delete_file()}</span>
					</Button>
				</div>
			</div>
		{/if}

		<div class="cb-viewport" data-editing={editing ? 'true' : 'false'} data-wrap={wrapLines ? 'true' : undefined}>
			{#if cursors.length > 0 && !editing}
				<div class="cb-cursors" data-peer-cursor-host="">
					{#each cursors as cursor (cursor.id)}
						<PeerCursor
							name={cursor.name}
							x={cursor.x}
							y={cursor.y}
							unit={cursor.unit ?? 'percent'}
							tone={cursor.tone}
							active={cursor.active ?? true}
						/>
					{/each}
				</div>
			{/if}

			{#if effectiveState === 'empty'}
				<div class="cb-state-wrap">
					<StateBanner
						kind="empty"
						title={m.workspace_no_files_title()}
						detail={m.workspace_no_files_body()}
						actionLabel={onFocusChat ? m.workspace_chat() : undefined}
						onAction={onFocusChat}
					/>
					{#if editable && (onCreate || canImport)}
						<div class="cb-empty-tools">
							{#if onCreate}
								<Button variant="primary" size="sm" onclick={() => (addingFile = true)}>
									<Icon icon={FilePlus} size={13} />
									<span>{m.code_new_file()}</span>
								</Button>
							{/if}
							{#if canImport}
								<Button variant="secondary" size="sm" onclick={() => openImport('upload')}>
									<Icon icon={Upload} size={13} />
									<span>{m.code_import()}</span>
								</Button>
							{/if}
						</div>
					{/if}
				</div>
			{:else if effectiveState === 'loading'}
				<div class="cb-loading-wrap" role="status" aria-label={m.code_reading()}>
					<Skeleton shape="line" width="58%" height="14px" />
					<Skeleton shape="line" width="82%" height="14px" />
					<Skeleton shape="line" width="66%" height="14px" />
					<Skeleton shape="line" width="90%" height="14px" />
					<Skeleton shape="line" width="44%" height="14px" />
				</div>
			{:else if effectiveState === 'error'}
				<div class="cb-state-wrap">
					<StateBanner
						kind="error"
						title="Couldn’t open this file"
						detail={sanitizedError}
						actionLabel={onRetry ? 'Try again' : undefined}
						onAction={onRetry}
					/>
				</div>
			{:else if binary}
				<div class="cb-state-wrap">
					<StateBanner
						kind="empty"
						title={m.code_binary()}
						detail="This file can’t be previewed as text."
					/>
				</div>
			{:else if editing && content !== null}
				<div class="cb-editor-wrap">
					<div bind:this={editorGutter} aria-hidden="true" class="cb-editor-gutter">
						{#each Array.from({ length: draftLineCount }, (_, i) => i + 1) as n (n)}
							<div class="cb-editor-ln">{n}</div>
						{/each}
					</div>
					<textarea
						bind:this={editorArea}
						bind:value={draft}
						aria-label={path}
						wrap={wrapLines ? 'soft' : 'off'}
						spellcheck="false"
						autocapitalize="off"
						autocomplete="off"
						class="cb-editor-input outline-none"
						data-wrap={wrapLines ? 'true' : undefined}
						onscroll={() => {
							if (editorGutter && editorArea) editorGutter.scrollTop = editorArea.scrollTop;
							emitEditorCursorLine();
						}}
						onclick={emitEditorCursorLine}
						onkeyup={emitEditorCursorLine}
						onkeydown={handleEditorKeyDown}
					></textarea>
				</div>
			{:else}
				<div
					bind:this={codeScrollEl}
					use:keyboardScroll
					use:observeScrollFade
					data-nv-scroll
					role="region"
					aria-label={path || m.workspace_code()}
					class="cb-code-scroll"
					onscroll={emitCodeScrollLine}
				>
					<code class="cb-code-block" data-wrap={wrapLines ? 'true' : undefined}>
						{#each resolvedLines as line, index (index)}
							{@const n = index + 1}
							<span
								data-line={n}
								data-selected={selected(n) ? 'true' : undefined}
								data-followed={followLine === n ? 'true' : undefined}
								class="cb-code-row"
							>
								<button
									bind:this={lineButtonEls[index]}
									type="button"
									aria-label={m.code_line({ n: String(n) })}
									aria-pressed={selected(n)}
									class="cb-ln-btn"
									data-selected={selected(n) ? 'true' : undefined}
									onclick={(event) => pickLine(n, event.shiftKey)}
									onkeydown={(event) => handleLineKeyDown(event, n)}
								>
									{n}
								</button>
								<span
									class="cb-code-text"
									role="presentation"
									onclick={(event) => handleRowClick(event, n)}
								>
									{#each line as token, part (part)}<span class="cb-tok" data-token={token.kind}>{token.text}</span>{/each}
								</span>
								{#if followLine === n && followName}
									<span class="cb-follow-badge" data-follow-badge="" data-tone={followTone}>
										{followName}
									</span>
								{/if}
								<button
									type="button"
									class="cb-line-ask"
									aria-label={m.code_ask_line_single({ name: 'Koda', n: String(n) })}
									onclick={(event) => {
										event.stopPropagation();
										askFromLine(n);
									}}
								>
									<Mascot agent="koda" size={16} live={false} />
									<span>{m.code_ask_line_short({ name: 'Koda' })}</span>
								</button>
							</span>
						{/each}
					</code>
				</div>
				{#if canScrollRight && !wrapLines}
					<div class="cb-code-fade" aria-hidden="true"></div>
				{/if}

				{#if range}
					<div class="cb-selection-dock">
						<button
							type="button"
							class="cb-selection-cta"
							onclick={() => range && onAskLines(range[0], range[1])}
						>
							<Mascot agent="koda" size={16} live />
							<span>
								{range[0] === range[1]
									? m.code_ask_line_single({ name: 'Koda', n: String(range[0]) })
									: m.code_ask_lines({ name: 'Koda', range: rangeLabel })}
							</span>
						</button>
					</div>
				{/if}
			{/if}
		</div>

		<footer class="cb-foot">
			{#if editable}
				<Icon icon={Pencil} size={12} />
				<span class="cb-hint-desktop">{m.code_editable_hint({ name: 'Koda' })}</span>
				<span class="cb-hint-touch">Edit directly and tap Save to update, or ask Koda in the chat.</span>
			{:else}
				<Icon icon={Lock} size={12} />
				<span>{m.code_readonly({ name: 'Koda' })}</span>
			{/if}
		</footer>
	</div>
</div>

<Dialog bind:open={importOpen} title={m.code_import_title()} size="md">
	<form id="cb-import-form" class="cb-import-form" onsubmit={(e) => void submitImport(e)}>
		<Segmented
			options={importTabs}
			value={importTab}
			ariaLabel={m.code_import_title()}
			onchange={(next) => {
				importTab = next as ImportTab;
				importError = '';
			}}
		/>

		{#if importTab === 'upload'}
			<p class="cb-import-hint">{m.code_import_upload_hint()}</p>
			<input
				type="file"
				multiple
				aria-label={m.code_import_upload_hint()}
				class="cb-file-input"
				onchange={(e) => (importFilesList = (e.currentTarget as HTMLInputElement).files)}
			/>
			<Input
				bind:value={importFolder}
				label="Target folder"
				placeholder={m.code_import_folder_placeholder()}
			/>
		{:else if importTab === 'link'}
			<Input
				bind:value={importUrl}
				type="text"
				inputmode="url"
				label="File or archive URL"
				placeholder={m.code_import_link_placeholder()}
			/>
			<Input
				bind:value={importUrlPath}
				label="Save as path"
				placeholder={m.code_import_path_placeholder()}
			/>
		{:else}
			<Input
				bind:value={importGitRepo}
				label="Repository"
				placeholder={m.code_import_git_placeholder()}
			/>
			<Input
				bind:value={importGitRef}
				label="Branch or tag"
				placeholder={m.code_import_ref_placeholder()}
			/>
		{/if}

		{#if importError}
			<StateBanner kind="error" title="Import didn’t finish" detail={importError} />
		{/if}
		{#if importSuccess}
			<div class="cb-import-ok" role="status">
				<Icon icon={Check} size={14} />
				<span>{importSuccess}</span>
			</div>
		{/if}
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="sm" onclick={() => (importOpen = false)}>
			<span>{m.code_cancel()}</span>
		</Button>
		<Button type="submit" form="cb-import-form" variant="primary" size="sm" loading={importing}>
			<Icon icon={importTab === 'git' ? GitBranch : importTab === 'link' ? Link : Upload} size={13} />
			<span>{importing ? m.code_importing() : m.code_import_action()}</span>
		</Button>
	{/snippet}
</Dialog>

<style>
	.cb-shell {
		container-type: inline-size;
		position: relative;
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		border-radius: 0;
		border: 0;
		background: var(--nv-bg);
	}

	.cb-sidebar {
		display: flex;
		width: 184px;
		flex-shrink: 0;
		flex-direction: column;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.cb-side-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 12px 12px 8px 16px;
		border-bottom: 0;
	}

	.cb-side-title {
		display: inline-flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 4px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: inherit;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.cb-side-caps {
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
	}

	.cb-branch {
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.cb-side-actions {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}

	.cb-icon-btn,
	.cb-tree-toggle {
		display: inline-flex;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-icon-btn:hover,
		.cb-tree-toggle:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.cb-new-form {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.cb-new-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}

	.cb-tree {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 4px 12px 12px;
	}

	.cb-tree-row {
		display: flex;
		min-height: 32px;
		align-items: center;
		gap: 8px;
		padding-inline-end: 8px;
		border-radius: 7px;
		color: var(--nv-text-2);
		font-family: inherit;
		font-size: 12.5px;
		cursor: pointer;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.cb-tree-row[data-active='true'] {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
		box-shadow: var(--nv-specular);
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-tree-row:hover:not([data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.cb-tree-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: inherit;
		opacity: 0.78;
	}

	.cb-tree-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cb-row-del {
		display: inline-flex;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		opacity: 0;
		transition:
			opacity var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			background var(--nv-dur-fast) ease;
	}

	.cb-tree-row:focus-within .cb-row-del,
	.cb-row-del:focus-visible {
		opacity: 1;
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-tree-row:hover .cb-row-del {
			opacity: 1;
		}

		.cb-row-del:hover {
			background: var(--nv-danger-soft);
			color: var(--nv-danger);
		}
	}

	.cb-del-confirm {
		flex-shrink: 0;
		padding: 4px 8px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: var(--nv-danger);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		cursor: pointer;
	}

	.cb-main {
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.cb-mobile-picker-bar,
	.cb-mobile-drawer {
		display: none;
	}

	.cb-head {
		display: flex;
		min-height: 48px;
		flex-shrink: 0;
		flex-wrap: nowrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.cb-head-id {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 4px;
		overflow: hidden;
	}

	.cb-head-id :global(.nv-badge) {
		flex-shrink: 0;
	}

	.cb-file-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.cb-path {
		min-width: 0;
		flex: 0 1 auto;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
	}

	.cb-dirty {
		margin-inline-start: 4px;
		color: var(--nv-accent);
	}

	.cb-meta {
		min-width: 0;
		flex: 0 100 auto;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.cb-head-actions {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		max-width: 100%;
	}

	.cb-copy-btn {
		display: inline-flex;
		height: 30px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 4px;
		padding: 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		box-shadow: var(--nv-specular);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cb-copy-btn:not(:disabled):active {
		transform: scale(0.96);
	}

	.cb-copy-btn[data-copied='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
		color: var(--nv-accent-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-copy-btn:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.cb-swap-wrap {
		display: grid;
		place-items: center;
		width: 13px;
		height: 13px;
	}

	.cb-swap-icon {
		grid-area: 1 / 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.cb-swap-icon[data-shown='false'] {
		opacity: 0;
		pointer-events: none;
	}

	.cb-swap-icon[data-shown='true'] {
		opacity: 1;
	}

	@media (prefers-reduced-motion: no-preference) {
		.cb-swap-icon {
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				transform var(--nv-dur-base) var(--nv-ease-out),
				filter var(--nv-dur-base) var(--nv-ease-out);
		}

		.cb-swap-icon[data-shown='false'] {
			transform: scale(0.5);
			filter: blur(3px);
		}

		.cb-swap-icon[data-shown='true'] {
			transform: scale(1);
			filter: blur(0);
		}
	}

	.cb-viewport {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.cb-cursors {
		position: absolute;
		inset: 0;
		z-index: 10;
		overflow: clip;
		pointer-events: none;
	}

	.cb-state-wrap,
	.cb-loading-wrap {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		padding: 20px 16px;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.cb-empty-tools {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}

	.cb-code-scroll {
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding-block: 12px;
	}

	.cb-code-fade {
		position: absolute;
		inset-block: 0;
		inset-inline-end: 0;
		z-index: 4;
		width: 28px;
		pointer-events: none;
		background: linear-gradient(to left, var(--nv-bg), transparent);
	}

	.cb-code-block[data-wrap='true'] {
		min-width: 0;
		width: 100%;
	}

	.cb-code-block {
		display: flex;
		min-width: max-content;
		flex-direction: column;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.75;
		color: var(--nv-text);
		user-select: text;
		-webkit-user-select: text;
	}

	.cb-code-row {
		position: relative;
		display: flex;
		min-width: 100%;
		min-height: 24px;
		align-items: center;
		padding-inline-end: 12px;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.cb-code-row[data-selected='true'] {
		background: var(--nv-accent-soft);
	}

	.cb-code-row[data-followed='true'] {
		background: color-mix(in oklab, var(--nv-info-soft) 80%, transparent);
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-code-row:not([data-selected='true']):hover {
			background: color-mix(in oklab, var(--nv-accent) 7%, transparent);
		}

		.cb-code-row:hover .cb-ln-btn {
			color: var(--nv-accent-text);
		}
	}

	.cb-line-ask {
		position: sticky;
		right: 12px;
		z-index: 3;
		display: inline-flex;
		height: 22px;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
		margin-inline-start: auto;
		padding: 0 8px;
		border: 1px solid var(--nv-accent);
		border-radius: var(--nv-r-pill);
		background: color-mix(in oklab, var(--nv-accent-soft) 90%, var(--nv-bg));
		color: var(--nv-accent-text);
		font-family: var(--nv-font-sans, inherit);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1;
		white-space: nowrap;
		cursor: pointer;
		opacity: 0;
		transition:
			opacity var(--nv-dur-fast) ease,
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cb-code-row:hover .cb-line-ask,
	.cb-code-row:focus-within .cb-line-ask,
	.cb-code-row[data-selected='true'] .cb-line-ask {
		opacity: 1;
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-line-ask:hover {
			background: var(--nv-accent);
			color: var(--nv-accent-ink);
		}
	}

	.cb-line-ask:active {
		transform: scale(0.96);
	}

	.cb-ln-btn {
		position: sticky;
		left: 0;
		z-index: 2;
		display: inline-flex;
		width: 44px;
		min-height: 24px;
		flex-shrink: 0;
		align-items: center;
		justify-content: flex-end;
		padding-inline: 8px;
		border: 0;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
		font-family: inherit;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		cursor: pointer;
		user-select: none;
		-webkit-user-select: none;
		transition: color var(--nv-dur-fast) ease;
	}

	.cb-code-row[data-selected='true'] .cb-ln-btn {
		background: color-mix(in oklab, var(--nv-accent) 14%, var(--nv-bg));
	}

	.cb-code-row[data-followed='true'] .cb-ln-btn {
		background: color-mix(in oklab, var(--nv-info) 14%, var(--nv-bg));
	}

	.cb-ln-btn[data-selected='true'] {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-ln-btn:hover {
			color: var(--nv-text);
		}
	}

	.cb-code-text {
		padding-inline-start: 12px;
		white-space: pre;
	}

	.cb-code-block[data-wrap='true'] .cb-code-text {
		min-width: 0;
		flex: 1;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.cb-tok[data-token='keyword'] {
		color: var(--nv-violet);
	}

	.cb-tok[data-token='string'] {
		color: var(--nv-warn);
	}

	.cb-tok[data-token='fn'] {
		color: var(--nv-info);
	}

	.cb-tok[data-token='number'] {
		color: var(--nv-danger);
	}

	.cb-tok[data-token='type'] {
		color: var(--nv-accent-text);
	}

	.cb-tok[data-token='comment'] {
		color: var(--nv-text-3);
	}

	.cb-tok[data-token='punct'] {
		color: var(--nv-text-2);
	}

	.cb-follow-badge {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		padding: 0 8px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-family: inherit;
		font-size: var(--nv-text-meta);
		font-weight: 600;
	}

	.cb-follow-badge[data-tone='orange'] {
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
	}

	.cb-selection-dock {
		display: flex;
		flex-shrink: 0;
		justify-content: center;
		padding: 8px 12px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.cb-selection-cta {
		display: inline-flex;
		min-height: 36px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 0 16px;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-control);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		box-shadow: var(--nv-shadow-card);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cb-selection-cta:not(:disabled):active {
		transform: scale(0.96);
	}

	.cb-editor-wrap {
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		background: var(--nv-bg);
		transition: box-shadow var(--nv-dur-fast) ease;
	}

	.cb-editor-wrap:focus-within {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.cb-editor-gutter {
		width: 48px;
		flex-shrink: 0;
		overflow: hidden;
		padding: 12px 12px 12px 0;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-align: end;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 14px;
		line-height: 1.714286;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
		user-select: none;
		-webkit-user-select: none;
	}

	.cb-editor-ln {
		height: 1.714286em;
		line-height: 1.714286;
	}

	.cb-editor-input {
		min-width: 0;
		min-height: 0;
		flex: 1;
		resize: none;
		overflow: auto;
		overscroll-behavior: contain;
		white-space: pre;
		padding: 12px 16px;
		border: 0;
		outline: none;
		background: var(--nv-bg);
		color: var(--nv-text);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: 14px;
		line-height: 1.714286;
	}

	.cb-editor-input[data-wrap='true'] {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.cb-editor-input:focus-visible {
		outline: none;
	}

	.cb-wrap-btn {
		display: inline-flex;
		height: 28px;
		margin-inline-start: auto;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 4px;
		padding: 0 8px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.cb-wrap-btn[data-active='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, var(--nv-border));
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.cb-head-actions :global(.cb-save-btn:disabled) {
		opacity: 1;
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text-2);
	}

	.cb-head-actions :global(.cb-save-btn:not(:disabled)) {
		background: var(--nv-accent);
		border-color: transparent;
		color: var(--nv-accent-ink);
	}

	.cb-delete-icon {
		display: inline-flex;
		width: 30px;
		height: 30px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-delete-icon:hover {
			background: var(--nv-danger-soft);
			color: var(--nv-danger);
		}
	}

	.cb-delete-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		border-bottom: 1px solid color-mix(in oklab, var(--nv-danger) 35%, var(--nv-border));
		background: var(--nv-danger-soft);
	}

	.cb-delete-prompt {
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-danger);
	}

	.cb-delete-actions {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.cb-foot {
		display: flex;
		min-height: 36px;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.cb-import-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.cb-import-hint {
		margin: 0;
		font-size: var(--nv-text-body);
		color: var(--nv-text-2);
	}

	.cb-file-input {
		width: 100%;
		min-height: 44px;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
	}

	.cb-import-ok {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.cb-hint-touch {
		display: none;
	}

	@media (max-width: 768px), (pointer: coarse) {
		.cb-hint-desktop {
			display: none;
		}

		.cb-hint-touch {
			display: inline;
		}

		.cb-tree-toggle {
			width: 40px;
			height: 40px;
		}

		.cb-editor-input,
		.cb-editor-gutter {
			font-size: 16px;
			line-height: 1.625;
		}

		.cb-editor-ln {
			height: 1.625em;
			line-height: 1.625;
		}
	}

	.cb-copy-label,
	.cb-edit-label {
		display: inline-flex;
		align-items: center;
	}

	@container (min-width: 561px) {
		.cb-shell[data-editing='false'] .cb-foot {
			display: none;
		}

		.cb-file-ic,
		.cb-meta,
		.cb-wrap-label,
		.cb-copy-label,
		.cb-edit-label {
			display: none;
		}

		.cb-head-id {
			flex: 1 1 0;
		}

		.cb-path {
			font-size: 12.5px;
			font-weight: 400;
			color: var(--nv-text-2);
		}

		.cb-tree-toggle,
		.cb-wrap-btn,
		.cb-delete-icon,
		.cb-copy-btn {
			width: 24px;
			height: 24px;
			padding: 0;
			border-color: transparent;
			background: transparent;
			color: var(--nv-text-3);
			box-shadow: none;
		}

		.cb-head-actions {
			flex-wrap: nowrap;
			gap: 4px;
			margin-inline-start: auto;
		}

		.cb-head-actions :global(.cb-edit-btn) {
			width: 24px;
			min-width: 24px;
			height: 24px;
			padding: 0;
			border-color: transparent;
			background: transparent;
			color: var(--nv-text-3);
			box-shadow: none;
		}
	}

	@media (hover: hover) and (pointer: fine) {
		.cb-wrap-btn:hover,
		.cb-copy-btn:hover,
		.cb-head-actions :global(.cb-edit-btn:hover) {
			background: var(--nv-surface-hover);
			border-color: transparent;
			color: var(--nv-text);
		}
	}

	@container (min-width: 561px) and (max-width: 860px) {
		.cb-sidebar {
			width: 168px;
		}

		.cb-tree-toggle {
			display: inline-flex;
			width: 28px;
			height: 28px;
		}
	}

	@container (max-width: 560px) {
		.cb-sidebar,
		.cb-tree-toggle {
			display: none;
		}

		.cb-wrap-btn {
			width: 44px;
			height: 44px;
			padding: 0;
			border-radius: var(--nv-r-md);
		}

		.cb-wrap-label {
			display: none;
		}

		.cb-meta {
			display: none;
		}

		.cb-mobile-picker-bar {
			display: flex;
			align-items: center;
			gap: 8px;
			padding: 8px 12px;
			border-bottom: 1px solid var(--nv-border);
			background: var(--nv-surface);
		}

		.cb-mobile-picker-btn {
			display: flex;
			min-width: 0;
			min-height: 44px;
			flex: 1;
			align-items: center;
			gap: 8px;
			padding: 0 12px;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-bg);
			color: var(--nv-text);
			font-size: var(--nv-text-control);
			font-weight: 600;
			text-align: start;
			cursor: pointer;
			touch-action: manipulation;
			user-select: none;
			-webkit-user-select: none;
		}

		.cb-mobile-picker-label {
			flex-shrink: 0;
		}

		.cb-mobile-picker-acts {
			display: inline-flex;
			flex-shrink: 0;
			gap: 4px;
		}

		.cb-mobile-act-btn {
			display: inline-flex;
			width: 44px;
			height: 44px;
			align-items: center;
			justify-content: center;
			border-radius: var(--nv-r-md);
			border: 1px solid var(--nv-border);
			background: var(--nv-bg);
			color: var(--nv-text-2);
			cursor: pointer;
			touch-action: manipulation;
		}

		.cb-mobile-drawer {
			display: flex;
			max-height: 240px;
			flex-direction: column;
			overflow-y: auto;
			overscroll-behavior: contain;
			border-bottom: 1px solid var(--nv-border);
			background: var(--nv-surface);
		}

		.cb-mobile-list {
			display: flex;
			flex-direction: column;
			padding: 8px;
			gap: 4px;
		}

		.cb-mobile-row {
			display: flex;
			min-height: 44px;
			width: 100%;
			align-items: center;
			gap: 8px;
			padding-inline-end: 12px;
			border: 0;
			border-radius: var(--nv-r-sm);
			background: transparent;
			color: var(--nv-text-2);
			font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
			font-size: var(--nv-text-control);
			text-align: start;
			cursor: pointer;
		}

		.cb-mobile-row :global(svg) {
			flex-shrink: 0;
		}

		.cb-mobile-row[data-active='true'] {
			background: var(--nv-accent-soft);
			color: var(--nv-accent-text);
			font-weight: 600;
		}

		.cb-head {
			flex-direction: column;
			align-items: stretch;
			padding: 12px;
		}

		.cb-head-id {
			flex: 0 0 auto;
			width: 100%;
		}

		.cb-delete-icon {
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
			border-color: var(--nv-border);
			background: var(--nv-surface);
		}

		.cb-delete-bar {
			flex-direction: column;
			align-items: stretch;
		}

		.cb-delete-actions {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			width: 100%;
		}

		.cb-delete-actions :global(.nv-btn) {
			min-height: 44px;
			width: 100%;
			border-radius: var(--nv-r-md);
		}

		.cb-head-actions {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			width: 100%;
			margin-inline-start: 0;
		}

		.cb-head-actions[data-single-top='true'] {
			grid-template-columns: minmax(0, 1fr);
		}

		.cb-copy-btn,
		.cb-head-actions :global(.nv-btn) {
			min-width: 0;
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
			white-space: normal;
			line-height: 1.25;
			text-align: center;
		}

		.cb-selection-cta {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}
	}
</style>
