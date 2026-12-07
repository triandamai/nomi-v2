<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		ArrowUpRight,
		BookOpen,
		Bot,
		CheckSquare,
		Compass,
		Copy,
		Cpu,
		Home,
		Map,
		Moon,
		Palette,
		PanelLeft,
		Search,
		Sparkles,
		Sun,
		Terminal,
		X,
	} from '@lucide/svelte';
	import type { Component } from 'svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import {
		BRAIN_BASELINE,
		BRAIN_SECTIONS,
		CREW_ROSTER,
		ONBOARDING_STEPS,
		RELATED_WIKI_BY_TAB,
		WORKSPACES,
		searchBrain,
		type BrainSectionId,
	} from '$lib/domain/brain';
	import BrainAgents from '$lib/ui/brain/BrainAgents.svelte';
	import BrainArchitecture from '$lib/ui/brain/BrainArchitecture.svelte';
	import BrainCrew from '$lib/ui/brain/BrainCrew.svelte';
	import BrainDesign from '$lib/ui/brain/BrainDesign.svelte';
	import BrainOnboarding from '$lib/ui/brain/BrainOnboarding.svelte';
	import BrainOverview from '$lib/ui/brain/BrainOverview.svelte';
	import BrainPlaybook from '$lib/ui/brain/BrainPlaybook.svelte';
	import BrainRoadmap from '$lib/ui/brain/BrainRoadmap.svelte';
	import { toast } from '$lib/ui/client.svelte';
	import { initTheme, themeState, toggleDeskTheme } from '$lib/ui/theme.svelte';

	let { data } = $props();
	const ws = $derived(data.ws);

	const SECTION_IDS = new Set<string>(BRAIN_SECTIONS.map((s) => s.id));
	const initialTab = () => {
		const q = page.url.searchParams.get('tab') ?? '';
		return SECTION_IDS.has(q) ? (q as BrainSectionId) : 'overview';
	};

	let tab = $state<BrainSectionId>(initialTab());
	let query = $state('');
	let drawerOpen = $state(false);
	let searchInput = $state<HTMLInputElement>();

	onMount(() => initTheme());

	$effect(() => {
		const q = page.url.searchParams.get('tab');
		if (q && SECTION_IDS.has(q) && q !== tab) tab = q as BrainSectionId;
	});

	const SECTION_ICONS: Record<BrainSectionId, Component<any>> = {
		overview: Home,
		crew: Sparkles,
		architecture: Cpu,
		design: Palette,
		playbook: Terminal,
		roadmap: Map,
		onboarding: CheckSquare,
		agents: Bot,
	};

	const SECTION_COUNTS: Partial<Record<BrainSectionId, number>> = {
		crew: CREW_ROSTER.length,
		architecture: WORKSPACES.length,
		onboarding: ONBOARDING_STEPS.length,
	};

	const PRIMARY_TABS = BRAIN_SECTIONS.slice(0, 4);
	const OPS_TABS = BRAIN_SECTIONS.slice(4);

	const currentSection = $derived(BRAIN_SECTIONS.find((s) => s.id === tab) ?? BRAIN_SECTIONS[0]);
	const hits = $derived(searchBrain(query, { members: ws.members, items: ws.items, wikiPages: data.wikiPages }));
	const relatedWiki = $derived(
		(RELATED_WIKI_BY_TAB[currentSection.id] ?? [])
			.map((slug) => data.wikiPages.find((p) => p.slug === slug))
			.filter((p): p is NonNullable<typeof p> => Boolean(p)),
	);

	function pickTab(next: BrainSectionId) {
		tab = next;
		query = '';
		drawerOpen = false;
		const url = new URL(page.url);
		if (next === 'overview') url.searchParams.delete('tab');
		else url.searchParams.set('tab', next);
		goto(`${url.pathname}${url.search}`, { replaceState: true, noScroll: true, keepFocus: true });
	}

	function openHit(hit: (typeof hits)[number]) {
		if (hit.sectionLabel.startsWith('Wiki · ')) {
			const slug = hit.subtitle.split('/wiki/')[1]?.trim();
			if (slug) {
				goto(`/wiki/${slug}`);
				return;
			}
		}
		pickTab(hit.section);
	}

	async function copyLlmsUrl() {
		const target = `${data.origin.replace(/\/$/, '')}/api/brain/llms-full.txt`;
		try {
			await navigator.clipboard.writeText(target);
			toast('llms-full.txt URL copied');
		} catch {
			toast(target);
		}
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

<svelte:head><title>{currentSection.label} · Source brain · Nomi Desk</title></svelte:head>
<svelte:window onkeydown={onKey} />

{#snippet railContent()}
	<div class="flex h-full min-h-0 flex-col">
		<nav class="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-3 py-4" aria-label="Source brain sections">
			<div class="flex flex-col gap-0.5">
				{#each PRIMARY_TABS as section (section.id)}
					{@const TabIcon = SECTION_ICONS[section.id]}
					{@const isCurrent = !query.trim() && tab === section.id}
					<button
						type="button"
						onclick={() => pickTab(section.id)}
						aria-current={isCurrent ? 'page' : undefined}
						class={[
							'relative flex h-8 w-full items-center gap-2.5 rounded-sm px-2.5 text-left text-ui transition-colors',
							isCurrent
								? 'bg-surface-2 font-medium text-text before:absolute before:inset-y-1.5 before:left-0 before:w-0.5 before:rounded-full before:bg-text'
								: 'text-text-2 hover:bg-surface-2 hover:text-text',
						]}
					>
						<span class={isCurrent ? 'text-text' : 'text-text-3'}><TabIcon size={15} strokeWidth={1.5} /></span>
						<span class="flex-1 truncate">{section.label}</span>
						{#if SECTION_COUNTS[section.id]}
							<span class="font-mono text-label text-text-3 tabular-nums">{SECTION_COUNTS[section.id]}</span>
						{/if}
					</button>
				{/each}
			</div>

			<div class="flex flex-col gap-1">
				<div class="px-2.5 pb-1 text-caption font-medium text-text-3">Operations & agents</div>
				<div class="flex flex-col gap-0.5">
					{#each OPS_TABS as section (section.id)}
						{@const TabIcon = SECTION_ICONS[section.id]}
						{@const isCurrent = !query.trim() && tab === section.id}
						<button
							type="button"
							onclick={() => pickTab(section.id)}
							aria-current={isCurrent ? 'page' : undefined}
							class={[
								'relative flex h-8 w-full items-center gap-2.5 rounded-sm px-2.5 text-left text-ui transition-colors',
								isCurrent
									? 'bg-surface-2 font-medium text-text before:absolute before:inset-y-1.5 before:left-0 before:w-0.5 before:rounded-full before:bg-text'
									: 'text-text-2 hover:bg-surface-2 hover:text-text',
							]}
						>
							<span class={isCurrent ? 'text-text' : 'text-text-3'}><TabIcon size={15} strokeWidth={1.5} /></span>
							<span class="flex-1 truncate">{section.label}</span>
							{#if SECTION_COUNTS[section.id]}
								<span class="font-mono text-label text-text-3 tabular-nums">{SECTION_COUNTS[section.id]}</span>
							{/if}
						</button>
					{/each}
				</div>
			</div>

			<div class="flex flex-col gap-1">
				<div class="px-2.5 pb-1 text-caption font-medium text-text-3">Agent feeds</div>
				<div class="flex flex-col gap-0.5">
					<a href="/api/brain/llms.txt" target="_blank" rel="noreferrer" class="flex h-8 items-center justify-between rounded-sm px-2.5 font-mono text-caption text-text-2 hover:bg-surface-2 hover:text-text">
						<span>llms.txt</span>
						<ArrowUpRight size={12} strokeWidth={1.5} class="text-text-3" />
					</a>
					<a href="/api/brain/llms-full.txt" target="_blank" rel="noreferrer" class="flex h-8 items-center justify-between rounded-sm px-2.5 font-mono text-caption text-text-2 hover:bg-surface-2 hover:text-text">
						<span>llms-full.txt</span>
						<ArrowUpRight size={12} strokeWidth={1.5} class="text-text-3" />
					</a>
					<a href="/api/brain/context.json" target="_blank" rel="noreferrer" class="flex h-8 items-center justify-between rounded-sm px-2.5 font-mono text-caption text-text-2 hover:bg-surface-2 hover:text-text">
						<span>context.json</span>
						<ArrowUpRight size={12} strokeWidth={1.5} class="text-text-3" />
					</a>
				</div>
			</div>
		</nav>

		<div class="flex flex-col gap-1 border-t border-border p-3 text-caption">
			<a href="/wiki" class="flex items-center justify-between rounded-sm px-2 py-1.5 text-text-2 hover:bg-surface-2 hover:text-text">
				<span class="inline-flex items-center gap-2"><BookOpen size={13} strokeWidth={1.5} /> Team wiki ({data.wikiPages.length})</span>
				<ArrowUpRight size={13} strokeWidth={1.5} />
			</a>
		</div>
	</div>
{/snippet}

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
					<span>{currentSection.label}</span>
				</button>
				<button type="button" onclick={() => pickTab('overview')} class="hidden items-center gap-2 text-ui font-semibold text-text lg:inline-flex">
					<Compass size={15} strokeWidth={1.5} class="text-text-2" />
					<span>Source brain</span>
					<span class="rounded-xs border border-border bg-surface px-1.5 py-0.5 font-mono text-nano text-text-3">{BRAIN_BASELINE.version}</span>
				</button>
			</div>

			<div class="relative hidden min-w-0 flex-1 max-w-96 items-center sm:flex">
				<span class="pointer-events-none absolute left-3 text-text-3"><Search size={14} strokeWidth={1.5} /></span>
				<input
					bind:this={searchInput}
					bind:value={query}
					type="text"
					inputmode="search"
					placeholder="Search Brain & Wiki…"
					aria-label="Search Source brain"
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

				<a href="/wiki" class="rounded-sm px-2.5 py-1.5 text-caption font-medium text-text-2 hover:bg-surface-2 hover:text-text">
					Team wiki
				</a>

				<span class="hidden sm:inline-flex">
					<Button variant="secondary" label="Copy llms-full" iconStart={Copy} onclick={copyLlmsUrl} />
				</span>
			</div>
		</div>

		<div class="px-4 pb-2.5 sm:hidden">
			<div class="relative flex items-center">
				<span class="pointer-events-none absolute left-3 text-text-3"><Search size={14} strokeWidth={1.5} /></span>
				<input
					bind:value={query}
					type="text"
					inputmode="search"
					placeholder="Search Brain & Wiki…"
					aria-label="Search Source brain"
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
			{@render railContent()}
		</aside>

		{#if drawerOpen}
			<div class="fixed inset-0 z-40 flex lg:hidden">
				<button type="button" aria-label="Close sections" class="fixed inset-0 bg-overlay" onclick={() => (drawerOpen = false)}></button>
				<div class="relative z-10 flex h-full w-72 max-w-[85vw] flex-col border-r border-border bg-bg shadow-float">
					<div class="flex h-13 items-center justify-between border-b border-border px-4">
						<span class="inline-flex items-center gap-2 text-ui font-medium text-text"><Compass size={15} strokeWidth={1.5} /> Source brain</span>
						<IconButton icon={X} label="Close sections" variant="ghost" onclick={() => (drawerOpen = false)} />
					</div>
					<div class="min-h-0 flex-1">
						{@render railContent()}
					</div>
				</div>
			</div>
		{/if}

		<div class="min-h-0 min-w-0 flex-1 overflow-y-auto">
			<div class="mx-auto w-full max-w-260 px-6 pt-9 pb-24 md:px-12 xl:px-14">
				{#if query.trim()}
					<section class="flex flex-col gap-6" aria-label="Search results">
						<header class="flex flex-wrap items-baseline justify-between gap-2 border-b border-border pb-4">
							<div>
								<div class="font-mono text-label tracking-label text-text-3 uppercase">Search results</div>
								<h1 class="mt-1 text-heading font-semibold text-text">{hits.length} {hits.length === 1 ? 'result' : 'results'} for “{query.trim()}”</h1>
							</div>
							<Button variant="ghost" label="Clear" iconStart={X} onclick={() => (query = '')} />
						</header>

						{#if hits.length}
							<div class="flex flex-col divide-y divide-border overflow-hidden rounded-lg border border-border bg-surface">
								{#each hits as hit, idx (`${hit.section}-${hit.title}-${idx}`)}
									<button
										type="button"
										onclick={() => openHit(hit)}
										class="flex w-full flex-col gap-1 px-4 py-3.5 text-left transition-colors hover:bg-surface-2"
									>
										<div class="flex flex-wrap items-baseline gap-2">
											<span class="font-mono text-label text-text-3 uppercase">{hit.sectionLabel}</span>
											<span class="text-ui font-medium text-text">{hit.title}</span>
											<span class="font-mono text-label text-text-3">· {hit.subtitle}</span>
										</div>
										<p class="line-clamp-2 text-caption text-text-2">{hit.detail}</p>
									</button>
								{/each}
							</div>
						{:else}
							<div class="flex flex-col items-center gap-3 rounded-lg border border-dashed border-border-strong px-6 py-12 text-center">
								<p class="text-ui font-medium text-text">No matches for “{query.trim()}”</p>
								<p class="text-caption text-text-3">Try searching for Sora, Relay, nomi-render, pr-base.sh, stealth, or a teammate’s name.</p>
								<Button variant="secondary" label="Clear search" onclick={() => (query = '')} />
							</div>
						{/if}
					</section>
				{:else if tab === 'overview'}
					<BrainOverview onSelectTab={pickTab} {relatedWiki} />
				{:else}
					<header class="mb-10 flex flex-col gap-3 border-b border-border pb-7">
						<div class="flex flex-wrap items-center gap-2 font-mono text-label text-text-3">
							<span>Source brain</span>
							<span>·</span>
							<span>{BRAIN_BASELINE.version}</span>
							<span>·</span>
							<span>{BRAIN_BASELINE.stagingBranch}</span>
						</div>
						<h1 class="text-display font-semibold tracking-display text-text">{currentSection.label}</h1>
						<p class="max-w-165 text-body leading-relaxed text-text-2">{currentSection.summary}</p>
						{#if relatedWiki.length}
							<div class="flex flex-wrap items-center gap-2 pt-1">
								<span class="text-caption text-text-3">Read in Wiki:</span>
								{#each relatedWiki as wp (wp.slug)}
									<a
										href="/wiki/{wp.slug}"
										class="inline-flex items-center gap-1 rounded-sm border border-border bg-surface px-2.5 py-1 text-caption text-text-2 transition-colors hover:border-border-strong hover:text-text"
									>
										<span>{wp.title}</span>
										<ArrowUpRight size={12} strokeWidth={1.5} />
									</a>
								{/each}
							</div>
						{/if}
					</header>

					{#if tab === 'crew'}
						<BrainCrew />
					{:else if tab === 'architecture'}
						<BrainArchitecture />
					{:else if tab === 'design'}
						<BrainDesign />
					{:else if tab === 'playbook'}
						<BrainPlaybook />
					{:else if tab === 'roadmap'}
						<BrainRoadmap members={ws.members} items={ws.items} />
					{:else if tab === 'onboarding'}
						<BrainOnboarding />
					{:else if tab === 'agents'}
						<BrainAgents origin={data.origin} hasBearerToken={data.hasBearerToken} wikiCount={data.wikiPages.length} />
					{/if}
				{/if}
			</div>
		</div>
	</div>
</div>
