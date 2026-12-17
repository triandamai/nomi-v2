<script lang="ts" module>
	/** What a file dragged out of the tree carries: its path, for a drop target (the chat) to quote. */
	export const FILE_DRAG_TYPE = 'application/x-nomi-file';
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import {
		Check,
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
		MessageSquare,
		Pencil,
		Plus,
		Save,
		TextSelect,
		Trash2,
		Upload,
		X
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import Icon from '../foundations/Icon.svelte';
	import CodeToken from '../chat/CodeToken.svelte';
	import MenuPanel, { type MenuItem } from '../overlays/MenuPanel.svelte';
	import type { CodeLine } from '../chat/code';

	// Build → Code view: the project's files and one file. When `editable` is true, builders can
	// create files, edit code and Save, delete files, or import code via file upload, URL, or Git.
	type Entry = { name: string; depth: number; kind: 'folder' | 'file' | 'database' | 'text'; active?: boolean; path?: string };
	type ImportResult = { ok: boolean; imported?: number; error?: string };
	type Props = {
		/** Where the files are from, e.g. "main@9d2e41a". */
		branch?: string;
		tree: Entry[];
		path: string;
		/** e.g. "read-only · edited by Koda 08:41". */
		meta?: string;
		lines: CodeLine[];
		/** Lines picked to start with, first and last. */
		selection?: [number, number];
		/** Enables creating, editing/saving, deleting, and importing files. */
		editable?: boolean;
		/** Raw text of the open file for direct editing (null while loading or binary). */
		content?: string | null;
		/** Whether the open file is binary (cannot be edited as text). */
		binary?: boolean;
		/** True while a save request is in flight. */
		saving?: boolean;
		onopen?: (index: number) => void;
		onask: () => void;
		onasklines: (from: number, to: number) => void;
		onsave?: (path: string, content: string) => Promise<boolean> | boolean | void;
		oncreate?: (path: string) => Promise<boolean> | boolean | void;
		ondelete?: (path: string) => Promise<boolean> | boolean | void;
		onimportfiles?: (files: FileList, folder: string) => Promise<ImportResult>;
		onimporturl?: (url: string, path: string) => Promise<ImportResult>;
		onimportgit?: (repo: string, ref: string) => Promise<ImportResult>;
		followLine?: number | null;
		onfocusline?: (line: number) => void;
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
		onopen,
		onask,
		onasklines,
		onsave,
		oncreate,
		ondelete,
		onimportfiles,
		onimporturl,
		onimportgit,
		followLine = null,
		onfocusline
	}: Props = $props();

	const ICONS = { folder: Folder, file: FileCode, database: Database, text: FileText } as const;
	const INDENT = ['pl-2', 'pl-5.5', 'pl-9', 'pl-12.5', 'pl-16'] as const;
	const initialRange = () => selection;
	let range = $state<[number, number] | undefined>(initialRange());
	let anchor = $state<number | undefined>(initialRange()?.[0]);
	let focused = $state(0);
	let items: HTMLElement[] = $state([]);

	// ── Editor state ─────────────────────────────────────────────────────────────
	let editing = $state(false);
	let draft = $state('');
	let draftForPath = $state<string | null>(null);
	let saveStatus = $state<'idle' | 'saved' | 'error'>('idle');
	let saveMessage = $state('');
	let editorGutter: HTMLElement | undefined = $state();
	let editorArea: HTMLTextAreaElement | undefined = $state();

	// Keep draft synchronized when switching files or when new content arrives.
	$effect(() => {
		const currentPath = path;
		const currentContent = content;
		if (draftForPath !== currentPath) {
			draftForPath = currentPath;
			draft = currentContent ?? '';
			editing = false;
			saveStatus = 'idle';
			saveMessage = '';
			confirmDeletePath = null;
		} else if (!editing && currentContent !== null && draft !== currentContent) {
			draft = currentContent;
		}
	});

	const dirty = $derived(editing && content !== null && draft !== content);
	const draftLineCount = $derived(Math.max(1, draft.split('\n').length));

	function startEditing() {
		if (!editable || binary || content === null) return;
		draft = content;
		editing = true;
		saveStatus = 'idle';
		saveMessage = '';
		void tick().then(() => editorArea?.focus());
	}

	async function saveDraft() {
		if (!editable || !onsave || !path || saving || !dirty) return;
		saveStatus = 'idle';
		saveMessage = '';
		const ok = await onsave(path, draft);
		if (ok === false) {
			saveStatus = 'error';
			saveMessage = m.action_failed();
		} else {
			saveStatus = 'saved';
		}
	}

	function onEditorKeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's') {
			event.preventDefault();
			void saveDraft();
			return;
		}
		if (event.key === 'Tab' && editorArea) {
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

	// ── Add file state ───────────────────────────────────────────────────────────
	let addingFile = $state(false);
	let newFilePath = $state('');
	let creatingFile = $state(false);
	let newFileError = $state('');
	let newFileInput: HTMLInputElement | undefined = $state();

	function openAddFile() {
		addingFile = true;
		newFilePath = '';
		newFileError = '';
		void tick().then(() => newFileInput?.focus());
	}

	async function submitNewFile(event?: SubmitEvent) {
		event?.preventDefault();
		const target = newFilePath.trim().replace(/^\/+/, '');
		if (!target || target.includes('..') || target.endsWith('/')) {
			newFileError = m.code_new_file_placeholder();
			return;
		}
		if (!oncreate) return;
		creatingFile = true;
		newFileError = '';
		const ok = await oncreate(target);
		creatingFile = false;
		if (ok === false) {
			newFileError = m.action_failed();
			return;
		}
		addingFile = false;
		newFilePath = '';
		draftForPath = target;
		draft = '';
		editing = true;
		void tick().then(() => editorArea?.focus());
	}

	// ── Delete file state ────────────────────────────────────────────────────────
	let confirmDeletePath = $state<string | null>(null);
	let deletingPath = $state<string | null>(null);

	async function confirmDelete(target: string) {
		if (!ondelete || deletingPath) return;
		deletingPath = target;
		const ok = await ondelete(target);
		deletingPath = null;
		if (ok !== false) {
			confirmDeletePath = null;
			if (target === path) editing = false;
		}
	}

	// ── Import modal state (Upload / Link / Git) ─────────────────────────────────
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

	const canImport = $derived(Boolean(editable && (onimportfiles || onimporturl || onimportgit)));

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
		let res: ImportResult = { ok: false, error: m.action_failed() };
		try {
			if (importTab === 'upload') {
				if (!importFilesList?.length || !onimportfiles) {
					importError = m.code_import_upload_hint();
					importing = false;
					return;
				}
				res = await onimportfiles(importFilesList, importFolder.trim());
			} else if (importTab === 'link') {
				if (!importUrl.trim() || !onimporturl) {
					importError = m.code_import_link_placeholder();
					importing = false;
					return;
				}
				res = await onimporturl(importUrl.trim(), importUrlPath.trim());
			} else if (importTab === 'git') {
				if (!importGitRepo.trim() || !onimportgit) {
					importError = m.code_import_git_placeholder();
					importing = false;
					return;
				}
				res = await onimportgit(importGitRepo.trim(), importGitRef.trim());
			}
		} finally {
			importing = false;
		}
		if (!res.ok) {
			importError = res.error || m.action_failed();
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

	// Folders open by default; a closed one hides everything below it.
	const keyOf = (entry: Entry, index: number) => entry.path ?? `${index}:${entry.name}`;
	const closed = new SvelteSet<string>();
	const shown = $derived.by(() => {
		const out: { entry: Entry; index: number; open: boolean }[] = [];
		let hiddenBelow = Infinity;
		tree.forEach((entry, index) => {
			if (entry.depth > hiddenBelow) return;
			hiddenBelow = Infinity;
			const open = entry.kind === 'folder' && !closed.has(keyOf(entry, index));
			if (entry.kind === 'folder' && !open) hiddenBelow = entry.depth;
			out.push({ entry, index, open });
		});
		return out;
	});
	function toggle(entry: Entry, index: number, open?: boolean) {
		const key = keyOf(entry, index);
		if (open ?? closed.has(key)) closed.delete(key);
		else closed.add(key);
	}
	function choose(entry: Entry, index: number) {
		if (entry.kind === 'folder') toggle(entry, index);
		else onopen?.(index);
	}
	function ondragstart(event: DragEvent, entry: Entry) {
		if (!entry.path || !event.dataTransfer) return;
		event.dataTransfer.effectAllowed = 'copy';
		event.dataTransfer.setData(FILE_DRAG_TYPE, entry.path);
		event.dataTransfer.setData('text/plain', entry.path);
	}

	// The line menu off a gutter's "+": one panel, floated in the top layer by the line it's for.
	const MENU_GAP = 4;
	const MENU_EDGE = 8;
	let menuLine = $state<number | null>(null);
	let menuAt = $state({ top: 0, left: 0 });
	let menu: HTMLElement | undefined = $state();
	let opener: HTMLElement | undefined;
	const lineText = (n: number) => (lines[n - 1] ?? []).map((token) => token.text).join('');
	// Each item keeps the line it was made for: picking one closes the menu (and clears `menuLine`) first.
	const lineItems = $derived.by<MenuItem[]>(() => {
		const n = menuLine;
		if (n === null) return [];
		return [
			{ label: m.code_line_ask({ name: 'Koda' }), icon: MessageSquare, onselect: () => onasklines(n, n) },
			{ label: m.code_line_copy(), icon: Copy, onselect: () => void navigator.clipboard?.writeText(lineText(n)).catch(() => undefined) },
			{ label: m.code_line_select(), icon: TextSelect, onselect: () => pick(n, false) },
		];
	});
	async function openMenu(event: MouseEvent, n: number) {
		opener = event.currentTarget as HTMLElement;
		const box = opener.getBoundingClientRect();
		menuLine = n;
		await tick();
		menu?.showPopover();
		const height = menu?.offsetHeight ?? 0;
		const width = menu?.offsetWidth ?? 0;
		menuAt = {
			top: box.bottom + MENU_GAP + height <= window.innerHeight ? box.bottom + MENU_GAP : Math.max(MENU_EDGE, box.top - MENU_GAP - height),
			left: Math.min(Math.max(MENU_EDGE, box.left), window.innerWidth - width - MENU_EDGE),
		};
		menu?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
	}
	function closeMenu(returnFocus: boolean) {
		menuLine = null;
		if (returnFocus) opener?.focus();
	}
	function pickFromMenu(item: MenuItem) {
		const run = item.onselect;
		closeMenu(true);
		run?.();
	}
	function onmenukey(event: KeyboardEvent) {
		const all = [...(menu?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
		const at = all.indexOf(document.activeElement as HTMLElement);
		const next = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: all.length - 1 }[event.key];
		if (next !== undefined) {
			event.preventDefault();
			all[(next + all.length) % all.length]?.focus();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			closeMenu(true);
		} else if (event.key === 'Tab') closeMenu(false);
	}
	$effect(() => {
		if (menuLine === null) return;
		const away = (event: PointerEvent) => {
			if (!menu?.contains(event.target as Node) && !opener?.contains(event.target as Node)) closeMenu(false);
		};
		document.addEventListener('pointerdown', away);
		return () => document.removeEventListener('pointerdown', away);
	});

	let codeScrollEl: HTMLDivElement | undefined = $state();
	let muteScrollUntil = 0;
	const LINE_HEIGHT_PX = 22;

	$effect(() => {
		const target = followLine;
		if (!target || !codeScrollEl || lines.length === 0) return;
		const clamped = Math.max(1, Math.min(lines.length, target));
		const top = Math.max(0, (clamped - 1) * LINE_HEIGHT_PX - codeScrollEl.clientHeight / 2 + LINE_HEIGHT_PX / 2);
		muteScrollUntil = Date.now() + 260;
		codeScrollEl.scrollTo({ top, behavior: 'smooth' });
	});

	function emitCodeScrollLine() {
		if (!onfocusline || !codeScrollEl || Date.now() < muteScrollUntil || lines.length === 0) return;
		const centerLine = Math.max(1, Math.min(lines.length, Math.floor((codeScrollEl.scrollTop + codeScrollEl.clientHeight / 2) / LINE_HEIGHT_PX) + 1));
		onfocusline(centerLine);
	}

	function emitEditorCursorLine() {
		if (!onfocusline || !editorArea) return;
		const pos = editorArea.selectionStart ?? 0;
		const line = draft.slice(0, pos).split('\n').length;
		onfocusline(line);
	}

	function pick(line: number, extend: boolean) {
		if (extend && anchor !== undefined) range = [Math.min(anchor, line), Math.max(anchor, line)];
		else {
			anchor = line;
			range = [line, line];
		}
		onfocusline?.(line);
	}

	const selected = (line: number) => !!range && line >= range[0] && line <= range[1];

	// `at` is the row's place among the shown rows; arrows move between those, Right/Left open and close.
	function onkeydown(event: KeyboardEvent, at: number) {
		const row = shown[at];
		const next = event.key === 'ArrowDown' ? at + 1 : event.key === 'ArrowUp' ? at - 1 : -1;
		if (next >= 0 && next < shown.length) {
			event.preventDefault();
			focused = next;
			items[next]?.focus();
		} else if (event.key === 'Enter') choose(row.entry, row.index);
		else if (row.entry.kind === 'folder' && (event.key === 'ArrowRight' || event.key === 'ArrowLeft')) {
			event.preventDefault();
			toggle(row.entry, row.index, event.key === 'ArrowRight');
		}
	}
</script>

<div class="relative flex h-full min-h-150 w-full overflow-hidden rounded-sm bg-bg outline -outline-offset-1 outline-border-strong">
	<div class="flex w-58 shrink-0 flex-col gap-0.5 border-r border-border bg-surface py-3 pr-1.75 pl-2 max-md:hidden">
		<div class="flex items-center justify-between gap-1 pb-2">
			<p class="min-w-0 truncate font-mono text-label text-text-3">
				<span class="uppercase">{m.files_title()}</span>{#if branch}&nbsp;·&nbsp;{branch}{/if}
			</p>
			{#if editable}
				<div class="flex shrink-0 items-center gap-0.5">
					{#if oncreate}
						<button
							type="button"
							title={m.code_new_file()}
							aria-label={m.code_new_file()}
							class="inline-flex size-6 cursor-pointer items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-text"
							onclick={openAddFile}
						>
							<Icon icon={FilePlus} size={13} />
						</button>
					{/if}
					{#if canImport}
						<button
							type="button"
							title={m.code_import()}
							aria-label={m.code_import()}
							class="inline-flex size-6 cursor-pointer items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-text"
							onclick={() => openImport('upload')}
						>
							<Icon icon={Upload} size={13} />
						</button>
					{/if}
				</div>
			{/if}
		</div>
		{#if addingFile}
			<form class="mb-2 flex flex-col gap-1.5 rounded-sm border border-border-strong bg-bg p-2" onsubmit={(e) => void submitNewFile(e)}>
				<input
					bind:this={newFileInput}
					bind:value={newFilePath}
					type="text"
					placeholder={m.code_new_file_placeholder()}
					class="w-full rounded-xs border border-border bg-surface px-2 py-1 font-mono text-caption text-text outline-none focus:border-accent"
					onkeydown={(e) => e.key === 'Escape' && (addingFile = false)}
				/>
				{#if newFileError}
					<p class="text-label text-danger">{newFileError}</p>
				{/if}
				<div class="flex items-center justify-end gap-1">
					<button
						type="button"
						class="cursor-pointer rounded-xs px-2 py-0.5 text-label text-text-2 hover:bg-surface-2"
						onclick={() => (addingFile = false)}
					>
						{m.code_cancel()}
					</button>
					<button
						type="submit"
						disabled={creatingFile}
						class="cursor-pointer rounded-xs bg-text px-2 py-0.5 text-label font-medium text-bg disabled:opacity-50"
					>
						{m.code_create()}
					</button>
				</div>
			</form>
		{/if}
		<div role="tree" aria-label={m.files_title()} class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto">
			{#each shown as { entry, index, open }, at (keyOf(entry, index))}
				<div
					bind:this={items[at]}
					role="treeitem"
					aria-level={entry.depth + 1}
					aria-selected={entry.active ?? false}
					aria-expanded={entry.kind === 'folder' ? open : undefined}
					tabindex={at === focused ? 0 : -1}
					draggable={entry.kind !== 'folder' && Boolean(entry.path)}
					class={['group flex h-6.5 cursor-pointer items-center gap-1.5 rounded-sm pr-1.5 outline-offset-0', INDENT[Math.min(entry.depth, INDENT.length - 1)], entry.active ? 'bg-surface-2' : 'hover:bg-surface-2']}
					onclick={() => choose(entry, index)}
					onkeydown={(event) => onkeydown(event, at)}
					ondragstart={(event) => ondragstart(event, entry)}
				>
					<span class={['inline-flex shrink-0', entry.active ? 'text-text' : 'text-text-3']}><Icon icon={entry.kind === 'folder' && open ? FolderOpen : ICONS[entry.kind]} size={13} /></span>
					<span class={['min-w-0 flex-1 truncate font-mono text-caption', entry.active ? 'text-text' : 'text-text-2']}>{entry.name}</span>
					{#if editable && ondelete && entry.kind !== 'folder' && entry.path}
						{#if confirmDeletePath === entry.path}
							<button
								type="button"
								class="shrink-0 cursor-pointer rounded-xs bg-danger px-1.5 py-0.5 text-label font-medium text-bg"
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
								title={m.code_delete_file()}
								aria-label={`${m.code_delete_file()} ${entry.path}`}
								class="inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-xs text-text-3 opacity-0 group-hover:opacity-100 hover:bg-surface hover:text-danger focus-visible:opacity-100"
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
	</div>
	<div class="flex min-w-0 flex-1 flex-col">
		<header class="flex min-h-10 shrink-0 flex-wrap items-center gap-x-2 gap-y-1 border-b border-border px-3 py-1.5">
			<span class="inline-flex text-text-2"><Icon icon={FileCode} size={14} /></span>
			<span class="truncate font-mono text-caption text-text">
				{path}{#if dirty}<span class="ml-1 text-accent" title={m.code_unsaved()}>●</span>{/if}
			</span>
			<span class="mr-auto shrink-0 font-mono text-caption text-text-3">
				{#if saveStatus === 'saved'}
					<span class="text-accent">{m.code_saved()}</span>
				{:else if saveStatus === 'error'}
					<span class="text-danger">{saveMessage}</span>
				{:else}
					{meta}
				{/if}
			</span>
			{#if editable && !binary && content !== null && onsave}
				{#if editing}
					<button
						type="button"
						disabled={!dirty || saving}
						class="inline-flex h-6.5 shrink-0 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-2.5 text-caption font-medium text-bg disabled:cursor-not-allowed disabled:opacity-45"
						onclick={() => void saveDraft()}
					>
						<Icon icon={Save} size={13} />{saving ? m.code_saving() : m.code_save()}
					</button>
					<button
						type="button"
						class="inline-flex h-6.5 shrink-0 cursor-pointer items-center gap-1 rounded-sm border border-border-strong px-2 text-caption text-text hover:bg-surface-2"
						onclick={() => {
							editing = false;
							draft = content ?? '';
						}}
					>
						<Icon icon={Check} size={13} />{m.code_done_editing()}
					</button>
				{:else}
					<button
						type="button"
						class="inline-flex h-6.5 shrink-0 cursor-pointer items-center gap-1 rounded-sm border border-border-strong px-2 text-caption text-text hover:bg-surface-2"
						onclick={startEditing}
					>
						<Icon icon={Pencil} size={13} />{m.code_edit()}
					</button>
				{/if}
			{/if}
			{#if editable && ondelete && path}
				{#if confirmDeletePath === path}
					<button
						type="button"
						disabled={deletingPath === path}
						class="inline-flex h-6.5 shrink-0 cursor-pointer items-center gap-1 rounded-sm bg-danger px-2 text-caption font-medium text-bg"
						onclick={() => void confirmDelete(path)}
					>
						<Icon icon={Trash2} size={13} />{m.code_delete_file()}
					</button>
					<button
						type="button"
						class="inline-flex h-6.5 shrink-0 cursor-pointer items-center rounded-sm border border-border-strong px-2 text-caption text-text-2 hover:bg-surface-2"
						onclick={() => (confirmDeletePath = null)}
					>
						{m.code_cancel()}
					</button>
				{:else}
					<button
						type="button"
						title={m.code_delete_file()}
						aria-label={m.code_delete_file()}
						class="inline-flex size-6.5 shrink-0 cursor-pointer items-center justify-center rounded-sm border border-border-strong text-text-2 hover:bg-surface-2 hover:text-danger"
						onclick={() => (confirmDeletePath = path)}
					>
						<Icon icon={Trash2} size={13} />
					</button>
				{/if}
			{/if}
			<button type="button" class="inline-flex h-6.5 shrink-0 cursor-pointer items-center gap-1.5 rounded-sm border border-border-strong px-2.25 text-caption text-text outline-offset-0 hover:bg-surface-2 focus-visible:outline-3 pointer-coarse:min-h-11" onclick={onask}>
				<Icon icon={MessageSquare} size={14} />{m.code_ask_file({ name: 'Koda' })}
			</button>
		</header>
		{#if !path && !editing}
			<div class="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 p-6 text-center">
				<p class="text-body font-semibold text-text">{m.workspace_no_files_title()}</p>
				<p class="max-w-sm text-ui text-text-2">{m.workspace_no_files_body()}</p>
				{#if editable}
					<div class="flex flex-wrap items-center justify-center gap-2 pt-1">
						{#if oncreate}
							<button
								type="button"
								class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-3 text-caption font-medium text-bg"
								onclick={openAddFile}
							>
								<Icon icon={FilePlus} size={13} />{m.code_new_file()}
							</button>
						{/if}
						{#if canImport}
							<button
								type="button"
								class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm border border-border-strong px-3 text-caption text-text hover:bg-surface-2"
								onclick={() => openImport('upload')}
							>
								<Icon icon={Upload} size={13} />{m.code_import()}
							</button>
						{/if}
					</div>
				{/if}
			</div>
		{:else if editing && content !== null}
			<div class="relative flex min-h-0 flex-1 overflow-hidden bg-bg">
				<div
					bind:this={editorGutter}
					aria-hidden="true"
					class="w-12 shrink-0 overflow-hidden border-r border-border bg-surface py-3 pr-2.5 text-right font-mono text-caption leading-5.5 text-text-3 select-none"
				>
					{#each Array.from({ length: draftLineCount }, (_, i) => i + 1) as n (n)}
						<div class="h-5.5">{n}</div>
					{/each}
				</div>
				<textarea
					bind:this={editorArea}
					bind:value={draft}
					aria-label={path}
					spellcheck="false"
					autocapitalize="off"
					autocomplete="off"
					class="min-h-0 flex-1 resize-none overflow-auto bg-bg px-4 py-3 font-mono text-caption leading-5.5 text-text outline-none"
					onscroll={() => {
						if (editorGutter && editorArea) editorGutter.scrollTop = editorArea.scrollTop;
						emitEditorCursorLine();
					}}
					onclick={emitEditorCursorLine}
					onkeyup={emitEditorCursorLine}
					onkeydown={onEditorKeydown}
				></textarea>
			</div>
		{:else}
			<div bind:this={codeScrollEl} class="relative min-h-0 flex-1 overflow-auto py-3" onscroll={emitCodeScrollLine}>
				<code class="flex min-w-max flex-col font-mono text-caption text-text">
					{#each lines as line, index (index)}
						{@const n = index + 1}
						<span data-line class={['group relative flex h-5.5 items-center', (selected(n) || followLine === n) && 'bg-accent-bg']}>
							<button
								type="button"
								aria-label={m.code_line_menu({ n: String(n) })}
								aria-haspopup="menu"
								aria-expanded={menuLine === n}
								class={['absolute top-0.75 left-0.5 inline-flex size-4 cursor-pointer items-center justify-center rounded-xs bg-surface-2 text-text-2 outline-offset-0 group-hover:opacity-100 hover:text-text focus-visible:opacity-100', menuLine === n ? 'opacity-100' : 'opacity-0']}
								onclick={(event) => void openMenu(event, n)}><Icon icon={Plus} size={12} /></button
							>
							<button
								type="button"
								aria-label={m.code_line({ n: String(n) })}
								aria-pressed={selected(n)}
								class={['w-11 shrink-0 cursor-pointer text-right outline-offset-0 select-none', selected(n) ? 'text-accent' : 'text-text-3 hover:text-text-2']}
								onclick={(event) => pick(n, event.shiftKey)}>{n}</button
							>
							<span class="w-4 shrink-0"></span>
							<span class="pr-4 whitespace-pre">{#each line as token, part (part)}<CodeToken {token} />{/each}</span>
						</span>
						{#if range && n === range[1]}
							<span class="flex h-0 justify-center overflow-visible">
								<button
									type="button"
									class="relative top-1 z-10 inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-2.5 font-sans text-caption font-medium whitespace-nowrap text-bg shadow-float outline-offset-2"
									onclick={() => range && onasklines(range[0], range[1])}
								>
									<Icon icon={MessageSquare} size={13} />{m.code_ask_lines({ name: 'Koda', range: range[0] === range[1] ? String(range[0]) : `${range[0]}–${range[1]}` })}
								</button>
							</span>
						{/if}
					{/each}
				</code>
			</div>
		{/if}
		{#if menuLine !== null}
			<MenuPanel bind:element={menu} items={lineItems} onpick={pickFromMenu} popover="manual" onkeydown={onmenukey} aria-label={m.code_line({ n: String(menuLine) })} style="top: {menuAt.top}px; left: {menuAt.left}px" class="fixed m-0" />
		{/if}
		<footer class="flex h-8.5 shrink-0 items-center gap-2 border-t border-border px-4 text-caption text-text-3">
			{#if editable}
				<Icon icon={Pencil} size={12} />{m.code_editable_hint({ name: 'Koda' })}
			{:else}
				<Icon icon={Lock} size={12} />{m.code_readonly({ name: 'Koda' })}
			{/if}
		</footer>
	</div>

	{#if importOpen}
		<div class="absolute inset-0 z-30 flex items-center justify-center bg-bg/80 p-4 backdrop-blur-xs">
			<form
				class="flex w-full max-w-md flex-col gap-3 rounded-md border border-border-strong bg-surface p-4 shadow-float"
				onsubmit={(e) => void submitImport(e)}
			>
				<div class="flex items-center justify-between">
					<h3 class="text-body font-semibold text-text">{m.code_import_title()}</h3>
					<button
						type="button"
						aria-label={m.code_cancel()}
						class="inline-flex size-7 cursor-pointer items-center justify-center rounded-sm text-text-2 hover:bg-surface-2"
						onclick={() => (importOpen = false)}
					>
						<Icon icon={X} size={15} />
					</button>
				</div>
				<div class="grid grid-cols-3 gap-1 rounded-sm bg-bg p-1">
					<button
						type="button"
						class={['inline-flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-xs text-caption font-medium', importTab === 'upload' ? 'bg-surface-2 text-text' : 'text-text-2 hover:text-text']}
						onclick={() => ((importTab = 'upload'), (importError = ''))}
					>
						<Icon icon={Upload} size={13} />{m.code_import_upload()}
					</button>
					<button
						type="button"
						class={['inline-flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-xs text-caption font-medium', importTab === 'link' ? 'bg-surface-2 text-text' : 'text-text-2 hover:text-text']}
						onclick={() => ((importTab = 'link'), (importError = ''))}
					>
						<Icon icon={Link} size={13} />{m.code_import_link()}
					</button>
					<button
						type="button"
						class={['inline-flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-xs text-caption font-medium', importTab === 'git' ? 'bg-surface-2 text-text' : 'text-text-2 hover:text-text']}
						onclick={() => ((importTab = 'git'), (importError = ''))}
					>
						<Icon icon={GitBranch} size={13} />{m.code_import_git()}
					</button>
				</div>

				{#if importTab === 'upload'}
					<p class="text-caption text-text-2">{m.code_import_upload_hint()}</p>
					<input
						type="file"
						multiple
						class="w-full cursor-pointer rounded-sm border border-border-strong bg-bg px-3 py-2 text-caption text-text file:mr-3 file:cursor-pointer file:rounded-xs file:border-0 file:bg-surface-2 file:px-2.5 file:py-1 file:text-caption file:text-text"
						onchange={(e) => (importFilesList = (e.currentTarget as HTMLInputElement).files)}
					/>
					<input
						type="text"
						bind:value={importFolder}
						placeholder={m.code_import_folder_placeholder()}
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 font-mono text-caption text-text outline-none focus:border-accent"
					/>
				{:else if importTab === 'link'}
					<input
						type="url"
						bind:value={importUrl}
						placeholder={m.code_import_link_placeholder()}
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 font-mono text-caption text-text outline-none focus:border-accent"
					/>
					<input
						type="text"
						bind:value={importUrlPath}
						placeholder={m.code_import_path_placeholder()}
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 font-mono text-caption text-text outline-none focus:border-accent"
					/>
				{:else}
					<input
						type="text"
						bind:value={importGitRepo}
						placeholder={m.code_import_git_placeholder()}
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 font-mono text-caption text-text outline-none focus:border-accent"
					/>
					<input
						type="text"
						bind:value={importGitRef}
						placeholder={m.code_import_ref_placeholder()}
						class="w-full rounded-sm border border-border bg-bg px-3 py-2 font-mono text-caption text-text outline-none focus:border-accent"
					/>
				{/if}

				{#if importError}
					<p class="text-caption text-danger">{importError}</p>
				{/if}
				{#if importSuccess}
					<p class="text-caption text-accent">{importSuccess}</p>
				{/if}

				<div class="flex items-center justify-end gap-2 pt-1">
					<button
						type="button"
						class="inline-flex h-8 cursor-pointer items-center rounded-sm border border-border-strong px-3 text-caption text-text-2 hover:bg-surface-2"
						onclick={() => (importOpen = false)}
					>
						{m.code_cancel()}
					</button>
					<button
						type="submit"
						disabled={importing}
						class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-sm bg-text px-3 text-caption font-medium text-bg disabled:opacity-50"
					>
						{importing ? m.code_importing() : m.code_import_action()}
					</button>
				</div>
			</form>
		</div>
	{/if}
</div>
