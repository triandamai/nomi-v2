<script lang="ts" module>
	import { Code, Heading2, Heading3, Lightbulb, List, ListChecks, ListOrdered, Minus, Pilcrow, Quote, TextQuote } from '@lucide/svelte';
	import { continuesList, isListKind, type BlockKind, type LearnBlock } from '$lib/domain/learn-blocks';

	const BLOCK_TYPES: { kind: BlockKind; label: string; icon: typeof Code; lang?: string }[] = [
		{ kind: 'paragraph', label: 'Text', icon: Pilcrow },
		{ kind: 'heading', label: 'Heading', icon: Heading2 },
		{ kind: 'subheading', label: 'Small heading', icon: Heading3 },
		{ kind: 'bullet', label: 'Bullet list', icon: List },
		{ kind: 'numbered', label: 'Numbered list', icon: ListOrdered },
		{ kind: 'todo', label: 'Checklist', icon: ListChecks },
		{ kind: 'code', label: 'Prompt', icon: TextQuote, lang: 'prompt' },
		{ kind: 'callout', label: 'Callout', icon: Lightbulb },
		{ kind: 'quote', label: 'Quote', icon: Quote },
		{ kind: 'divider', label: 'Divider', icon: Minus },
	];

	const TEXT_CLASS: Record<BlockKind, string> = {
		paragraph: 'text-phone leading-normal',
		heading: 'text-phone-display font-medium',
		subheading: 'text-phone-action font-medium',
		bullet: 'text-phone leading-normal',
		numbered: 'text-phone leading-normal',
		todo: 'text-phone leading-normal',
		quote: 'text-phone leading-normal',
		callout: 'text-phone leading-normal',
		code: 'font-mono text-ui leading-code',
		divider: '',
		table: 'font-mono text-ui leading-code',
	};
	const LIST_INDENT = ['', 'pl-7', 'pl-14', 'pl-21'];
	const listIndent = (depth: number) => LIST_INDENT[Math.min(depth, LIST_INDENT.length - 1)];
	function spaceAbove(block: LearnBlock, previous: LearnBlock | undefined): string {
		if (!previous) return '';
		if (block.kind === 'heading') return 'mt-10';
		if (block.kind === 'subheading') return 'mt-7';
		return continuesList(block, previous) ? 'mt-1' : 'mt-3';
	}
</script>

