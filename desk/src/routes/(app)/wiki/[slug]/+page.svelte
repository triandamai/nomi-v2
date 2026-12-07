<script lang="ts">
	import { goto, invalidate } from '$app/navigation';
	import { ArrowLeft, ArrowRight, ArrowUpRight, History, Lock, Pencil } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { BRAIN_SECTIONS } from '$lib/domain/brain';
	import { parseMarkdown } from '$lib/domain/markdown';
	import type { WikiPage } from '$lib/domain/types';
	import { audienceLabel, prevNextPages, spaceMeta } from '$lib/domain/wiki';
	import MarkdownDoc from '$lib/ui/wiki/MarkdownDoc.svelte';
	import WikiEditor from '$lib/ui/wiki/WikiEditor.svelte';
	import WikiRevisions from '$lib/ui/wiki/WikiRevisions.svelte';
	import { timeAgo } from '$lib/ui/ws';

	let { data } = $props();

	let editing = $state(false);
	let showHistory = $state(false);
	let activeHeadingId = $state('');
	let tocLockUntil = 0;

	const chapter = $derived(data.page);
	const space = $derived(spaceMeta(chapter.space));
	const parsed = $derived(parseMarkdown(chapter.body));
	const neighbors = $derived(prevNextPages(data.wikiPages, chapter.slug));
	const linkedBrain = $derived(BRAIN_SECTIONS.find((s) => s.id === chapter.brainTab) ?? null);

	$effect(() => {
		chapter.slug;
		editing = false;
		showHistory = false;
		activeHeadingId = parsed.toc[0]?.id ?? '';
	});

	$effect(() => {
		if (editing || !parsed.toc.length || typeof IntersectionObserver === 'undefined') return;
		const ids = parsed.toc.map((h) => h.id);
		const elements = ids.map((id) => document.getElementById(id)).filter((el): el is HTMLElement => Boolean(el));
		if (!elements.length) return;
		const observer = new IntersectionObserver(
			(entries) => {
				if (Date.now() < tocLockUntil) return;
				const visible = entries.find((entry) => entry.isIntersecting);
				if (visible?.target.id) activeHeadingId = visible.target.id;
			},
			{ rootMargin: '-8% 0px -75% 0px', threshold: 0 },
		);
		for (const el of elements) observer.observe(el);
		return () => observer.disconnect();
	});

	async function handleSaved(saved: WikiPage) {
		editing = false;
		await invalidate('desk:wiki');
		if (saved.slug !== chapter.slug) {
			await goto(`/wiki/${saved.slug}`);
		} else {
			await goto(`/wiki/${saved.slug}`, { invalidateAll: true });
		}
	}

	async function handleRestored() {
		showHistory = false;
		await invalidate('desk:wiki');
		await goto(`/wiki/${chapter.slug}`, { invalidateAll: true });
	}
</script>

<svelte:head><title>{chapter.title} · Nomi Wiki</title></svelte:head>

