<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { beforeNavigate, goto, invalidate } from '$app/navigation';
	import { ChevronLeft, Ellipsis, Link2, Plus, Trash2 } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import Dialog from '$ds/overlays/Dialog.svelte';
	import Menu from '$ds/overlays/Menu.svelte';
	import type { MenuEntry } from '$ds/overlays/MenuPanel.svelte';
	import { LEARN_ICONS, learnHref, learnTitle, learnTrail, type LearnPage, type LearnPageMeta } from '$lib/domain/learn';
	import { toast } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';
	import { LearnAutosave } from './autosave.svelte';
	import { createLearnPage } from './create';
	import { LEARN_ICON } from './icons';
	import LearnEditor from './LearnEditor.svelte';
	import LearnRows from './LearnRows.svelte';
	import { growing } from './textarea';

	let { lesson, pages, canEdit }: { lesson: LearnPage; pages: LearnPageMeta[]; canEdit: boolean } = $props();

	const start = untrack(() => lesson);
	let title = $state(start.title);
	let icon = $state(start.icon);
	let edited = $state({ at: start.updatedAt, by: start.updatedByName });
	let confirming = $state(false);
	let deleting = $state(false);
	let editor = $state<LearnEditor>();

	const saver = new LearnAutosave(start, (saved, change) => {
		edited = { at: saved.updatedAt, by: saved.updatedByName };
		if (change.title !== undefined || change.icon !== undefined) void invalidate('desk:learn');
	});

	const children = $derived(pages.filter((page) => page.parentId === lesson.id));
	const parent = $derived(learnTrail(pages, lesson.id).at(-2));
	const PageIcon = $derived(LEARN_ICON[icon].icon);
	const sourceHost = $derived(lesson.sourceUrl ? new URL(lesson.sourceUrl).hostname.replace(/^www\./, '') : '');

	const iconItems: MenuEntry[] = LEARN_ICONS.map((name) => ({
		label: LEARN_ICON[name].label,
		icon: LEARN_ICON[name].icon,
		onselect: () => {
			icon = name;
			saver.queue({ icon: name });
		},
	}));
	const pageItems: MenuEntry[] = [
		{ label: 'Copy link', icon: Link2, onselect: copyLink },
		...(untrack(() => canEdit)
			? ([
					{ label: 'Add a page inside', icon: Plus, onselect: () => createLearnPage(start.id) },
					'divider',
					{ label: 'Delete page', icon: Trash2, danger: true, onselect: () => (confirming = true) },
				] satisfies MenuEntry[])
			: []),
	];

	async function copyLink() {
		try {
			await navigator.clipboard.writeText(new URL(learnHref(lesson), location.origin).href);
			toast('Link copied');
		} catch {
			toast('Copy the link from the address bar');
		}
	}

	function loadNewVersion() {
		saver.discard();
		location.reload();
	}

	async function remove() {
		deleting = true;
		const next = parent ? learnHref(parent) : '/learn';
		const res = await fetch(`/api/learn/${lesson.id}`, { method: 'DELETE' }).catch(() => null);
		if (res?.ok || res?.status === 404) {
			saver.discard();
			await goto(next, { replaceState: true, invalidate: ['desk:learn'] });
			toast('Page deleted');
			return;
		}
		const problem = await res?.json().catch(() => null);
		toast(problem?.message ?? 'Couldn’t delete the page. Try again.');
		deleting = false;
		confirming = false;
	}

	beforeNavigate(({ cancel, willUnload }) => {
		const stuck = saver.status === 'error' || saver.status === 'conflict';
		if (saver.unsaved && stuck && (willUnload || !confirm('Your last change isn’t saved. Leave this page anyway?'))) cancel();
		else void saver.flush();
	});

	onMount(() => {
		const save = () => void saver.flush();
		document.addEventListener('visibilitychange', save);
		return () => document.removeEventListener('visibilitychange', save);
	});
</script>