<script lang="ts">
	import { flushSync, untrack } from 'svelte';
	import { ArrowDown, ArrowUp, Check, Copy, GripVertical, Info, OctagonAlert, Plus, Trash2, TriangleAlert } from '@lucide/svelte';
	import type { Attachment } from 'svelte/attachments';
	import Menu from '$ds/overlays/Menu.svelte';
	import type { MenuEntry } from '$ds/overlays/MenuPanel.svelte';
	import { isDrawing, joinBlocks, listNumbers, newBlock, splitBlocks, typedShortcut } from '$lib/domain/learn-blocks';
	import { parseInlines, parseMarkdown } from '$lib/domain/markdown';
	import { toast } from '$lib/ui/client.svelte';
	import LearnInline from './LearnInline.svelte';
	import { growing } from './textarea';

	type Row = LearnBlock & { id: number };
	type Props = { initial: string; canEdit: boolean; hasChildren: boolean; onchange: (body: string) => void };
	let { initial, canEdit, hasChildren, onchange }: Props = $props();

	let nextId = 1;
	const withId = (block: LearnBlock): Row => ({ ...block, id: nextId++ });
	let rows = $state<Row[]>(untrack(() => splitBlocks(initial).map(withId)));
	let activeId = $state<number | null>(null);
	let copiedId = $state<number | null>(null);
	let slashAt = $state(0);
	let slashClosed = $state(false);
	let caret = 0;
	let swapping = false;

	const numbers = $derived(listNumbers(rows));
	const active = $derived(rows.find((row) => row.id === activeId));
	const slashQuery = $derived(active?.kind === 'paragraph' && !slashClosed ? active.text.match(/^\/([\w ]*)$/)?.[1].toLowerCase() : undefined);
	const slashItems = $derived(slashQuery === undefined ? [] : BLOCK_TYPES.filter((type) => type.label.toLowerCase().includes(slashQuery)));

	const CALLOUT_ICON = { note: Info, tip: Lightbulb, warning: TriangleAlert, important: OctagonAlert };

	const plain = (text: string) => text.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/[*`~]/g, '');
	export const headings = () =>
		rows.flatMap(({ id, kind, text }) => (kind === 'heading' || kind === 'subheading' ? [{ id, kind, text: plain(text), anchor: `section-${id}` }] : []));

	export function focusStart() {
		if (rows[0]?.kind === 'paragraph' && !rows[0].text) edit(rows[0], 0);
		else insert(0, newBlock());
	}

	const changed = () => onchange(joinBlocks(rows));
	const at = (row: Row) => rows.findIndex((other) => other.id === row.id);

	function edit(row: Row | undefined, position = row?.text.length ?? 0) {
		if (!row || row.kind === 'divider') return;
		caret = position;
		slashClosed = false;
		slashAt = 0;
		activeId = row.id;
	}

	function insert(index: number, block: LearnBlock, position = 0) {
		const row = withId(block);
		rows.splice(index, 0, row);
		edit(row, position);
	}

	function turnInto(row: Row, kind: BlockKind, text = row.text, lang = '', position = 0) {
		const target = rows[at(row)];
		if (kind === 'divider') {
			const index = at(row);
			rows.splice(index, 1, ...(text ? [withId(newBlock('paragraph', text))] : []), withId(newBlock('divider')));
			insert(index + (text ? 2 : 1), newBlock());
		} else {
			Object.assign(target, { kind, text, lang, checked: false, depth: isListKind(kind) ? target.depth : 0 });
			swapping = true;
			edit(target, position);
			flushSync();
			swapping = false;
		}
		changed();
	}

	function move(row: Row, by: -1 | 1) {
		const from = at(row);
		const to = from + by;
		if (to < 0 || to >= rows.length) return;
		const [moved] = rows.splice(from, 1);
		rows.splice(to, 0, moved);
		changed();
	}

	function remove(row: Row) {
		rows.splice(at(row), 1);
		if (activeId === row.id) activeId = null;
		changed();
	}

	function split(row: Row, start: number, end: number) {
		const before = row.text.slice(0, start);
		const after = row.text.slice(end);
		if (isListKind(row.kind) && !row.text.trim()) return turnInto(row, 'paragraph', '');
		if (!before && after) {
			rows.splice(at(row), 0, withId(newBlock(row.kind, '', { depth: row.depth, start: row.start })));
			caret = 0;
		} else {
			row.text = before;
			insert(at(row) + 1, newBlock(isListKind(row.kind) ? row.kind : 'paragraph', after, { depth: row.depth }));
		}
		changed();
	}

	function joinBack(row: Row) {
		if (row.kind !== 'paragraph') return turnInto(row, 'paragraph');
		const index = at(row);
		const previous = rows[index - 1];
		if (!previous) return;
		if (previous.kind === 'divider') {
			rows.splice(index - 1, 1);
		} else if (previous.kind === 'table' || previous.kind === 'code') {
			if (!row.text) rows.splice(index, 1);
			edit(previous);
		} else {
			const join = previous.text.length;
			previous.text += row.text;
			rows.splice(index, 1);
			edit(previous, join);
		}
		changed();
	}

	function wrap(node: HTMLTextAreaElement, mark: string) {
		const { selectionStart: start, selectionEnd: end, value } = node;
		if (start === end) return;
		node.setRangeText(`${mark}${value.slice(start, end)}${mark}`, start, end, 'end');
		node.dispatchEvent(new Event('input', { bubbles: true }));
	}

	const neighbour = (row: Row, by: -1 | 1) => {
		let index = at(row) + by;
		while (rows[index]?.kind === 'divider') index += by;
		return rows[index];
	};

	function typed(row: Row, node: HTMLTextAreaElement) {
		const shortcut = row.kind === 'paragraph' ? typedShortcut(node.value) : null;
		slashAt = 0;
		if (!node.value.startsWith('/')) slashClosed = false;
		if (shortcut) return turnInto(row, shortcut.kind, shortcut.text, '', Math.max(0, node.selectionStart - (node.value.length - shortcut.text.length)));
		row.text = node.value;
		changed();
	}

	function pressed(event: KeyboardEvent & { currentTarget: HTMLTextAreaElement }, row: Row) {
		if (event.isComposing) return;
		const node = event.currentTarget;
		const { selectionStart: start, selectionEnd: end } = node;
		const multiline = row.kind === 'code' || row.kind === 'table';
		const mark = (event.metaKey || event.ctrlKey) && !multiline ? { b: '**', i: '*', e: '`' }[event.key.toLowerCase()] : undefined;

		if (slashItems.length && ['ArrowDown', 'ArrowUp', 'Enter', 'Escape'].includes(event.key)) {
			event.preventDefault();
			if (event.key === 'Enter') pickSlash(row, slashItems[slashAt]);
			else if (event.key === 'Escape') slashClosed = true;
			else slashAt = (slashAt + (event.key === 'ArrowDown' ? 1 : -1) + slashItems.length) % slashItems.length;
		} else if (mark) {
			event.preventDefault();
			wrap(node, mark);
		} else if (event.key === 'Escape') {
			event.preventDefault();
			activeId = null;
		} else if (event.key === 'Enter' && multiline && (event.metaKey || event.ctrlKey)) {
			event.preventDefault();
			insert(at(row) + 1, newBlock());
		} else if (event.key === 'Enter' && !multiline && !event.shiftKey) {
			event.preventDefault();
			split(row, start, end);
		} else if (event.key === 'Backspace' && start === 0 && end === 0) {
			event.preventDefault();
			joinBack(row);
		} else if (event.key === 'ArrowUp' && start === 0 && end === 0 && neighbour(row, -1)) {
			event.preventDefault();
			edit(neighbour(row, -1));
		} else if (event.key === 'ArrowDown' && start === node.value.length && neighbour(row, 1)) {
			event.preventDefault();
			edit(neighbour(row, 1), 0);
		}
	}

	function pickSlash(row: Row, type: (typeof BLOCK_TYPES)[number]) {
		turnInto(row, type.kind, '', type.lang);
	}

	function pasted(event: ClipboardEvent & { currentTarget: HTMLTextAreaElement }, row: Row) {
		const text = event.clipboardData?.getData('text/plain') ?? '';
		if (!text.trim().includes('\n') || row.kind === 'code' || row.kind === 'table') return;
		event.preventDefault();
		const { selectionStart: start, selectionEnd: end } = event.currentTarget;
		const before = row.text.slice(0, start);
		const after = row.text.slice(end).trimStart();
		const added = splitBlocks(text).map(withId);
		const tail = after ? [withId(newBlock(row.kind, after, { depth: row.depth }))] : [];
		const index = at(row);
		if (before) rows[index].text = before;
		rows.splice(before ? index + 1 : index, before ? 0 : 1, ...added, ...tail);
		const last = added[added.length - 1];
		if (last.kind === 'divider' || last.kind === 'table') activeId = null;
		else edit(last);
		changed();
	}

	function caretFromPoint(holder: Element, event: MouseEvent, text: string): number {
		const spot = document.caretPositionFromPoint?.(event.clientX, event.clientY);
		if (!spot || !holder.contains(spot.offsetNode) || holder.textContent !== text) return text.length;
		const range = document.createRange();
		range.selectNodeContents(holder);
		range.setEnd(spot.offsetNode, spot.offset);
		return range.toString().length;
	}

	const clickToEdit =
		(row: Row): Attachment<HTMLElement> =>
		(node) => {
			if (!canEdit) return;
			const open = (event: MouseEvent) => {
				if ((event.target as Element).closest('a, button')) return;
				if (!window.getSelection()?.isCollapsed) return;
				edit(row, caretFromPoint(node, event, row.text));
			};
			node.addEventListener('click', open);
			return () => node.removeEventListener('click', open);
		};

	const takeCaret: Attachment<HTMLTextAreaElement> = (node) => {
		node.focus({ preventScroll: true });
		node.setSelectionRange(caret, caret);
		node.scrollIntoView({ block: 'nearest' });
	};

	async function copy(row: Row) {
		try {
			await navigator.clipboard.writeText(row.text);
			copiedId = row.id;
			setTimeout(() => {
				if (copiedId === row.id) copiedId = null;
			}, 1800);
		} catch {
			toast('Select the text and copy it');
		}
	}

	const blockMenu = (row: Row): MenuEntry[] => [
		{ label: 'Move up', icon: ArrowUp, onselect: () => move(row, -1) },
		{ label: 'Move down', icon: ArrowDown, onselect: () => move(row, 1) },
		{ label: 'Delete', icon: Trash2, danger: true, onselect: () => remove(row) },
		...(row.kind === 'divider' || row.kind === 'table'
			? []
			: [{ group: 'Turn into' }, ...BLOCK_TYPES.filter((type) => type.kind !== 'divider').map((type) => ({ label: type.label, icon: type.icon, onselect: () => turnInto(row, type.kind, row.text, type.lang) }))]),
	];
