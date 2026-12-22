<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ChartColumn, GraduationCap, LayoutGrid, Search, Swords, Trophy, Terminal } from '@lucide/svelte';
	import type { SoraLeaderboardResponse, SoraTournamentResponse } from '$lib/domain/sora-labs';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import SoraLessonsView from '$lib/ui/sora-labs/SoraLessonsView.svelte';
	import SoraLibraryView from '$lib/ui/sora-labs/SoraLibraryView.svelte';
	import SoraRankingsView from '$lib/ui/sora-labs/SoraRankingsView.svelte';
	import SoraReferenceInspector from '$lib/ui/sora-labs/SoraReferenceInspector.svelte';
	import SoraSearchView from '$lib/ui/sora-labs/SoraSearchView.svelte';
	import SoraTournamentView from '$lib/ui/sora-labs/SoraTournamentView.svelte';
	import SoraVoteArena from '$lib/ui/sora-labs/SoraVoteArena.svelte';

	type TabKey = 'search' | 'vote' | 'rankings' | 'library' | 'tournament' | 'lessons';
	const VALID_TABS: TabKey[] = ['search', 'vote', 'rankings', 'library', 'tournament', 'lessons'];

	const TABS: { id: TabKey; label: string; shortLabel: string; icon: any }[] = [
		{ id: 'search', label: 'Search', shortLabel: 'Search', icon: Search },
		{ id: 'vote', label: 'Vote', shortLabel: 'Vote', icon: Swords },
		{ id: 'rankings', label: 'Rankings', shortLabel: 'Rank', icon: ChartColumn },
		{ id: 'library', label: 'Library', shortLabel: 'Lib', icon: LayoutGrid },
		{ id: 'tournament', label: 'Tournament', shortLabel: 'Cup', icon: Trophy },
		{ id: 'lessons', label: 'Lessons', shortLabel: 'Learn', icon: GraduationCap },
	];

	let { data } = $props();

	let activeTab = $state<TabKey>('vote');
	let leaderboard = $state<SoraLeaderboardResponse | null>(null);
	let tournament = $state<SoraTournamentResponse | null>(null);
	let leaderboardScope = $state<'human_expert' | 'all' | 'ai_judge'>('human_expert');
	let loadingLeaderboard = $state(false);
	let inspectedSlug = $state<string | null>(null);

	$effect(() => {
		const rawTab = page.url.searchParams.get('tab');
		if (rawTab && VALID_TABS.includes(rawTab as TabKey)) {
			activeTab = rawTab as TabKey;
		}
	});

	$effect(() => {
		if (!leaderboard && data.leaderboard) leaderboard = data.leaderboard;
		if (!tournament && data.tournament) tournament = data.tournament;
	});

	function selectTab(next: TabKey) {
		activeTab = next;
		const url = new URL(page.url);
		url.searchParams.set('tab', next);
		void goto(url.pathname + url.search, { replaceState: true, keepFocus: true, noScroll: true });
	}

	async function refreshLeaderboard(scope: 'human_expert' | 'all' | 'ai_judge' = leaderboardScope) {
		loadingLeaderboard = true;
		try {
			const res = await fetch(`/api/sora-labs/leaderboard?scope=${encodeURIComponent(scope)}`);
			if (res.ok) {
				leaderboard = (await res.json()) as SoraLeaderboardResponse;
			}
		} catch {
			// Leave previous leaderboard intact on transient refresh failure.
		} finally {
			loadingLeaderboard = false;
		}
	}

	async function refreshTournament() {
		try {
			const res = await fetch('/api/sora-labs/tournament');
			if (res.ok) {
				tournament = (await res.json()) as SoraTournamentResponse;
			}
		} catch {
			// Leave previous tournament snapshot intact on transient refresh failure.
		}
	}

	function handleVoted(nextLeaderboard?: SoraLeaderboardResponse) {
		if (nextLeaderboard && leaderboardScope === 'all') {
			leaderboard = nextLeaderboard;
		} else {
			void refreshLeaderboard(leaderboardScope);
		}
		void refreshTournament();
	}

	function handleScopeChange(scope: 'human_expert' | 'all' | 'ai_judge') {
		leaderboardScope = scope;
		void refreshLeaderboard(scope);
	}

	const totalReferences = $derived(Number(data.referencesMeta?.total ?? data.health?.references_count ?? 0));
	const activeLeaderboard = $derived(leaderboard ?? data.leaderboard);
	const activeTournament = $derived(tournament ?? data.tournament);
	const humanVotes = $derived(Number(activeLeaderboard?.human_expert_votes ?? data.health?.human_votes_count ?? 0));
	const goldenCount = $derived(Array.isArray(activeTournament?.golden_winners) ? activeTournament.golden_winners.length : Number(data.health?.golden_count ?? 0));
	const humanLeader = $derived(
		activeTournament?.human_champion ??
			(Array.isArray(activeLeaderboard?.human_rankings) && activeLeaderboard.human_rankings.length > 0
				? activeLeaderboard.human_rankings[0]
				: null),
	);
	const subtitle = $derived(`${totalReferences} sites · ${humanVotes} team votes · Golden ${goldenCount || 10}`);
	const isEmptyDb = $derived(totalReferences === 0);
