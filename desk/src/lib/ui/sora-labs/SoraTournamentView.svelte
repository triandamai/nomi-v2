<script lang="ts">
	import { ArrowRight, Bot, Crown, Flame, Swords, Trophy, Users } from '@lucide/svelte';
	import type { SoraLeaderboardRow, SoraTournamentResponse } from '$lib/domain/sora-labs';
	import Pill from '$lib/ui/Pill.svelte';

	let {
		tournament,
		humanLeader,
		totalReferences,
		humanVotesCount,
		onstartgauntlet,
		oninspect,
	}: {
		tournament: SoraTournamentResponse;
		humanLeader: SoraLeaderboardRow | null;
		totalReferences: number;
		humanVotesCount: number;
		onstartgauntlet: () => void;
		oninspect: (slug: string) => void;
	} = $props();

	const goldenWinners = $derived(
		Array.isArray(tournament?.golden_winners) ? tournament.golden_winners : [],
	);
	const aiChampion = $derived((tournament?.champion ?? goldenWinners[0] ?? null) as Record<string, any> | null);
	const stageCounts = $derived([
		{ label: 'Library', value: totalReferences || 402, desc: 'Captured sites' },
		{ label: 'Shortlist', value: Math.min(40, totalReferences || 40), desc: 'Seeded pool' },
		{ label: 'Golden 10', value: goldenWinners.length || 10, desc: 'Finalist gauntlet' },
		{
			label: 'Team #1',
			value: humanLeader ? 'Crowned' : 'Pending',
			desc: humanLeader ? humanLeader.name : 'Needs team votes',
		},
	]);

	function getSlug(entry: Record<string, any> | null | undefined): string | null {
		if (!entry) return null;
		if (typeof entry.slug === 'string' && entry.slug) return entry.slug;
		if (typeof entry.id === 'string' && entry.id.startsWith('ref:')) return entry.id.slice(4);
		return null;
	}

	function getImageUrl(entry: Record<string, any> | null | undefined): string | null {
		if (!entry) return null;
		if (typeof entry.hero_image_url === 'string' && entry.hero_image_url) return entry.hero_image_url;
		if (typeof entry.image_url === 'string' && entry.image_url) return entry.image_url;
		const slug = getSlug(entry);
		return slug ? `/api/sora-labs/media/${encodeURIComponent(slug)}` : null;
	}

	function getRecord(entry: Record<string, any> | null | undefined): string {
		if (!entry) return '—';
		const w = Number(entry.wins ?? 0);
		const l = Number(entry.losses ?? 0);
		const t = Number(entry.ties ?? 0);
		if (w === 0 && l === 0 && t === 0) return 'Unplayed';
		return `${w}–${l}${t > 0 ? `–${t}` : ''}`;
	}
</script>

