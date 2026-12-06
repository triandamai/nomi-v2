<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Bot, Copy, Search, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import FilterTabs from '$ds/projects/FilterTabs.svelte';
	import { BRAIN_BASELINE, BRAIN_SECTIONS, searchBrain, type BrainSectionId } from '$lib/domain/brain';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import BrainAgents from '$lib/ui/brain/BrainAgents.svelte';
	import BrainArchitecture from '$lib/ui/brain/BrainArchitecture.svelte';
	import BrainCrew from '$lib/ui/brain/BrainCrew.svelte';
	import BrainDesign from '$lib/ui/brain/BrainDesign.svelte';
	import BrainOnboarding from '$lib/ui/brain/BrainOnboarding.svelte';
	import BrainOverview from '$lib/ui/brain/BrainOverview.svelte';
	import BrainPlaybook from '$lib/ui/brain/BrainPlaybook.svelte';
	import BrainRoadmap from '$lib/ui/brain/BrainRoadmap.svelte';
	import { toast } from '$lib/ui/client.svelte';

	let { data } = $props();
	const ws = $derived(data.ws);

	const SECTION_IDS = new Set<string>(BRAIN_SECTIONS.map((s) => s.id));
	const initialTab = () => {
		const q = page.url.searchParams.get('tab') ?? '';
		return SECTION_IDS.has(q) ? (q as BrainSectionId) : 'overview';
	};

	let tab = $state<string>(initialTab());
	let query = $state('');
	let searchInput = $state<HTMLInputElement>();

	$effect(() => {
		const q = page.url.searchParams.get('tab');
		if (q && SECTION_IDS.has(q) && q !== tab) tab = q;
	});

	const TAB_OPTIONS = BRAIN_SECTIONS.map((s) => ({ value: s.id, label: s.label }));
	const currentSection = $derived(BRAIN_SECTIONS.find((s) => s.id === tab) ?? BRAIN_SECTIONS[0]);
	const hits = $derived(searchBrain(query, { members: ws.members, items: ws.items }));

	function pickTab(next: string) {
		tab = next;
		const url = new URL(page.url);
		if (next === 'overview') url.searchParams.delete('tab');
		else url.searchParams.set('tab', next);
		goto(`${url.pathname}${url.search}`, { replaceState: true, noScroll: true, keepFocus: true });
	}

	function jumpToSection(section: BrainSectionId) {
		query = '';
		pickTab(section);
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
	}
</script>

<svelte:window onkeydown={onKey} />

<PageHeader
	title="Source brain"
	sub="Verified Nomi knowledge base for teammates, new joiners, and AI agents · synced to {BRAIN_BASELINE.version} ({BRAIN_BASELINE.stagingBranch})."
>
	{#snippet actions()}
		<Button variant="secondary" label="Copy llms-full URL" iconStart={Copy} onclick={copyLlmsUrl} />
		<Button variant="primary" label="Agent Fast-Boot" iconStart={Bot} onclick={() => jumpToSection('agents')} />
	{/snippet}
</PageHeader>

<div class="mb-5 flex flex-col gap-3">
	<div class="relative flex items-center">
		<span class="pointer-events-none absolute left-3 text-text-3"><Search size={15} strokeWidth={1.5} /></span>
		<input
			bind:this={searchInput}
			bind:value={query}
			type="text"
			inputmode="search"
			placeholder="Search crew, crates, domains, rules, commands, team, or launch plan…"
			aria-label="Search Source brain"
			class="h-9 w-full rounded-sm border border-border-strong bg-surface pr-16 pl-9 text-ui text-text placeholder:text-text-3 focus:border-accent focus:outline-none"
		/>
		{#if query}
			<button
				type="button"
				onclick={() => (query = '')}
				aria-label="Clear search"
				class="absolute right-2.5 inline-flex items-center gap-1 rounded-xs px-1.5 py-0.5 text-caption text-text-3 hover:text-text"
			>
				<X size={13} strokeWidth={1.5} /> Clear
			</button>
		{:else}
			<kbd class="pointer-events-none absolute right-3 rounded-xs border border-border bg-surface-2 px-1.5 py-0.5 font-mono text-label text-text-3">/</kbd>
		{/if}
	</div>

	{#if !query.trim()}
		<div class="overflow-x-auto pb-1">
			<FilterTabs label="Knowledge base sections" options={TAB_OPTIONS} bind:value={tab} onchange={pickTab} />
		</div>
	{/if}
</div>

{#if query.trim()}
	<section class="flex flex-col gap-3" aria-label="Search results">
		<div class="flex items-center justify-between gap-2">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">{hits.length} {hits.length === 1 ? 'result' : 'results'} for “{query.trim()}”</span>
		</div>
		{#if hits.length}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each hits as hit, idx (`${hit.section}-${hit.title}-${idx}`)}
					<button
						type="button"
						onclick={() => jumpToSection(hit.section)}
						class="flex w-full flex-col gap-1 border-t border-border p-3.5 text-left first:border-t-0 hover:bg-surface-2"
					>
						<div class="flex flex-wrap items-center gap-2">
							<Pill tone="info" label={hit.sectionLabel} />
							<span class="text-ui font-medium text-text">{hit.title}</span>
							<span class="font-mono text-label text-text-3">{hit.subtitle}</span>
						</div>
						<p class="line-clamp-2 text-caption text-text-2">{hit.detail}</p>
					</button>
				{/each}
			</div>
		{:else}
			<div class="flex flex-col items-center gap-3 rounded-md border border-dashed border-border-strong px-6 py-10 text-center">
				<p class="text-ui font-medium text-text">No matches for “{query.trim()}”</p>
				<p class="text-caption text-text-2">Try searching for Sora, Relay, nomi-render, pr-base.sh, stealth, or a teammate’s name.</p>
				<Button variant="secondary" label="Clear search" onclick={() => (query = '')} />
			</div>
		{/if}
	</section>
{:else}
	<div class="mb-6 flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
		<p class="text-caption text-text-2">{currentSection.summary}</p>
		<span class="font-mono text-label text-text-3">Baseline {BRAIN_BASELINE.version} · {BRAIN_BASELINE.commitSha}</span>
	</div>

	{#if tab === 'overview'}
		<BrainOverview />
	{:else if tab === 'crew'}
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
		<BrainAgents origin={data.origin} hasBearerToken={data.hasBearerToken} />
	{/if}
{/if}
