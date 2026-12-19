<script lang="ts">
	import { Bot, Crown, Flame, Globe, LoaderCircle, MessageSquare, Scale, Users } from '@lucide/svelte';
	import type { SoraLeaderboardResponse, SoraLeaderboardRow } from '$lib/domain/sora-labs';
	import Person from '$lib/ui/Person.svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';

	let {
		leaderboard,
		activeScope,
		loading = false,
		onscopechange,
		oninspect,
	}: {
		leaderboard: SoraLeaderboardResponse;
		activeScope: 'human_expert' | 'all' | 'ai_judge';
		loading?: boolean;
		onscopechange: (scope: 'human_expert' | 'all' | 'ai_judge') => void;
		oninspect: (slug: string) => void;
	} = $props();

	const SCOPES: { id: 'human_expert' | 'all' | 'ai_judge'; label: string; icon: any }[] = [
		{ id: 'human_expert', label: 'Team Experts', icon: Users },
		{ id: 'all', label: 'Combined', icon: Scale },
		{ id: 'ai_judge', label: 'AI Judge', icon: Bot },
	];

	function tierTone(tier: string): Tone {
		if (tier === 'strong') return 'go';
		if (tier === 'good') return 'info';
		if (tier === 'related') return 'warn';
		return 'muted';
	}

	function rowSlug(row: SoraLeaderboardRow): string | null {
		if (row.id.startsWith('ref:')) return row.id.slice(4);
		return null;
	}

	let failedThumbs = $state<Record<string, boolean>>({});

	function rowThumb(row: SoraLeaderboardRow): string | null {
		if (!row.hero_image_url) return null;
		return failedThumbs[row.id] ? null : row.hero_image_url;
	}

	function markThumbFailed(id: string) {
		failedThumbs = { ...failedThumbs, [id]: true };
	}

	function plural(count: number, singular: string, pluralWord = `${singular}s`): string {
		return `${count} ${count === 1 ? singular : pluralWord}`;
	}

	function formatTag(tag: string): string {
		return tag
			.replace(/_/g, ' ')
			.replace(/\b\w/g, (c) => c.toUpperCase());
	}

	const rankings = $derived(Array.isArray(leaderboard?.rankings) ? leaderboard.rankings : []);
	const allExperts = $derived(Array.isArray(leaderboard?.experts) ? leaderboard.experts : []);
	const experts = $derived(
		activeScope === 'all'
			? allExperts
			: allExperts.filter((e) => e.vote_source === activeScope),
	);
	const coachDigest = $derived(Array.isArray(leaderboard?.coach_digest) ? leaderboard.coach_digest : []);
	const disagreements = $derived(Array.isArray(leaderboard?.disagreements) ? leaderboard.disagreements : []);
</script>

