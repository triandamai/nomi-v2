<script lang="ts">
	import { onMount, setContext } from 'svelte';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { BookOpen, Moon, PanelLeft, Plus, Search, ShieldCheck, Sun, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import type { WikiPage } from '$lib/domain/types';
	import { searchWikiPages, type WikiAudienceFilter } from '$lib/domain/wiki';
	import { initTheme, themeState, toggleDeskTheme } from '$lib/ui/theme.svelte';
	import WikiAccessDialog from '$lib/ui/wiki/WikiAccessDialog.svelte';
	import WikiEditor from '$lib/ui/wiki/WikiEditor.svelte';
	import WikiSidebar from '$lib/ui/wiki/WikiSidebar.svelte';

	let { data, children } = $props();
	let drawerOpen = $state(false);
	let creating = $state(false);
	let accessOpen = $state(false);
	let query = $state('');
	let audience = $state<WikiAudienceFilter>('all');
	let searchInput = $state<HTMLInputElement>();

	const activeSlug = $derived(page.params.slug ?? '');
	const searchHits = $derived(query.trim() ? searchWikiPages(data.wikiPages, query, audience) : []);

	onMount(() => initTheme());

	setContext('wiki-actions', {
		openNewPage: () => {
			if (!data.canEditWiki) return;
			creating = true;
			drawerOpen = false;
		},
		openAccess: () => {
			if (!data.canManageAccess) return;
			accessOpen = true;
			drawerOpen = false;
		},
		setAudience: (next: WikiAudienceFilter) => {
			audience = next;
		},
		getAudience: () => audience,
	});

	$effect(() => {
		page.url.pathname;
		drawerOpen = false;
		creating = false;
		query = '';
	});

	async function handleCreated(saved: WikiPage) {
		creating = false;
		await invalidate('desk:wiki');
		await goto(`/wiki/${saved.slug}`);
	}

	function onKey(e: KeyboardEvent) {
		const t = e.target as HTMLElement | null;
		if (e.key === '/' && !e.metaKey && !e.ctrlKey && !e.altKey && !t?.closest('input, textarea, select, [contenteditable]')) {
			e.preventDefault();
			searchInput?.focus();
		}
		if (e.key === 'Escape' && query) query = '';
	}
</script>

<svelte:window onkeydown={onKey} />

<div class="flex h-full min-h-0 flex-col bg-bg">
	<header class="flex shrink-0 flex-col border-b border-border bg-bg">
		<div class="flex h-13 items-center gap-3 px-4 lg:px-6">
			<div class="flex shrink-0 items-center lg:w-54">
				<button
					type="button"
					onclick={() => (drawerOpen = true)}
					class="inline-flex h-8 items-center gap-2 rounded-sm border border-border bg-surface px-2.5 text-caption font-medium text-text hover:border-border-strong lg:hidden"
				>
					<PanelLeft size={14} strokeWidth={1.5} class="text-text-2" />
					<span>Chapters</span>
				</button>
				<a href="/wiki" class="hidden items-center gap-2 text-ui font-semibold text-text lg:inline-flex">
					<BookOpen size={15} strokeWidth={1.5} class="text-text-2" />
					<span>Team wiki</span>
					<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-nano text-text-3">{data.wikiPages.length}</span>
				</a>
			</div>

			<div class="relative hidden min-w-0 flex-1 max-w-96 items-center sm:flex">
				<span class="pointer-events-none absolute left-3 text-text-3"><Search size={14} strokeWidth={1.5} /></span>
				<input
					bind:this={searchInput}
					bind:value={query}
					type="text"
					inputmode="search"
					placeholder="Search documentation…"
					aria-label="Search wiki documentation"
					class="h-8.5 w-full rounded-md border border-border bg-surface pr-10 pl-8.5 text-ui text-text placeholder:text-text-3 focus:border-border-strong focus:outline-none"
				/>
				{#if query}
					<button
						type="button"
						onclick={() => (query = '')}
						aria-label="Clear search"
						class="absolute right-2 rounded-xs p-0.5 text-text-3 hover:text-text"
					>
						<X size={13} strokeWidth={1.5} />
					</button>
				{:else}
					<kbd class="pointer-events-none absolute right-2.5 rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-nano text-text-3">/</kbd>
				{/if}
			</div>

			<div class="ml-auto flex shrink-0 items-center gap-1.5">
				<button
					type="button"
					onclick={toggleDeskTheme}
					aria-label="Switch color theme"
					class="inline-flex size-8 items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text"
				>
					{#if themeState.current === 'dark'}
						<Sun size={15} strokeWidth={1.5} />
					{:else}
						<Moon size={15} strokeWidth={1.5} />
					{/if}
				</button>

				<a href="/brain" class="hidden rounded-sm px-2.5 py-1.5 text-caption font-medium text-text-2 hover:bg-surface-2 hover:text-text sm:inline-flex">
					Source brain
				</a>

				{#if data.canManageAccess}
					<button
						type="button"
						onclick={() => (accessOpen = true)}
						class="hidden items-center gap-1.5 rounded-sm px-2.5 py-1.5 text-caption font-medium text-text-2 hover:bg-surface-2 hover:text-text md:inline-flex"
					>
						<ShieldCheck size={14} strokeWidth={1.5} />
						<span>Permissions</span>
					</button>
				{/if}

				{#if data.canEditWiki}
					<Button variant="secondary" label="New chapter" iconStart={Plus} onclick={() => (creating = true)} />
				{/if}
			</div>
		</div>

		<div class="px-4 pb-2.5 sm:hidden">
			<div class="relative flex items-center">
				<span class="pointer-events-none absolute left-3 text-text-3"><Search size={14} strokeWidth={1.5} /></span>
				<input
					bind:value={query}
					type="text"
					inputmode="search"
					placeholder="Search documentation…"
					aria-label="Search wiki documentation"
					class="h-8.5 w-full rounded-md border border-border bg-surface pr-8 pl-8.5 text-ui text-text placeholder:text-text-3 focus:border-border-strong focus:outline-none"
				/>
				{#if query}
					<button
						type="button"
						onclick={() => (query = '')}
						aria-label="Clear search"
						class="absolute right-2 rounded-xs p-0.5 text-text-3 hover:text-text"
					>
						<X size={13} strokeWidth={1.5} />
					</button>
				{/if}
			</div>
		</div>
	</header>

	<div class="flex min-h-0 flex-1">
		<aside class="hidden h-full w-60 shrink-0 border-r border-border bg-bg lg:flex lg:flex-col">
			<WikiSidebar
				pages={data.wikiPages}
				{activeSlug}
				bind:audience
				canEditWiki={data.canEditWiki}
				canManageAccess={data.canManageAccess}
				onManageAccess={() => (accessOpen = true)}
			/>
		</aside>

		{#if drawerOpen}
			<div class="fixed inset-0 z-40 flex lg:hidden">
				<button type="button" aria-label="Close chapters" class="fixed inset-0 bg-overlay" onclick={() => (drawerOpen = false)}></button>
				<div class="relative z-10 flex h-full w-72 max-w-[85vw] flex-col border-r border-border bg-bg shadow-float">
					<div class="flex h-13 items-center justify-between border-b border-border px-4">
						<span class="inline-flex items-center gap-2 text-ui font-medium text-text"><BookOpen size={15} strokeWidth={1.5} /> Team wiki</span>
						<IconButton icon={X} label="Close chapters" variant="ghost" onclick={() => (drawerOpen = false)} />
					</div>
					<div class="min-h-0 flex-1">
						<WikiSidebar
							pages={data.wikiPages}
							{activeSlug}
							bind:audience
							canEditWiki={data.canEditWiki}
							canManageAccess={data.canManageAccess}
							onManageAccess={() => {
								drawerOpen = false;
								accessOpen = true;
							}}
							onNavigate={() => (drawerOpen = false)}
						/>
					</div>
				</div>
			</div>
		{/if}

		<div class="min-h-0 min-w-0 flex-1 overflow-y-auto">
			<div class="mx-auto w-full max-w-260 px-6 pt-9 pb-24 md:px-12 xl:px-14">
				{#if creating}
					<WikiEditor onCancel={() => (creating = false)} onSaved={handleCreated} />
				{:else if query.trim()}
					<section class="flex flex-col gap-6" aria-label="Wiki search results">
						<header class="flex flex-wrap items-baseline justify-between gap-2 border-b border-border pb-4">
							<div>
								<div class="font-mono text-label tracking-label text-text-3 uppercase">Documentation search</div>
								<h1 class="mt-1 text-heading font-semibold text-text">
									{searchHits.length} {searchHits.length === 1 ? 'chapter' : 'chapters'} matching “{query.trim()}”
								</h1>
							</div>
							<Button variant="ghost" label="Clear" iconStart={X} onclick={() => (query = '')} />
						</header>

						{#if searchHits.length}
							<div class="flex flex-col divide-y divide-border rounded-lg border border-border bg-surface">
								{#each searchHits as hit (hit.slug)}
									<a href="/wiki/{hit.slug}" onclick={() => (query = '')} class="flex flex-col gap-1 px-4 py-3.5 transition-colors hover:bg-surface-2">
										<div class="flex flex-wrap items-baseline gap-2">
											<span class="text-ui font-medium text-text">{hit.title}</span>
											<span class="font-mono text-label text-text-3">{hit.space} · {hit.audience}</span>
										</div>
										{#if hit.summary}<p class="text-caption text-text-2">{hit.summary}</p>{/if}
									</a>
								{/each}
							</div>
						{:else}
							<div class="flex flex-col items-center gap-3 rounded-lg border border-dashed border-border-strong px-6 py-12 text-center">
								<p class="text-ui font-medium text-text">No chapters match “{query.trim()}”</p>
								<p class="text-caption text-text-3">Try searching for Crew, Stealth, Releases, Shipyard, Relay, or nomi-render.</p>
								<Button variant="secondary" label="Clear search" onclick={() => (query = '')} />
							</div>
						{/if}
					</section>
				{:else}
					{@render children()}
				{/if}
			</div>
		</div>
	</div>
</div>

{#if data.canManageAccess}
	<WikiAccessDialog bind:open={accessOpen} members={data.ws.members} accounts={data.accounts} />
{/if}