<div class="flex flex-col gap-6">
	<!-- Stage Pipeline Summary -->
	<section class="rounded-md border border-border bg-surface p-4 md:p-5" aria-label="Tournament pipeline">
		<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
			<div>
				<h2 class="text-body font-semibold text-text">Selection funnel</h2>
				<p class="mt-0.5 text-caption text-text-3">From full design library to team-verified winner.</p>
			</div>
			<button
				type="button"
				onclick={onstartgauntlet}
				class="inline-flex h-8.5 w-full items-center justify-center gap-1.5 rounded-sm bg-accent px-3.5 text-caption font-medium text-accent-ink transition-opacity hover:opacity-90 sm:w-auto"
			>
				<Swords size={14} strokeWidth={1.85} />
				Start Golden 10 Gauntlet
			</button>
		</div>

		<div class="grid grid-cols-2 gap-2.5 lg:grid-cols-4">
			{#each stageCounts as stage, idx (stage.label)}
				<div class="relative flex flex-col gap-1 rounded-md border border-border bg-bg p-3.5">
					<div class="flex items-center justify-between gap-2">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">{stage.label}</span>
						{#if idx < stageCounts.length - 1}
							<ArrowRight size={12} class="hidden text-text-3 lg:block" />
						{/if}
					</div>
					<span class="font-mono text-heading font-semibold text-text tabular-nums">{stage.value}</span>
					<span class="truncate text-caption text-text-2">{stage.desc}</span>
				</div>
			{/each}
		</div>
	</section>

	<!-- Side-by-side Champions -->
	<section class="grid gap-4 lg:grid-cols-2" aria-label="Champion comparison">
		<!-- AI Tournament Champion -->
		<article class="flex flex-col overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<Bot size={15} strokeWidth={1.75} class="text-text-2" />
					<h3 class="text-ui font-semibold text-text">AI Tournament Champion</h3>
				</div>
				<Pill tone="info" label="AI Judge" />
			</div>

			{#if aiChampion}
				{@const aiSlug = getSlug(aiChampion)}
				{@const aiImg = getImageUrl(aiChampion)}
				<div class="flex flex-1 flex-col gap-3 p-4">
					{#if aiImg}
						<button
							type="button"
							onclick={() => aiSlug && oninspect(aiSlug)}
							class="group block overflow-hidden rounded-sm border border-border bg-bg text-left"
						>
							<img
								src={aiImg}
								alt="{aiChampion.title ?? aiChampion.name ?? 'AI Champion'}"
								loading="lazy"
								class="aspect-[16/10] w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.02]"
							/>
						</button>
					{/if}
					<div class="flex items-start justify-between gap-3">
						<div class="min-w-0">
							<p class="truncate text-body font-semibold text-text">{aiChampion.title ?? aiChampion.name ?? 'Champion'}</p>
							<p class="font-mono text-label text-text-3">{aiChampion.vertical ?? 'general'} · {getRecord(aiChampion)}</p>
						</div>
						{#if aiSlug}
							<button
								type="button"
								onclick={() => oninspect(aiSlug)}
								class="shrink-0 rounded-sm border border-border-strong bg-bg px-2.5 py-1 text-caption font-medium text-text transition-colors hover:bg-surface-2"
							>
								Inspect
							</button>
						{/if}
					</div>
				</div>
			{:else}
				<div class="flex flex-1 flex-col items-center justify-center gap-2 px-6 py-12 text-center">
					<Trophy size={22} class="text-text-3" />
					<p class="text-ui text-text-2">No tournament snapshot synced yet.</p>
				</div>
			{/if}
		</article>

		<!-- Team Human #1 -->
		<article class="flex flex-col overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<Crown size={15} strokeWidth={1.75} class="text-warning" />
					<h3 class="text-ui font-semibold text-text">Team Human #1</h3>
				</div>
				<Pill tone={humanLeader ? 'go' : 'muted'} label={humanLeader ? `${humanVotesCount} votes` : 'Awaiting votes'} />
			</div>

			{#if humanLeader}
				{@const hSlug = getSlug(humanLeader)}
				{@const hImg = getImageUrl(humanLeader)}
				<div class="flex flex-1 flex-col gap-3 p-4">
					{#if hImg}
						<button
							type="button"
							onclick={() => hSlug && oninspect(hSlug)}
							class="group block overflow-hidden rounded-sm border border-border bg-bg text-left"
						>
							<img
								src={hImg}
								alt="{humanLeader.name}"
								loading="lazy"
								class="aspect-[16/10] w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.02]"
							/>
						</button>
					{/if}
					<div class="flex items-start justify-between gap-3">
						<div class="min-w-0">
							<p class="truncate text-body font-semibold text-text">{humanLeader.name}</p>
							<p class="font-mono text-label text-text-3 tabular-nums">
								{humanLeader.vertical} · μ {Math.round(humanLeader.mu)} · {humanLeader.wins}–{humanLeader.losses}–{humanLeader.ties}
							</p>
						</div>
						{#if hSlug}
							<button
								type="button"
								onclick={() => oninspect(hSlug)}
								class="shrink-0 rounded-sm border border-border-strong bg-bg px-2.5 py-1 text-caption font-medium text-text transition-colors hover:bg-surface-2"
							>
								Inspect
							</button>
						{/if}
					</div>
				</div>
			{:else}
				<div class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-12 text-center">
					<Users size={22} class="text-text-3" />
					<div class="space-y-1">
						<p class="text-ui font-medium text-text">No human champion crowned yet</p>
						<p class="max-w-xs text-caption text-text-3">Run the Golden 10 gauntlet to cast team votes and see if the team agrees with the AI judge.</p>
					</div>
					<button
						type="button"
						onclick={onstartgauntlet}
						class="inline-flex h-8.5 items-center gap-1.5 rounded-sm bg-accent px-3.5 text-caption font-medium text-accent-ink transition-opacity hover:opacity-90"
					>
						<Flame size={13} />
						Vote Golden 10
					</button>
				</div>
			{/if}
		</article>
	</section>

	<!-- Golden 10 Podium Grid -->
	<section class="flex flex-col gap-3" aria-label="Golden 10 podium">
		<div class="flex flex-wrap items-center justify-between gap-2">
			<h2 class="text-body font-semibold text-text">Golden 10 podium</h2>
			<span class="font-mono text-label text-text-3 tabular-nums">{goldenWinners.length} finalists</span>
		</div>

		{#if goldenWinners.length > 0}
			<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
				{#each goldenWinners as rawEntry, idx (String(rawEntry.id ?? rawEntry.slug ?? idx))}
					{@const entry = rawEntry as Record<string, any>}
					{@const slug = getSlug(entry)}
					{@const img = getImageUrl(entry)}
					{@const rank = Number(entry.rank ?? idx + 1)}
					<button
						type="button"
						onclick={() => slug && oninspect(slug)}
						disabled={!slug}
						class="group flex flex-col overflow-hidden rounded-md border border-border bg-surface text-left transition-colors hover:border-border-strong disabled:cursor-default"
					>
						<div class="relative aspect-[16/10] w-full overflow-hidden bg-bg">
							{#if img}
								<img
									src={img}
									alt="{entry.title ?? entry.name ?? `Rank #${rank}`}"
									loading="lazy"
									class="h-full w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.03]"
								/>
							{/if}
							<span
								class={[
									'absolute top-2 left-2 inline-flex items-center gap-1 rounded-xs px-1.5 py-0.5 font-mono text-micro font-semibold tabular-nums',
									rank === 1 ? 'bg-accent text-accent-ink' : 'bg-bg/90 text-text ring-1 ring-border',
								]}
							>
								{#if rank === 1}<Crown size={10} />{/if}
								#{rank}
							</span>
						</div>
						<div class="flex flex-col gap-1 p-3">
							<p class="truncate text-caption font-semibold text-text">{entry.title ?? entry.name ?? slug ?? `Finalist ${rank}`}</p>
							<div class="flex items-center justify-between gap-2 font-mono text-micro text-text-3 tabular-nums">
								<span class="truncate">{entry.vertical ?? 'general'}</span>
								<span class="shrink-0">{getRecord(entry)}</span>
							</div>
						</div>
					</button>
				{/each}
			</div>
		{:else}
			<div class="rounded-md border border-dashed border-border-strong bg-surface p-10 text-center">
				<p class="text-ui text-text-2">Golden 10 tournament data hasn't been pushed yet.</p>
				<p class="mt-1 text-caption text-text-3">Sync from your local lab with <code class="font-mono text-text">node eval/sora-lab/cli.mjs sync push</code>.</p>
			</div>
		{/if}
	</section>
</div>