<div class="flex flex-col gap-6">
	<!-- Scope Toggle & Vote Totals -->
	<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
		<div role="tablist" aria-label="Leaderboard scope" class="inline-flex w-full rounded-sm border border-border-strong bg-surface p-0.5 sm:w-auto">
			{#each SCOPES as s (s.id)}
				{@const Icon = s.icon}
				<button
					type="button"
					role="tab"
					aria-selected={activeScope === s.id}
					onclick={() => onscopechange(s.id)}
					class={[
						'flex h-8 flex-1 items-center justify-center gap-1.5 rounded-xs px-3 text-caption font-medium whitespace-nowrap transition-colors sm:flex-none',
						activeScope === s.id ? 'bg-surface-2 text-text ring-1 ring-border' : 'text-text-3 hover:text-text',
					]}
				>
					<Icon size={13} strokeWidth={1.75} />
					<span>{s.label}</span>
				</button>
			{/each}
		</div>

		<div class="flex flex-wrap items-center gap-3 font-mono text-label text-text-3 tabular-nums">
			<span>{leaderboard.human_expert_votes ?? 0} team votes</span>
			<span aria-hidden="true">·</span>
			<span>{leaderboard.ai_judge_votes ?? 0} AI judge votes</span>
			{#if loading}
				<LoaderCircle size={13} class="animate-spin text-accent" />
			{/if}
		</div>
	</div>

	<!-- Team Participation Strip -->
	{#if experts.length > 0}
		<section class="rounded-md border border-border bg-surface p-4" aria-label="Team participation">
			<div class="mb-3 flex items-center justify-between gap-2">
				<h2 class="text-ui font-semibold text-text">Team participation</h2>
				<span class="font-mono text-label text-text-3 tabular-nums">{plural(experts.length, 'contributor')}</span>
			</div>
			<div class="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
				{#each experts as expert (expert.expert_id)}
					{@const g10Done = Math.min(expert.pairwise, 9)}
					{@const g10Pct = Math.min(100, Math.round((g10Done / 9) * 100))}
					<div class="flex flex-col gap-2 rounded-sm border border-border bg-bg p-3">
						<div class="flex items-center justify-between gap-2">
							<div class="min-w-0 flex-1">
								<Person name={expert.expert_name || expert.expert_id} size="md" />
							</div>
							<span class="shrink-0 font-mono text-micro text-text-3 tabular-nums">{plural(expert.votes, 'vote')}</span>
						</div>
						<div class="flex items-center justify-between gap-2 text-micro text-text-3">
							<span class="truncate">{expert.expert_role || (expert.vote_source === 'ai_judge' ? 'AI Judge' : 'Team member')}</span>
							<span class="shrink-0 font-mono tabular-nums">{plural(expert.pairwise, 'pair')}</span>
						</div>
						<div class="h-1 w-full overflow-hidden rounded-full bg-surface-2">
							<div class="h-full rounded-full bg-accent transition-[width] duration-200" style="width: {g10Pct}%;"></div>
						</div>
					</div>
				{/each}
			</div>
		</section>
	{/if}

	<!-- Leaderboard Table (Desktop) / Cards (Mobile) -->
	<section class="overflow-hidden rounded-md border border-border bg-surface" aria-label="Glicko-2 leaderboard">
		<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
			<h2 class="text-ui font-semibold text-text">Glicko-2 rankings</h2>
			<span class="font-mono text-label text-text-3 tabular-nums">{rankings.length} ranked</span>
		</div>

		{#if rankings.length === 0}
			<div class="px-6 py-14 text-center">
				<p class="text-ui font-medium text-text">No votes recorded in this scope yet</p>
				<p class="mt-1 text-caption text-text-3">Switch to Vote to start ranking the Golden 10 or compare pairs.</p>
			</div>
		{:else}
			<!-- Desktop Table -->
			<div class="hidden overflow-x-auto md:block">
				<table class="w-full border-collapse text-left">
					<thead>
						<tr class="border-b border-border bg-bg/60 font-mono text-label tracking-label text-text-3 uppercase">
							<th class="px-4 py-2.5 font-medium">Rank</th>
							<th class="px-4 py-2.5 font-medium">Site</th>
							<th class="px-4 py-2.5 text-right font-medium">Score (<span class="normal-case">μ</span> ± 95% CI)</th>
							<th class="px-4 py-2.5 text-right font-medium">Record (W–L–T)</th>
							<th class="px-4 py-2.5 font-medium">Tier</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-border">
						{#each rankings as row, idx (row.id)}
							{@const slug = rowSlug(row)}
							{@const thumb = rowThumb(row)}
							{@const ciHalf = Math.round(1.96 * Number(row.phi ?? 0))}
							<tr
								class={['transition-colors', slug ? 'cursor-pointer hover:bg-surface-2/60' : '']}
								onclick={() => slug && oninspect(slug)}
							>
								<td class="px-4 py-3 font-mono text-ui font-semibold text-text-2 tabular-nums">
									<span class="inline-flex items-center gap-1">
										{#if idx === 0}<Crown size={13} class="text-warning" />{/if}
										#{idx + 1}
									</span>
								</td>
								<td class="px-4 py-3">
									<div class="flex items-center gap-3">
										{#if thumb}
											<img
												src={thumb}
												alt=""
												loading="lazy"
												onerror={() => markThumbFailed(row.id)}
												class="h-10 w-16 shrink-0 rounded-xs border border-border bg-bg object-cover object-top"
											/>
										{:else}
											<span
												aria-hidden="true"
												class="flex h-10 w-16 shrink-0 items-center justify-center rounded-xs border border-border bg-bg text-text-3"
											>
												<Globe size={14} strokeWidth={1.6} />
											</span>
										{/if}
										<div class="min-w-0">
											<div class="flex items-center gap-1.5">
												<span class="truncate text-ui font-medium text-text">{row.name}</span>
												{#if row.is_golden}
													<Pill tone="warn" label="G10" />
												{/if}
											</div>
											<span class="font-mono text-micro text-text-3">{row.vertical || 'general'}</span>
										</div>
									</div>
								</td>
								<td class="px-4 py-3 text-right font-mono text-ui text-text tabular-nums">
									<span class="font-semibold">{Math.round(row.mu)}</span>
									<span class="text-caption text-text-3"> ± {ciHalf}</span>
								</td>
								<td class="px-4 py-3 text-right font-mono text-caption text-text-2 tabular-nums">
									{row.wins}–{row.losses}–{row.ties}
								</td>
								<td class="px-4 py-3">
									<Pill tone={tierTone(row.tier)} label={row.tier} />
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

			<!-- Mobile Card List -->
			<div class="divide-y divide-border md:hidden">
				{#each rankings as row, idx (row.id)}
					{@const slug = rowSlug(row)}
					{@const thumb = rowThumb(row)}
					{@const ciHalf = Math.round(1.96 * Number(row.phi ?? 0))}
					<button
						type="button"
						onclick={() => slug && oninspect(slug)}
						disabled={!slug}
						class="flex w-full items-center gap-3 p-3.5 text-left transition-colors hover:bg-surface-2/60 disabled:cursor-default"
					>
						<span class="w-7 shrink-0 font-mono text-caption font-semibold text-text-2 tabular-nums">#{idx + 1}</span>
						{#if thumb}
							<img
								src={thumb}
								alt=""
								loading="lazy"
								onerror={() => markThumbFailed(row.id)}
								class="h-11 w-16 shrink-0 rounded-xs border border-border bg-bg object-cover object-top"
							/>
						{:else}
							<span
								aria-hidden="true"
								class="flex h-11 w-16 shrink-0 items-center justify-center rounded-xs border border-border bg-bg text-text-3"
							>
								<Globe size={14} strokeWidth={1.6} />
							</span>
						{/if}
						<div class="min-w-0 flex-1">
							<div class="flex items-center gap-1.5">
								<p class="truncate text-ui font-medium text-text">{row.name}</p>
							</div>
							<div class="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 font-mono text-micro text-text-3 tabular-nums">
								<span>μ {Math.round(row.mu)} ± {ciHalf}</span>
								<span>·</span>
								<span>{row.wins}–{row.losses}–{row.ties}</span>
							</div>
						</div>
						<Pill tone={tierTone(row.tier)} label={row.tier} />
					</button>
				{/each}
			</div>
		{/if}
	</section>

	<!-- Rejection-Tag Coach -->
	{#if coachDigest.length > 0}
		<section class="flex flex-col gap-3" aria-label="Rejection-tag coach">
			<div class="flex items-center gap-2">
				<MessageSquare size={15} strokeWidth={1.75} class="text-warning" />
				<h2 class="text-ui font-semibold text-text">Rejection-tag coach</h2>
			</div>
			<div class="grid gap-3 md:grid-cols-2 lg:grid-cols-3">
				{#each coachDigest as item (item.tag)}
					{@const pct = Math.round(Number(item.share ?? 0) * 100)}
					<article class="flex flex-col gap-2.5 rounded-md border border-border bg-surface p-4">
						<div class="flex items-center justify-between gap-2">
							<span class="text-ui font-semibold text-text">{formatTag(item.tag)}</span>
							<span class="font-mono text-label text-text-2 tabular-nums">{item.count}× ({pct}%)</span>
						</div>
						<div class="h-1.5 w-full overflow-hidden rounded-full bg-surface-2">
							<div class="h-full rounded-full bg-warning" style="width: {Math.max(4, pct)}%;"></div>
						</div>
						<p class="text-caption leading-relaxed text-text-2">{item.hint || item.recommendation}</p>
					</article>
				{/each}
			</div>
		</section>
	{/if}

	<!-- Human vs AI Disagreements -->
	{#if disagreements.length > 0}
		<section class="flex flex-col gap-3" aria-label="Human vs AI disagreements">
			<div class="flex items-center gap-2">
				<Flame size={15} strokeWidth={1.75} class="text-danger" />
				<h2 class="text-ui font-semibold text-text">Human vs AI disagreements</h2>
			</div>
			<div class="grid gap-3 md:grid-cols-2">
				{#each disagreements as d (d.id ?? d.scenario_id)}
					<article class="flex flex-col gap-2 rounded-md border border-border bg-surface p-4">
						<div class="flex items-center justify-between gap-2">
							<span class="font-mono text-label text-text-3">{d.scenario_id}</span>
							<Pill tone="warn" label="Split" />
						</div>
						<div class="grid grid-cols-2 gap-2 text-caption">
							<div class="rounded-sm border border-border bg-bg p-2.5">
								<span class="block font-mono text-micro text-text-3 uppercase">Team pick</span>
								<span class="mt-0.5 block truncate font-medium text-text">{d.expert_winner}</span>
							</div>
							<div class="rounded-sm border border-border bg-bg p-2.5">
								<span class="block font-mono text-micro text-text-3 uppercase">AI judge</span>
								<span class="mt-0.5 block truncate font-medium text-text-2">{d.llm_winner}</span>
							</div>
						</div>
						{#if Array.isArray(d.reason_tags) && d.reason_tags.length > 0}
							<div class="flex flex-wrap gap-1.5 pt-1">
								{#each d.reason_tags as tag}
									<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-3">{formatTag(tag)}</span>
								{/each}
							</div>
						{/if}
					</article>
				{/each}
			</div>
		</section>
	{/if}
</div>