</script>

<div class="flex flex-col gap-6">
	<PageHeader title="Sora Labs" sub={subtitle} />

	{#if isEmptyDb}
		<section class="flex flex-col items-center justify-center gap-4 rounded-md border border-dashed border-border-strong bg-surface px-6 py-16 text-center">
			<span class="flex size-10 items-center justify-center rounded-md bg-surface-2 text-text-2">
				<Terminal size={20} strokeWidth={1.75} />
			</span>
			<div class="max-w-md space-y-1.5">
				<h2 class="text-body font-semibold text-text">No design references synced yet</h2>
				<p class="text-ui text-text-2">
					Push the reference library, screenshots, and Golden 10 tournament from a synced Mac to start voting with the team.
				</p>
			</div>
			<code class="rounded-sm border border-border-strong bg-bg px-3.5 py-2 font-mono text-caption text-text">
				node eval/sora-lab/cli.mjs sync push
			</code>
		</section>
	{:else}
		<!-- Horizontal Studio Tabs -->
		<nav aria-label="Sora Labs sections" class="flex gap-0 overflow-x-auto border-b border-border pb-px sm:gap-1">
			{#each TABS as tab (tab.id)}
				{@const Icon = tab.icon}
				{@const isActive = activeTab === tab.id}
				<button
					type="button"
					onclick={() => selectTab(tab.id)}
					aria-current={isActive ? 'page' : undefined}
					aria-label={tab.label}
					class={[
						'relative flex h-9 shrink-0 items-center gap-1 px-2 text-caption font-medium whitespace-nowrap transition-colors sm:gap-1.5 sm:px-3 sm:text-ui',
						isActive ? 'text-text' : 'text-text-3 hover:text-text',
					]}
				>
					<Icon size={13} strokeWidth={1.75} class={isActive ? 'text-accent' : ''} />
					<span class="sm:hidden">{tab.shortLabel}</span>
					<span class="hidden sm:inline">{tab.label}</span>
					{#if isActive}
						<span aria-hidden="true" class="absolute inset-x-0 bottom-0 h-0.5 rounded-full bg-accent"></span>
					{/if}
				</button>
			{/each}
		</nav>

		<!-- Tab Canvas -->
		{#if activeTab === 'search'}
			<SoraSearchView oninspect={(s) => (inspectedSlug = s)} />
		{:else if activeTab === 'vote'}
			<SoraVoteArena
				initialGoldenDeck={data.goldenDeck}
				onvoted={handleVoted}
				onviewrankings={() => selectTab('rankings')}
				oninspect={(s) => (inspectedSlug = s)}
			/>
		{:else if activeTab === 'rankings'}
			<SoraRankingsView
				leaderboard={activeLeaderboard}
				activeScope={leaderboardScope}
				loading={loadingLeaderboard}
				onscopechange={handleScopeChange}
				oninspect={(s) => (inspectedSlug = s)}
			/>
		{:else if activeTab === 'library'}
			<SoraLibraryView
				initialReferences={data.referencesMeta.references}
				initialTotal={data.referencesMeta.total}
				verticals={data.referencesMeta.verticals}
				oninspect={(s) => (inspectedSlug = s)}
			/>
		{:else if activeTab === 'tournament'}
			<SoraTournamentView
				tournament={activeTournament}
				{humanLeader}
				{totalReferences}
				humanVotesCount={humanVotes}
				onstartgauntlet={() => selectTab('vote')}
				oninspect={(s) => (inspectedSlug = s)}
			/>
		{:else if activeTab === 'lessons'}
			<SoraLessonsView />
		{/if}
	{/if}
</div>

<SoraReferenceInspector slug={inspectedSlug} onclose={() => (inspectedSlug = null)} />