<div class="sticky top-0 z-10 flex h-11 items-center justify-between gap-3 bg-bg px-3 md:px-5">
	<a href={parent ? learnHref(parent) : '/learn'} class="inline-flex h-8 min-w-0 items-center gap-1 rounded-sm px-1.5 text-ui text-text-2 hover:bg-surface-2 hover:text-text lg:invisible">
		<ChevronLeft size={15} class="shrink-0" />
		<span class="truncate">{parent ? learnTitle(parent) : 'Learn'}</span>
	</a>
	<div class="flex shrink-0 items-center gap-2 text-caption text-text-3">
		<span role="status" class="flex items-center gap-2">
			{#if saver.status === 'saving'}Saving…
			{:else if saver.status === 'saved'}Saved
			{:else if saver.status === 'error'}
				<span class="text-danger">{saver.message} Not saved.</span>
				<Button variant="secondary" label="Try again" onclick={() => saver.flush()} />
			{/if}
		</span>
		<Menu items={pageItems} align="end">
			{#snippet trigger(props)}<IconButton icon={Ellipsis} label="Page options" variant="ghost" {...props} />{/snippet}
		</Menu>
	</div>
</div>

<div class="mx-auto flex w-full max-w-180 items-start px-6 pt-4 pb-40 md:pt-10 @min-[1040px]:max-w-250 @min-[1040px]:gap-16">
	<article class="min-w-0 flex-1">
		{#if saver.stopped}
			<div role="alert" class="mb-6 flex flex-wrap items-center justify-between gap-3 rounded-md bg-warning-bg px-4 py-3 text-ui">
				<span class="min-w-0 flex-1">
					{saver.status === 'gone' ? 'Someone deleted this page. Copy anything you still need.' : 'Someone else changed this page, so your last edit isn’t saved. Copy it, then load the new version.'}
				</span>
				{#if saver.status === 'conflict'}<Button variant="secondary" label="Load new version" onclick={loadNewVersion} />{/if}
			</div>
		{/if}

		{#if canEdit}
			<Menu items={iconItems}>
				{#snippet trigger(props)}
					<button type="button" aria-label="Change icon" {...props} class="-ml-2 inline-flex size-14 cursor-pointer items-center justify-center rounded-md text-text-2 hover:bg-surface-2">
						<PageIcon size={40} strokeWidth={1.25} />
					</button>
				{/snippet}
			</Menu>
			<h1 class="sr-only">{title.trim() || 'Untitled'}</h1>
			<div class="mt-2">
				<textarea
					rows="1"
					maxlength="160"
					aria-label="Page title"
					placeholder="Untitled"
					value={title}
					{@attach growing}
					{@attach (node) => {
						if (!start.title) node.focus({ preventScroll: true });
					}}
					oninput={(event) => {
						title = event.currentTarget.value.replace(/\n/g, ' ');
						saver.queue({ title });
					}}
					onkeydown={(event) => {
						if (event.key !== 'Enter' || event.isComposing) return;
						event.preventDefault();
						editor?.focusStart();
					}}
					class="block w-full resize-none overflow-hidden bg-transparent text-phone-large font-medium tracking-display text-text outline-none placeholder:text-text-3 md:text-hero"
				></textarea>
			</div>
		{:else}
			<PageIcon size={40} strokeWidth={1.25} class="text-text-2" />
			<h1 class="mt-4 text-phone-large font-medium tracking-display break-words md:text-hero">{learnTitle(lesson)}</h1>
		{/if}

		<dl class="mt-5 mb-8 grid grid-cols-[88px_minmax(0,1fr)] gap-y-2 border-b border-border pb-5 text-ui">
			{#if lesson.sourceUrl}
				<dt class="text-text-3">Source</dt>
				<dd class="truncate text-text-2">{sourceHost}</dd>
			{/if}
			<dt class="text-text-3">Edited</dt>
			<dd class="truncate text-text-2">{timeAgo(edited.at)}{edited.by ? ` by ${edited.by}` : ''}</dd>
		</dl>

		<LearnEditor bind:this={editor} initial={start.body} {canEdit} hasChildren={children.length > 0} onchange={(body) => saver.queue({ body })} />

		{#if children.length}<div class="mt-4"><LearnRows pages={children} /></div>{/if}
	</article>

	<div class="sticky top-21 hidden w-48 shrink-0 @min-[1040px]:block">
		{#if editor && editor.headings().length > 1}
			<nav aria-label="On this page">
				<ul class="flex flex-col gap-2.5 text-caption">
					{#each editor.headings() as heading (heading.id)}
						<li class={heading.kind === 'subheading' ? 'pl-3' : ''}><a href="#{heading.anchor}" class="text-text-3 hover:text-text">{heading.text}</a></li>
					{/each}
				</ul>
			</nav>
		{/if}
	</div>
</div>

<Dialog bind:open={confirming} title={children.length ? 'This page has pages inside it' : 'Delete this page?'} description={children.length ? 'Delete those first, then this one.' : `“${title.trim() || 'Untitled'}” will be gone for everyone. You can’t undo this.`}>
	{#snippet actions()}
		<Button variant="secondary" label={children.length ? 'Close' : 'Keep page'} onclick={() => (confirming = false)} />
		{#if !children.length}<Button variant="danger" label="Delete page" loading={deleting} onclick={remove} />{/if}
	{/snippet}
</Dialog>