</script>

{#snippet text(row: Row)}
	{#if row.id === activeId}
		<div class="relative min-w-0 flex-1">
			<textarea
				rows="1"
				aria-label={BLOCK_TYPES.find((type) => type.kind === row.kind)?.label ?? 'Table'}
				placeholder={row.kind === 'paragraph' ? 'Write, or type / for more' : row.kind === 'code' ? 'Paste the prompt here' : 'Write here'}
				spellcheck={row.kind !== 'code'}
				value={row.text}
				{@attach growing}
				{@attach takeCaret}
				oninput={(event) => typed(row, event.currentTarget)}
				onkeydown={(event) => pressed(event, row)}
				onpaste={(event) => pasted(event, row)}
				onblur={() => {
					if (!swapping && activeId === row.id) activeId = null;
				}}
				class={['block w-full resize-none overflow-hidden bg-transparent text-text outline-none placeholder:text-text-3', TEXT_CLASS[row.kind]]}
			></textarea>
			{#if slashItems.length}
				<ul role="listbox" aria-label="Block types" class="absolute top-full left-0 z-20 mt-1 w-59 rounded-md border border-border-strong bg-surface p-1 shadow-float">
					{#each slashItems as type, index (type.label)}
						{@const Icon = type.icon}
						<li role="option" aria-selected={index === slashAt}>
							<button
								type="button"
								tabindex="-1"
								onpointerdown={(event) => event.preventDefault()}
								onpointermove={() => (slashAt = index)}
								onclick={() => pickSlash(row, type)}
								class={['flex h-7.5 w-full items-center gap-2 rounded-xs px-2 text-ui pointer-coarse:h-11', index === slashAt && 'bg-surface-2']}
							>
								<Icon size={14} class="text-text-2" />{type.label}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
	{:else}
		<div {@attach clickToEdit(row)} class={['min-h-[1lh] min-w-0 flex-1', row.kind === 'code' && isDrawing(row.text) ? 'overflow-x-auto whitespace-pre' : 'break-words whitespace-pre-wrap', TEXT_CLASS[row.kind], canEdit && 'cursor-text', row.kind === 'todo' && row.checked && 'text-text-3 line-through']}>{#if row.kind === 'code'}{row.text}{:else}<LearnInline nodes={parseInlines(row.text)} />{/if}</div>
	{/if}
{/snippet}

{#snippet table(row: Row)}
	{@const parsed = parseMarkdown(row.text).blocks[0]}
	{#if row.id === activeId || parsed?.type !== 'table'}
		{@render text(row)}
	{:else}
		<div class="overflow-x-auto" {@attach clickToEdit(row)}>
			<table class="w-full min-w-120 border-collapse text-ui leading-normal">
				<thead><tr>{#each parsed.headers as cell, index (index)}<th class="border border-border bg-surface px-3 py-2 text-left font-medium"><LearnInline nodes={cell} /></th>{/each}</tr></thead>
				<tbody>{#each parsed.rows as cells, rowIndex (rowIndex)}<tr>{#each cells as cell, index (index)}<td class="border border-border px-3 py-2 align-top"><LearnInline nodes={cell} /></td>{/each}</tr>{/each}</tbody>
			</table>
		</div>
	{/if}
{/snippet}

<div class="flex flex-col text-text">
	{#each rows as row, index (row.id)}
		<div id="section-{row.id}" class={['group/block relative scroll-mt-16', spaceAbove(row, rows[index - 1])]}>
			{#if canEdit}
				<div
					class={[
						'absolute top-0 -left-6 flex h-6 items-center transition-opacity group-focus-within/block:opacity-100 md:-left-13 md:group-hover/block:opacity-100',
						row.id === activeId ? 'opacity-100' : 'opacity-0',
					]}
				>
					<button type="button" aria-label="Add a block below" onclick={() => insert(index + 1, newBlock())} class="hidden size-6 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text md:inline-flex">
						<Plus size={16} />
					</button>
					<Menu items={blockMenu(row)}>
						{#snippet trigger(props)}
							<button type="button" aria-label="Block options" {...props} class="inline-flex size-6 cursor-pointer items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text">
								<GripVertical size={16} />
							</button>
						{/snippet}
					</Menu>
				</div>
			{/if}

			{#if row.kind === 'heading'}
				<h2 class="flex">{@render text(row)}</h2>
			{:else if row.kind === 'subheading'}
				<h3 class="flex">{@render text(row)}</h3>
			{:else if row.kind === 'bullet'}
				<div class={['flex gap-2', listIndent(row.depth)]}><span aria-hidden="true" class="flex h-6 w-5 shrink-0 items-center justify-center"><span class="size-1.25 rounded-full bg-text"></span></span>{@render text(row)}</div>
			{:else if row.kind === 'numbered'}
				<div class={['flex gap-2', listIndent(row.depth)]}><span class="min-w-5 shrink-0 text-right text-phone leading-normal tabular-nums">{numbers[index]}.</span>{@render text(row)}</div>
			{:else if row.kind === 'todo'}
				<div class={['flex gap-2', listIndent(row.depth)]}>
					<button
						type="button"
						role="checkbox"
						aria-checked={row.checked}
						aria-label={plain(row.text) || 'Checklist item'}
						disabled={!canEdit}
						onclick={() => {
							row.checked = !row.checked;
							changed();
						}}
						class="flex h-6 w-5 shrink-0 items-center justify-center enabled:cursor-pointer"
					>
						<span class={['flex size-4 items-center justify-center rounded-2xs border', row.checked ? 'border-accent bg-accent text-accent-ink' : 'border-text-3']}>{#if row.checked}<Check size={12} strokeWidth={2.5} />{/if}</span>
					</button>
					{@render text(row)}
				</div>
			{:else if row.kind === 'quote'}
				<blockquote class="flex border-l-2 border-text pl-4">{@render text(row)}</blockquote>
			{:else if row.kind === 'callout'}
				{@const Icon = CALLOUT_ICON[row.tone]}
				<aside class="flex gap-3 rounded-md bg-surface-2 p-4"><Icon size={18} strokeWidth={1.75} class="mt-0.75 shrink-0 text-text-2" />{@render text(row)}</aside>
			{:else if row.kind === 'code'}
				<div class="rounded-md bg-surface-2">
					<div class="flex h-10 items-center justify-between pr-2 pl-4 text-caption text-text-2">
						<span>{row.lang === 'prompt' ? 'Prompt' : row.lang || 'Text'}</span>
						<button type="button" onclick={() => copy(row)} class="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-sm px-2 text-caption font-medium text-text hover:bg-surface pointer-coarse:h-9">
							{#if copiedId === row.id}<Check size={13} />Copied{:else}<Copy size={13} />Copy{/if}
						</button>
					</div>
					<div class="flex px-4 pb-4">{@render text(row)}</div>
				</div>
			{:else if row.kind === 'divider'}
				<div class="flex h-6 items-center"><hr class="w-full border-border" /></div>
			{:else if row.kind === 'table'}
				{@render table(row)}
			{:else}
				<div class="flex">{@render text(row)}</div>
			{/if}
		</div>
	{/each}

	{#if canEdit}
		<button type="button" onclick={() => insert(rows.length, newBlock())} class={['w-full cursor-text rounded-sm text-left text-phone leading-normal text-text-3', rows.length ? 'mt-3 h-10 opacity-0 hover:opacity-100 focus-visible:opacity-100' : 'h-6']}>Write something</button>
	{:else if !rows.length && !hasChildren}
		<p class="text-phone leading-normal text-text-3">This page is empty.</p>
	{/if}
</div>
