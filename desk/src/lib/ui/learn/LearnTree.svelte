<script lang="ts">
	import { ChevronRight, House, Plus, Search } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { findLearnPages, learnHref, learnTitle, learnTrail, learnTree, type LearnNode, type LearnPageMeta } from '$lib/domain/learn';
	import { LEARN_ICON } from './icons';

	type Props = { pages: LearnPageMeta[]; activeId: number | null; canEdit: boolean; oncreate: (parentId: number | null) => void };
	let { pages, activeId, canEdit, oncreate }: Props = $props();

	const tree = $derived(learnTree(pages));
	let query = $state('');
	const matches = $derived(query.trim() ? findLearnPages(pages, query) : null);
	let opened = $state<Record<number, boolean>>({});

	$effect(() => {
		if (activeId === null) return;
		const above = learnTrail(pages, activeId).slice(0, -1);
		untrack(() => {
			for (const page of above) opened[page.id] = true;
		});
	});

	const isOpen = (node: LearnNode) => opened[node.page.id] ?? node.page.parentId === null;
	const rowClass = (active: boolean) => [
		'group flex h-8 items-center rounded-sm text-ui',
		active ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2/60 hover:text-text',
	];
</script>

{#snippet label(page: LearnPageMeta)}
	{@const Icon = LEARN_ICON[page.icon].icon}
	<Icon size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
	<span class="truncate">{learnTitle(page)}</span>
{/snippet}

{#snippet branch(nodes: LearnNode[], depth: number)}
	<ul class="flex flex-col gap-0.5">
		{#each nodes as node (node.page.id)}
			{@const open = isOpen(node)}
			<li>
				<div class={rowClass(node.page.id === activeId)} style:padding-left="{4 + depth * 12}px">
					{#if node.children.length}
						<button
							type="button"
							aria-expanded={open}
							aria-label="{open ? 'Close' : 'Open'} {learnTitle(node.page)}"
							onclick={() => (opened[node.page.id] = !open)}
							class="inline-flex size-6 shrink-0 items-center justify-center rounded-xs text-text-3 hover:text-text"
						>
							<ChevronRight size={13} class={open ? 'rotate-90' : ''} />
						</button>
					{:else}
						<span class="size-6 shrink-0"></span>
					{/if}
					<a href={learnHref(node.page)} aria-current={node.page.id === activeId ? 'page' : undefined} class="flex h-full min-w-0 flex-1 items-center gap-2 pr-2">
						{@render label(node.page)}
					</a>
					{#if canEdit}
						<button
							type="button"
							aria-label="Add a page inside {learnTitle(node.page)}"
							onclick={() => oncreate(node.page.id)}
							class="mr-1 hidden size-6 shrink-0 items-center justify-center rounded-xs text-text-3 group-focus-within:inline-flex group-hover:inline-flex hover:bg-surface-2 hover:text-text"
						>
							<Plus size={14} />
						</button>
					{/if}
				</div>
				{#if node.children.length && open}<div class="mt-0.5">{@render branch(node.children, depth + 1)}</div>{/if}
			</li>
		{/each}
	</ul>
{/snippet}

<nav aria-label="Learn pages" class="flex h-full min-h-0 flex-col">
	<div class="shrink-0 px-2 pt-3 pb-2">
		<label class="flex h-8 items-center gap-2 rounded-sm border border-border bg-surface px-2 text-text-3 focus-within:border-border-strong">
			<Search size={14} strokeWidth={1.75} class="shrink-0" />
			<input bind:value={query} type="text" inputmode="search" placeholder="Find a page" aria-label="Find a page" class="w-full min-w-0 bg-transparent text-ui text-text outline-none placeholder:text-text-3" />
		</label>
	</div>
	<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-4">
		{#if matches}
			<ul class="flex flex-col gap-0.5">
				{#each matches as page (page.id)}
					<li class={rowClass(page.id === activeId)}>
						<a href={learnHref(page)} onclick={() => (query = '')} class="flex h-full min-w-0 flex-1 items-center gap-2 px-2">{@render label(page)}</a>
					</li>
				{:else}
					<li class="px-2 py-2 text-caption text-text-3">No page has that title.</li>
				{/each}
			</ul>
		{:else}
			<a href="/learn" aria-current={activeId === null ? 'page' : undefined} class={[rowClass(activeId === null), 'mb-2 gap-2 px-2.5']}>
				<House size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
				<span>All pages</span>
			</a>
			{@render branch(tree, 0)}
			{#if canEdit}
				<button type="button" onclick={() => oncreate(null)} class="mt-2 flex h-8 w-full items-center gap-2 rounded-sm px-2.5 text-ui text-text-3 hover:bg-surface-2/60 hover:text-text">
					<Plus size={15} strokeWidth={1.75} class="shrink-0" />
					<span>New page</span>
				</button>
			{/if}
		{/if}
	</div>
</nav>