<div class="flex items-start gap-10">
	<article class="min-w-0 flex-1 max-w-175">
		<div class="mb-7 flex flex-col gap-4 border-b border-border pb-6">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<nav class="flex flex-wrap items-center gap-1.5 font-mono text-label text-text-3" aria-label="Breadcrumb">
					<a href="/wiki" class="hover:text-text">Wiki</a>
					<span>/</span>
					<span>{space.label}</span>
				</nav>

				<div class="flex flex-wrap items-center gap-1.5">
					{#if linkedBrain}
						<a
							href="/brain?tab={linkedBrain.id}"
							class="inline-flex h-7 items-center gap-1 rounded-sm px-2 text-caption text-text-2 hover:bg-surface-2 hover:text-text"
						>
							Source brain: {linkedBrain.label} <ArrowUpRight size={12} strokeWidth={1.5} />
						</a>
					{/if}
					<Button
						variant="ghost"
						label="History ({data.revisions.length})"
						iconStart={History}
						onclick={() => {
							editing = false;
							showHistory = !showHistory;
						}}
					/>
					{#if data.canEditWiki}
						<Button
							variant={editing ? 'secondary' : 'secondary'}
							label={editing ? 'Close editor' : 'Edit'}
							iconStart={Pencil}
							onclick={() => {
								showHistory = false;
								editing = !editing;
							}}
						/>
					{:else}
						<span class="inline-flex h-7 items-center gap-1.5 px-2 font-mono text-label text-text-3">
							<Lock size={12} strokeWidth={1.5} /> Read only
						</span>
					{/if}
				</div>
			</div>

			<div class="flex flex-wrap items-center gap-2 font-mono text-label tracking-label text-text-3 uppercase">
				<span>{audienceLabel(chapter.audience)}</span>
				<span>·</span>
				<span>{parsed.readingMinutes} min read</span>
				<span>·</span>
				<span>Updated {timeAgo(chapter.updatedAt)}{chapter.updatedByName ? ` by ${chapter.updatedByName}` : ''}</span>
			</div>

			{#if chapter.summary}
				<p class="text-body leading-relaxed text-text-2">{chapter.summary}</p>
			{/if}
		</div>

		{#if editing && data.canEditWiki}
			<WikiEditor page={chapter} onCancel={() => (editing = false)} onSaved={handleSaved} />
		{:else}
			{#if showHistory}
				<div class="mb-7">
					<WikiRevisions
						slug={chapter.slug}
						revisions={data.revisions}
						canEditWiki={data.canEditWiki}
						onRestored={handleRestored}
						onClose={() => (showHistory = false)}
					/>
				</div>
			{/if}

			<MarkdownDoc blocks={parsed.blocks} />

			<nav class="mt-12 grid gap-3 border-t border-border pt-6 sm:grid-cols-2" aria-label="Chapter pagination">
				{#if neighbors.prev}
					<a href="/wiki/{neighbors.prev.slug}" class="group flex flex-col gap-1 rounded-md border border-border px-4 py-3.5 transition-colors hover:border-border-strong hover:bg-surface">
						<span class="inline-flex items-center gap-1 font-mono text-label text-text-3 uppercase"><ArrowLeft size={12} strokeWidth={1.5} /> Previous</span>
						<span class="text-ui font-medium text-text">{neighbors.prev.title}</span>
					</a>
				{:else}
					<div></div>
				{/if}

				{#if neighbors.next}
					<a href="/wiki/{neighbors.next.slug}" class="group flex flex-col items-end gap-1 rounded-md border border-border px-4 py-3.5 text-right transition-colors hover:border-border-strong hover:bg-surface">
						<span class="inline-flex items-center gap-1 font-mono text-label text-text-3 uppercase">Next <ArrowRight size={12} strokeWidth={1.5} /></span>
						<span class="text-ui font-medium text-text">{neighbors.next.title}</span>
					</a>
				{/if}
			</nav>
		{/if}
	</article>

	{#if !editing && parsed.toc.length}
		<aside class="hidden w-48 shrink-0 xl:sticky xl:top-10 xl:block" aria-label="On this page">
			<div class="font-mono text-label tracking-label text-text-3 uppercase">On this page</div>
			<ul class="mt-3 flex flex-col gap-2 border-l border-border">
				{#each parsed.toc as heading (heading.id)}
					{@const isCurrent = activeHeadingId === heading.id}
					<li>
						<a
							href="#{heading.id}"
							onclick={() => {
								tocLockUntil = Date.now() + 600;
								activeHeadingId = heading.id;
							}}
							class={[
								'-ml-px block border-l pl-3 text-caption leading-snug transition-colors',
								heading.level === 3 && 'pl-5',
								isCurrent ? 'border-text font-medium text-text' : 'border-transparent text-text-3 hover:border-border-strong hover:text-text',
							]}
						>
							{heading.text}
						</a>
					</li>
				{/each}
			</ul>
		</aside>
	{/if}
</div>
