<script lang="ts">
	import {
		ArrowLeft,
		ArrowRight,
		CircleAlert,
		CircleCheck,
		Crown,
		Equal,
		Flame,
		Heart,
		LoaderCircle,
		RotateCcw,
		SkipForward,
		Swords,
		ThumbsDown,
		ThumbsUp,
		Trophy,
		X,
		ZoomIn,
	} from '@lucide/svelte';
	import {
		SORA_REJECTION_TAGS,
		type SoraDeckCard,
		type SoraDeckPair,
		type SoraDeckResponse,
		type SoraLeaderboardResponse,
	} from '$lib/domain/sora-labs';
	import Pill from '$lib/ui/Pill.svelte';

	type VoteMode = 'golden10' | 'pairwise' | 'single';

	let {
		initialGoldenDeck,
		onvoted,
		onviewrankings,
		oninspect,
	}: {
		initialGoldenDeck: SoraDeckResponse;
		onvoted: (leaderboard?: SoraLeaderboardResponse) => void;
		onviewrankings: () => void;
		oninspect: (slug: string) => void;
	} = $props();

	const MODE_TABS: { id: VoteMode; label: string; icon: any }[] = [
		{ id: 'golden10', label: 'Golden 10', icon: Crown },
		{ id: 'pairwise', label: 'Compare Pairs', icon: Swords },
		{ id: 'single', label: 'Rate One', icon: Heart },
	];

	const TAG_LABELS: Record<string, string> = {
		typography_scale: 'Type scale',
		spacing_rhythm: 'Spacing',
		color_slop: 'Color slop',
		contrast: 'Contrast',
		layout_overflow: 'Overflow',
		slop_copy: 'Slop copy',
		hierarchy: 'Hierarchy',
		mobile_fit: 'Mobile fit',
	};

	function formatTag(tag: string): string {
		if (TAG_LABELS[tag]) return TAG_LABELS[tag];
		return tag.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
	}

	let mode = $state<VoteMode>('golden10');
	let deck = $state<SoraDeckResponse | null>(null);
	let initialized = $state(false);
	let loadingDeck = $state(false);
	let submitting = $state(false);
	let errorMsg = $state<string | null>(null);
	let toastMsg = $state<string | null>(null);
	let toastTimer: ReturnType<typeof setTimeout> | undefined;

	let selectedTags = $state<string[]>([]);
	let comment = $state('');

	let lightboxCard = $state<{ title: string; url: string } | null>(null);

	let kingCard = $state<SoraDeckCard | null>(null);
	let challengerQueue = $state<SoraDeckCard[]>([]);
	let gauntletTotal = $state(0);
	let gauntletDone = $state(0);
	let winStreak = $state(0);

	let pairIdx = $state(0);
	let singleIdx = $state(0);

	function showToast(msg: string) {
		clearTimeout(toastTimer);
		toastMsg = msg;
		toastTimer = setTimeout(() => {
			toastMsg = null;
		}, 2000);
	}

	function setupGolden10(nextDeck: SoraDeckResponse, isReset: boolean) {
		const cards = Array.isArray(nextDeck?.cards) ? nextDeck.cards : [];
		const pairs = Array.isArray(nextDeck?.pairs) ? nextDeck.pairs : [];
		winStreak = 0;

		if (cards.length < 2) {
			kingCard = cards[0] ?? null;
			challengerQueue = [];
			gauntletTotal = 0;
			gauntletDone = 0;
			return;
		}

		const totalChallenges = cards.length - 1;
		gauntletTotal = totalChallenges;

		if (isReset || pairs.length >= totalChallenges) {
			kingCard = cards[0];
			challengerQueue = cards.slice(1);
			gauntletDone = 0;
			return;
		}

		if (pairs.length === 0) {
			kingCard = cards[0];
			challengerQueue = [];
			gauntletDone = totalChallenges;
			return;
		}

		const remainingIds = new Set(pairs.map((p) => p.right?.id).filter(Boolean));
		const kingId = pairs[0]?.left?.id ?? cards[0].id;
		const resolvedKing = cards.find((c) => c.id === kingId) ?? cards[0];
		const remainingCards =
			remainingIds.size > 0
				? cards.filter((c) => c.id !== resolvedKing.id && remainingIds.has(c.id))
				: cards.slice(Math.max(1, cards.length - pairs.length));

		kingCard = resolvedKing;
		challengerQueue = remainingCards;
		gauntletDone = Math.max(0, totalChallenges - remainingCards.length);
	}

	$effect(() => {
		if (!initialized) {
			deck = initialGoldenDeck;
			setupGolden10(initialGoldenDeck, false);
			initialized = true;
		}
	});

	async function loadDeck(targetMode: VoteMode, reset = false) {
		loadingDeck = true;
		errorMsg = null;
		selectedTags = [];
		comment = '';

		try {
			const params = new URLSearchParams({ mode: targetMode });
			if (reset) params.set('reset', '1');
			const res = await fetch(`/api/sora-labs/deck?${params.toString()}`);
			if (!res.ok) {
				errorMsg = 'Could not load voting cards right now. Try again.';
				return;
			}
			const data = (await res.json()) as SoraDeckResponse;
			deck = data;
			pairIdx = 0;
			singleIdx = 0;
			if (targetMode === 'golden10') {
				setupGolden10(data, reset);
			}
		} catch {
			errorMsg = 'Could not reach the server. Check your connection and try again.';
		} finally {
			loadingDeck = false;
		}
	}

	function switchMode(next: VoteMode) {
		if (mode === next && deck) return;
		mode = next;
		void loadDeck(next, false);
	}

	function toggleTag(tag: string) {
		if (selectedTags.includes(tag)) {
			selectedTags = selectedTags.filter((t) => t !== tag);
		} else {
			selectedTags = [...selectedTags, tag];
		}
	}

	function cardSlug(card: SoraDeckCard | null | undefined): string | null {
		if (!card) return null;
		if (card.slug) return card.slug;
		if (card.id?.startsWith('ref:')) return card.id.slice(4);
		return null;
	}

	function cardImage(card: SoraDeckCard | null | undefined): string | null {
		if (!card) return null;
		if (card.hero_image_url) return card.hero_image_url;
		if (card.image_url) return card.image_url;
		const slug = cardSlug(card);
		return slug ? `/api/sora-labs/media/${encodeURIComponent(slug)}` : null;
	}

	const currentChallenger = $derived(challengerQueue[0] ?? null);
	const goldenDone = $derived(mode === 'golden10' && gauntletTotal > 0 && challengerQueue.length === 0);

	const activePairs = $derived<SoraDeckPair[]>(Array.isArray(deck?.pairs) ? deck.pairs : []);
	const currentPair = $derived<SoraDeckPair | null>(mode === 'pairwise' ? (activePairs[pairIdx] ?? null) : null);
	const pairSides = $derived<{ left: SoraDeckCard | null; right: SoraDeckCard | null }>({
		left: currentPair?.left ?? null,
		right: currentPair?.right ?? null,
	});

	const activeCards = $derived(Array.isArray(deck?.cards) ? deck.cards : []);
	const currentSingle = $derived(mode === 'single' ? (activeCards[singleIdx] ?? null) : null);

	async function postVote(payload: Record<string, unknown>): Promise<boolean> {
		submitting = true;
		errorMsg = null;
		try {
			const res = await fetch('/api/sora-labs/vote', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(payload),
			});
			if (!res.ok) {
				errorMsg = "Couldn't save your vote. Try again.";
				return false;
			}
			const data = await res.json();
			selectedTags = [];
			comment = '';
			onvoted(data?.leaderboard);
			return true;
		} catch {
			errorMsg = "Couldn't save your vote. Check your connection and try again.";
			return false;
		} finally {
			submitting = false;
		}
	}

	async function voteGolden(choice: 'king' | 'challenger' | 'tie' | 'skip') {
		if (!kingCard || !currentChallenger || submitting) return;
		const king = kingCard;
		const challenger = currentChallenger;

		if (choice === 'skip') {
			challengerQueue = challengerQueue.slice(1);
			gauntletDone = Math.min(gauntletTotal, gauntletDone + 1);
			showToast('Skipped challenger');
			return;
		}

		const winner = choice === 'challenger' ? challenger : king;
		const loser = choice === 'challenger' ? king : challenger;
		const verdict = choice === 'tie' ? 'tie' : choice === 'king' ? 'left' : 'right';

		const ok = await postVote({
			mode: 'pairwise',
			subject_type: 'reference',
			scenario_id: 'golden10',
			pair_id: `koth-${king.slug || king.id}-vs-${challenger.slug || challenger.id}`,
			winner_id: winner.id,
			loser_id: loser.id,
			verdict,
			reason_tags: selectedTags,
			comment: comment.trim(),
		});

		if (!ok) return;

		if (choice === 'challenger') {
			kingCard = challenger;
			winStreak = 1;
			showToast(`${challenger.title} takes the crown`);
		} else if (choice === 'king') {
			winStreak += 1;
			showToast(`${king.title} stays on (${winStreak}×)`);
		} else {
			showToast('Recorded tie');
		}

		challengerQueue = challengerQueue.slice(1);
		gauntletDone = Math.min(gauntletTotal, gauntletDone + 1);
	}

	async function votePair(choice: 'left' | 'right' | 'tie' | 'skip') {
		if (!pairSides.left || !pairSides.right || submitting) return;
		if (choice === 'skip') {
			pairIdx += 1;
			showToast('Skipped pair');
			return;
		}

		const left = pairSides.left;
		const right = pairSides.right;
		const winner = choice === 'right' ? right : left;
		const loser = choice === 'right' ? left : right;

		const ok = await postVote({
			mode: 'pairwise',
			subject_type: currentPair?.subject_type ?? 'reference',
			scenario_id: currentPair?.scenario_id ?? 'pairwise',
			pair_id: currentPair?.pair_id ?? currentPair?.id ?? null,
			winner_id: winner.id,
			loser_id: loser.id,
			verdict: choice,
			reason_tags: selectedTags,
			comment: comment.trim(),
		});

		if (!ok) return;
		pairIdx += 1;
		showToast(choice === 'tie' ? 'Recorded tie' : `Picked ${winner.title}`);
	}

	async function voteSingle(verdict: 'reject' | 'approve' | 'super_like') {
		if (!currentSingle || submitting) return;
		const ok = await postVote({
			mode: 'single_swipe',
			subject_type: currentSingle.subject_type ?? 'reference',
			scenario_id: currentSingle.scenario_id ?? 'single',
			candidate_id: currentSingle.id,
			verdict,
			reason_tags: selectedTags,
			comment: comment.trim(),
		});

		if (!ok) return;
		singleIdx += 1;
		showToast(verdict === 'super_like' ? 'Super liked' : verdict === 'approve' ? 'Approved' : 'Rejected');
	}

	function onKeyDown(e: KeyboardEvent) {
		if (lightboxCard) {
			if (e.key === 'Escape') {
				e.preventDefault();
				lightboxCard = null;
			}
			return;
		}

		const target = e.target as HTMLElement | null;
		if (target?.closest('input, textarea, select, [contenteditable]') || e.metaKey || e.ctrlKey || e.altKey) return;

		if (mode === 'golden10' && kingCard && currentChallenger) {
			if (e.key === 'ArrowLeft') {
				e.preventDefault();
				void voteGolden('king');
			} else if (e.key === 'ArrowRight') {
				e.preventDefault();
				void voteGolden('challenger');
			} else if (e.key.toLowerCase() === 't') {
				e.preventDefault();
				void voteGolden('tie');
			} else if (e.key.toLowerCase() === 's') {
				e.preventDefault();
				void voteGolden('skip');
			}
		} else if (mode === 'pairwise' && pairSides.left && pairSides.right) {
			if (e.key === 'ArrowLeft') {
				e.preventDefault();
				void votePair('left');
			} else if (e.key === 'ArrowRight') {
				e.preventDefault();
				void votePair('right');
			} else if (e.key.toLowerCase() === 't') {
				e.preventDefault();
				void votePair('tie');
			} else if (e.key.toLowerCase() === 's') {
				e.preventDefault();
				void votePair('skip');
			}
		} else if (mode === 'single' && currentSingle) {
			if (e.key === 'ArrowLeft') {
				e.preventDefault();
				void voteSingle('reject');
			} else if (e.key === 'ArrowRight') {
				e.preventDefault();
				void voteSingle('approve');
			} else if (e.key.toLowerCase() === 's') {
				e.preventDefault();
				void voteSingle('super_like');
			}
		}
	}

	function mountLightbox(d: HTMLDialogElement) {
		if (!d.open) d.showModal();
		return {
			destroy() {
				if (d.open) d.close();
			},
		};
	}

	const goldenPct = $derived(gauntletTotal > 0 ? Math.min(100, Math.round((gauntletDone / gauntletTotal) * 100)) : 0);
	const tagList = $derived(Array.isArray(SORA_REJECTION_TAGS) ? SORA_REJECTION_TAGS : Object.keys(TAG_LABELS));
</script>

<svelte:window onkeydown={onKeyDown} />

<div class="flex flex-col gap-5">
	<!-- Mode Switcher & Status Row -->
	<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
		<div role="tablist" aria-label="Voting mode" class="inline-flex w-full rounded-sm border border-border-strong bg-surface p-0.5 sm:w-auto">
			{#each MODE_TABS as tab (tab.id)}
				{@const Icon = tab.icon}
				<button
					type="button"
					role="tab"
					aria-selected={mode === tab.id}
					onclick={() => switchMode(tab.id)}
					class={[
						'flex h-8 flex-1 items-center justify-center gap-1.5 rounded-xs px-3 text-caption font-medium whitespace-nowrap transition-colors sm:flex-none',
						mode === tab.id ? 'bg-surface-2 text-text ring-1 ring-border' : 'text-text-3 hover:text-text',
					]}
				>
					<Icon size={13} strokeWidth={1.75} />
					<span>{tab.label}</span>
				</button>
			{/each}
		</div>

		<div class="flex items-center justify-between gap-3 sm:justify-end">
			{#if toastMsg}
				<span role="status" class="inline-flex items-center gap-1.5 rounded-xs bg-accent-bg px-2 py-1 text-caption font-medium text-accent">
					<CircleCheck size={12} />
					{toastMsg}
				</span>
			{/if}
			<button
				type="button"
				disabled={loadingDeck}
				onclick={() => void loadDeck(mode, true)}
				class="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border-strong bg-surface px-2.5 text-caption font-medium text-text-2 transition-colors hover:bg-surface-2 hover:text-text disabled:opacity-50"
			>
				<RotateCcw size={12} />
				<span>Reset deck</span>
			</button>
		</div>
	</div>

	{#if errorMsg}
		<div role="alert" class="flex items-center gap-2 rounded-md border border-danger-border bg-danger-bg px-4 py-3 text-caption text-danger">
			<CircleAlert size={15} class="shrink-0" />
			<span>{errorMsg}</span>
		</div>
	{/if}

	{#if loadingDeck}
		<div class="flex flex-col items-center justify-center gap-3 rounded-md border border-border bg-surface py-24 text-text-2">
			<LoaderCircle size={22} class="animate-spin text-accent" />
			<p class="text-ui">Loading cards…</p>
		</div>
	{:else if mode === 'golden10'}
		{#if !kingCard && !currentChallenger}
			<div class="rounded-md border border-dashed border-border-strong bg-surface px-6 py-16 text-center">
				<Trophy size={24} class="mx-auto mb-2 text-text-3" />
				<p class="text-ui font-medium text-text">Golden 10 deck is not ready yet</p>
				<p class="mt-1 text-caption text-text-3">Push the latest tournament snapshot from your synced Mac to start the gauntlet.</p>
			</div>
		{:else if goldenDone && kingCard}
			<!-- Completion Screen -->
			{@const champSlug = cardSlug(kingCard)}
			{@const champImg = cardImage(kingCard)}
			<section class="flex flex-col gap-5 rounded-md border border-border-strong bg-surface p-5 md:p-7">
				<div class="flex flex-col gap-2 text-center">
					<div class="mx-auto flex size-10 items-center justify-center rounded-full bg-warning-bg text-warning">
						<Crown size={20} />
					</div>
					<h2 class="text-heading font-semibold text-text">Your Team Champion is crowned</h2>
					<p class="text-ui text-text-2">
						{kingCard.title} survived the Golden 10 Winner Stays On gauntlet ({gauntletDone}/{gauntletTotal} voted).
					</p>
				</div>

				<div class="mx-auto w-full max-w-2xl overflow-hidden rounded-md border border-border bg-bg">
					<div class="h-1.5 w-full bg-surface-2">
						<div class="h-full bg-accent transition-[width] duration-200" style="width: 100%;"></div>
					</div>
					{#if champImg}
						<img src={champImg} alt={kingCard.title} class="aspect-[16/10] w-full object-cover object-top" />
					{/if}
					<div class="flex flex-wrap items-center justify-between gap-2 p-4">
						<div>
							<p class="text-body font-semibold text-text">{kingCard.title}</p>
							<p class="font-mono text-label text-text-3">
								Seed #{kingCard.rank ?? 1} · {kingCard.vertical}
								{#if winStreak > 0} · {winStreak}× win streak{/if}
							</p>
						</div>
						{#if champSlug}
							<button
								type="button"
								onclick={() => oninspect(champSlug)}
								class="rounded-sm border border-border-strong bg-surface px-3 py-1.5 text-caption font-medium text-text hover:bg-surface-2"
							>
								Inspect tokens
							</button>
						{/if}
					</div>
				</div>

				<div class="mx-auto grid w-full max-w-md grid-cols-1 gap-2.5 sm:grid-cols-2">
					<button
						type="button"
						onclick={() => void loadDeck('golden10', true)}
						class="inline-flex h-10 items-center justify-center gap-1.5 rounded-sm border border-border-strong bg-bg px-4 text-caption font-medium text-text transition-colors hover:bg-surface-2"
					>
						<RotateCcw size={14} />
						Swipe again
					</button>
					<button
						type="button"
						onclick={onviewrankings}
						class="inline-flex h-10 items-center justify-center gap-1.5 rounded-sm bg-accent px-4 text-caption font-medium text-accent-ink transition-opacity hover:opacity-90"
					>
						<Trophy size={14} />
						View Team Rankings
					</button>
				</div>
			</section>
		{:else if kingCard && currentChallenger}
			<!-- Active Golden 10 King Banner -->
			<div class="flex flex-col gap-2.5 rounded-md border border-border bg-surface p-3.5 sm:flex-row sm:items-center sm:justify-between">
				<div class="flex min-w-0 items-center gap-2.5">
					<span class="flex size-8 shrink-0 items-center justify-center rounded-sm bg-warning-bg text-warning">
						<Crown size={16} />
					</span>
					<div class="min-w-0">
						<p class="flex flex-wrap items-center gap-1.5 text-ui font-semibold text-text">
							<span class="truncate">King: {kingCard.title}</span>
							<Pill tone="warn" label={`Seed #${kingCard.rank ?? 1}`} />
							{#if winStreak > 0}
								<Pill tone="go" label={`${winStreak}× streak`} />
							{/if}
						</p>
						<p class="font-mono text-micro text-text-3 tabular-nums">
							{gauntletDone}/{gauntletTotal} voted · {challengerQueue.length} challengers left
						</p>
					</div>
				</div>
				<div class="h-1.5 w-full overflow-hidden rounded-full bg-surface-2 sm:w-44">
					<div class="h-full rounded-full bg-accent transition-[width] duration-200" style="width: {goldenPct}%;"></div>
				</div>
			</div>

			<!-- King vs Challenger Cards -->
			<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
				{#each [
					{ role: 'King', card: kingCard, side: 'king' as const, badgeTone: 'warn' as const, hint: '←' },
					{ role: 'Challenger', card: currentChallenger, side: 'challenger' as const, badgeTone: 'info' as const, hint: '→' },
				] as item (item.side)}
					{@const img = cardImage(item.card)}
					{@const slug = cardSlug(item.card)}
					<article class="flex flex-col overflow-hidden rounded-md border border-border bg-surface transition-colors hover:border-border-strong">
						<div class="flex items-center justify-between gap-2 border-b border-border px-3.5 py-2.5">
							<div class="flex min-w-0 items-center gap-2">
								<Pill tone={item.badgeTone} label={item.role} />
								<span class="truncate text-ui font-semibold text-text">{item.card.title}</span>
							</div>
							<span class="shrink-0 font-mono text-micro text-text-3">#{item.card.rank ?? '—'}</span>
						</div>

						<div class="relative aspect-[16/10] w-full overflow-hidden bg-bg">
							{#if img}
								<button
									type="button"
									onclick={() => (lightboxCard = { title: item.card.title, url: img })}
									aria-label="Preview {item.card.title} full size"
									class="group relative block h-full w-full"
								>
									<img src={img} alt={item.card.title} class="h-full w-full object-cover object-top" />
									<span class="absolute right-2.5 bottom-2.5 inline-flex size-8 items-center justify-center rounded-sm bg-bg/85 text-text opacity-90 ring-1 ring-border transition-opacity group-hover:opacity-100">
										<ZoomIn size={14} />
									</span>
								</button>
							{/if}
						</div>

						<div class="flex items-center justify-between gap-2 border-t border-border px-3.5 py-2.5">
							<span class="truncate font-mono text-label text-text-3">{item.card.vertical} · {item.card.mode}</span>
							{#if slug}
								<button
									type="button"
									onclick={() => oninspect(slug)}
									class="shrink-0 text-caption font-medium text-accent hover:underline"
								>
									Inspect
								</button>
							{/if}
						</div>
					</article>
				{/each}
			</div>

			<!-- Optional Tags & Comment -->
			<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-3.5">
				<div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Optional rejection tags">
					<span class="mr-1 font-mono text-micro tracking-label text-text-3 uppercase">Why?</span>
					{#each tagList as tag (tag)}
						{@const active = selectedTags.includes(tag)}
						<button
							type="button"
							aria-pressed={active}
							onclick={() => toggleTag(tag)}
							class={[
								'rounded-xs border px-2 py-1 text-micro font-medium transition-colors',
								active
									? 'border-warning bg-warning-bg text-warning'
									: 'border-border bg-bg text-text-2 hover:border-border-strong hover:text-text',
							]}
						>
							{formatTag(tag)}
						</button>
					{/each}
				</div>
				<input
					type="text"
					bind:value={comment}
					placeholder="Optional note for the team (why you picked or rejected)…"
					aria-label="Optional vote comment"
					class="h-8.5 w-full rounded-sm border border-border-strong bg-bg px-3 text-caption text-text outline-none placeholder:text-text-3 focus:border-accent"
				/>
			</div>

			<!-- Mobile-Adaptive Action Footer -->
			<div class="flex flex-col gap-2 sm:flex-row">
				<div class="grid flex-1 grid-cols-2 gap-2">
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteGolden('king')}
						class="inline-flex h-11 items-center justify-center gap-2 rounded-sm bg-accent px-3 text-ui font-medium text-accent-ink transition-opacity hover:opacity-90 disabled:opacity-50"
					>
						<ArrowLeft size={15} />
						<span class="truncate">Keep King</span>
						<kbd class="hidden rounded-xs bg-bg/20 px-1 font-mono text-micro sm:inline">←</kbd>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteGolden('challenger')}
						class="inline-flex h-11 items-center justify-center gap-2 rounded-sm border border-border-strong bg-surface px-3 text-ui font-medium text-text transition-colors hover:bg-surface-2 disabled:opacity-50"
					>
						<span class="truncate">Crown Challenger</span>
						<ArrowRight size={15} />
						<kbd class="hidden rounded-xs border border-border px-1 font-mono text-micro text-text-3 sm:inline">→</kbd>
					</button>
				</div>
				<div class="grid grid-cols-2 gap-2 sm:w-48">
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteGolden('tie')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-border bg-surface px-3 text-caption font-medium text-text-2 transition-colors hover:bg-surface-2 hover:text-text disabled:opacity-50"
					>
						<Equal size={14} />
						<span>Tie</span>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteGolden('skip')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-border bg-surface px-3 text-caption font-medium text-text-2 transition-colors hover:bg-surface-2 hover:text-text disabled:opacity-50"
					>
						<SkipForward size={14} />
						<span>Skip</span>
					</button>
				</div>
			</div>
		{/if}
	{:else if mode === 'pairwise'}
		{#if !currentPair || !pairSides.left || !pairSides.right}
			<div class="flex flex-col items-center gap-3 rounded-md border border-dashed border-border-strong bg-surface px-6 py-16 text-center">
				<CircleCheck size={24} class="text-accent" />
				<p class="text-ui font-medium text-text">All caught up on pair comparisons</p>
				<button
					type="button"
					onclick={() => void loadDeck('pairwise', true)}
					class="inline-flex h-9 items-center gap-1.5 rounded-sm border border-border-strong bg-bg px-4 text-caption font-medium text-text hover:bg-surface-2"
				>
					<RotateCcw size={13} />
					Load fresh pairs
				</button>
			</div>
		{:else}
			<div class="flex items-center justify-between gap-2 font-mono text-label text-text-3 tabular-nums">
				<span>Pair {pairIdx + 1} / {activePairs.length}</span>
				<span class="hidden sm:inline">Keys: ← Left · → Right · T Tie · S Skip</span>
			</div>

			<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
				{#each [
					{ label: 'Option A', card: pairSides.left, side: 'left' as const },
					{ label: 'Option B', card: pairSides.right, side: 'right' as const },
				] as item (item.side)}
					{@const img = cardImage(item.card)}
					{@const slug = cardSlug(item.card)}
					<article class="flex flex-col overflow-hidden rounded-md border border-border bg-surface transition-colors hover:border-border-strong">
						<div class="flex items-center justify-between gap-2 border-b border-border px-3.5 py-2.5">
							<div class="flex min-w-0 items-center gap-2">
								<Pill tone="info" label={item.label} />
								<span class="truncate text-ui font-semibold text-text">{item.card.title}</span>
							</div>
							{#if slug}
								<button type="button" onclick={() => oninspect(slug)} class="text-caption font-medium text-accent hover:underline">
									Inspect
								</button>
							{/if}
						</div>
						<div class="relative aspect-[16/10] w-full overflow-hidden bg-bg">
							{#if img}
								<button
									type="button"
									onclick={() => (lightboxCard = { title: item.card.title, url: img })}
									aria-label="Preview {item.card.title} full size"
									class="group relative block h-full w-full"
								>
									<img src={img} alt={item.card.title} class="h-full w-full object-cover object-top" />
									<span class="absolute right-2.5 bottom-2.5 inline-flex size-8 items-center justify-center rounded-sm bg-bg/85 text-text ring-1 ring-border">
										<ZoomIn size={14} />
									</span>
								</button>
							{/if}
						</div>
						<div class="border-t border-border px-3.5 py-2 font-mono text-label text-text-3">
							{item.card.vertical} · {item.card.mode}
						</div>
					</article>
				{/each}
			</div>

			<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-3.5">
				<div class="flex flex-wrap items-center gap-1.5">
					<span class="mr-1 font-mono text-micro tracking-label text-text-3 uppercase">Why?</span>
					{#each tagList as tag (tag)}
						{@const active = selectedTags.includes(tag)}
						<button
							type="button"
							aria-pressed={active}
							onclick={() => toggleTag(tag)}
							class={[
								'rounded-xs border px-2 py-1 text-micro font-medium transition-colors',
								active ? 'border-warning bg-warning-bg text-warning' : 'border-border bg-bg text-text-2 hover:text-text',
							]}
						>
							{formatTag(tag)}
						</button>
					{/each}
				</div>
				<input
					type="text"
					bind:value={comment}
					placeholder="Optional note…"
					aria-label="Optional vote comment"
					class="h-8.5 w-full rounded-sm border border-border-strong bg-bg px-3 text-caption text-text outline-none placeholder:text-text-3 focus:border-accent"
				/>
			</div>

			<div class="flex flex-col gap-2 sm:flex-row">
				<div class="grid flex-1 grid-cols-2 gap-2">
					<button
						type="button"
						disabled={submitting}
						onclick={() => void votePair('left')}
						class="inline-flex h-11 items-center justify-center gap-2 rounded-sm bg-accent px-3 text-ui font-medium text-accent-ink hover:opacity-90 disabled:opacity-50"
					>
						<ArrowLeft size={15} />
						<span>Pick A</span>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void votePair('right')}
						class="inline-flex h-11 items-center justify-center gap-2 rounded-sm border border-border-strong bg-surface px-3 text-ui font-medium text-text hover:bg-surface-2 disabled:opacity-50"
					>
						<span>Pick B</span>
						<ArrowRight size={15} />
					</button>
				</div>
				<div class="grid grid-cols-2 gap-2 sm:w-48">
					<button
						type="button"
						disabled={submitting}
						onclick={() => void votePair('tie')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-border bg-surface px-3 text-caption font-medium text-text-2 hover:bg-surface-2 hover:text-text"
					>
						<Equal size={14} />
						<span>Tie</span>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void votePair('skip')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-border bg-surface px-3 text-caption font-medium text-text-2 hover:bg-surface-2 hover:text-text"
					>
						<SkipForward size={14} />
						<span>Skip</span>
					</button>
				</div>
			</div>
		{/if}
	{:else if mode === 'single'}
		{#if !currentSingle}
			<div class="flex flex-col items-center gap-3 rounded-md border border-dashed border-border-strong bg-surface px-6 py-16 text-center">
				<Flame size={24} class="text-accent" />
				<p class="text-ui font-medium text-text">You rated every card in this deck</p>
				<button
					type="button"
					onclick={() => void loadDeck('single', true)}
					class="inline-flex h-9 items-center gap-1.5 rounded-sm border border-border-strong bg-bg px-4 text-caption font-medium text-text hover:bg-surface-2"
				>
					<RotateCcw size={13} />
					Rate again
				</button>
			</div>
		{:else}
			{@const sImg = cardImage(currentSingle)}
			{@const sSlug = cardSlug(currentSingle)}
			<div class="mx-auto flex w-full max-w-2xl flex-col gap-4">
				<div class="flex items-center justify-between font-mono text-label text-text-3 tabular-nums">
					<span>Card {singleIdx + 1} / {activeCards.length}</span>
					<span class="hidden sm:inline">Keys: ← Reject · → Approve · S Super like</span>
				</div>

				<article class="overflow-hidden rounded-md border border-border bg-surface">
					<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
						<div class="min-w-0">
							<h3 class="truncate text-body font-semibold text-text">{currentSingle.title}</h3>
							<p class="font-mono text-micro text-text-3">{currentSingle.vertical} · {currentSingle.mode}</p>
						</div>
						{#if sSlug}
							<button type="button" onclick={() => oninspect(sSlug)} class="shrink-0 text-caption font-medium text-accent hover:underline">
								Inspect
							</button>
						{/if}
					</div>
					<div class="relative aspect-[16/10] w-full overflow-hidden bg-bg">
						{#if sImg}
							<button
								type="button"
								onclick={() => (lightboxCard = { title: currentSingle.title, url: sImg })}
								aria-label="Preview {currentSingle.title} full size"
								class="group relative block h-full w-full"
							>
								<img src={sImg} alt={currentSingle.title} class="h-full w-full object-cover object-top" />
								<span class="absolute right-3 bottom-3 inline-flex size-8 items-center justify-center rounded-sm bg-bg/85 text-text ring-1 ring-border">
									<ZoomIn size={14} />
								</span>
							</button>
						{/if}
					</div>
				</article>

				<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-3.5">
					<div class="flex flex-wrap items-center gap-1.5">
						<span class="mr-1 font-mono text-micro tracking-label text-text-3 uppercase">Tags</span>
						{#each tagList as tag (tag)}
							{@const active = selectedTags.includes(tag)}
							<button
								type="button"
								aria-pressed={active}
								onclick={() => toggleTag(tag)}
								class={[
									'rounded-xs border px-2 py-1 text-micro font-medium transition-colors',
									active ? 'border-warning bg-warning-bg text-warning' : 'border-border bg-bg text-text-2 hover:text-text',
								]}
							>
								{formatTag(tag)}
							</button>
						{/each}
					</div>
					<input
						type="text"
						bind:value={comment}
						placeholder="Optional note…"
						aria-label="Optional vote comment"
						class="h-8.5 w-full rounded-sm border border-border-strong bg-bg px-3 text-caption text-text outline-none placeholder:text-text-3 focus:border-accent"
					/>
				</div>

				<div class="grid grid-cols-3 gap-2">
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteSingle('reject')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-danger-border bg-danger-bg px-3 text-caption font-medium text-danger transition-opacity hover:opacity-90 disabled:opacity-50"
					>
						<ThumbsDown size={15} />
						<span>Reject</span>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteSingle('approve')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm bg-accent px-3 text-caption font-medium text-accent-ink transition-opacity hover:opacity-90 disabled:opacity-50"
					>
						<ThumbsUp size={15} />
						<span>Approve</span>
					</button>
					<button
						type="button"
						disabled={submitting}
						onclick={() => void voteSingle('super_like')}
						class="inline-flex h-11 items-center justify-center gap-1.5 rounded-sm border border-warning bg-warning-bg px-3 text-caption font-medium text-warning transition-opacity hover:opacity-90 disabled:opacity-50"
					>
						<Heart size={15} />
						<span>Super like</span>
					</button>
				</div>
			</div>
		{/if}
	{/if}
</div>

<!-- Full-Size Image Lightbox -->
{#if lightboxCard}
	<dialog
		use:mountLightbox
		aria-label="Full-size preview of {lightboxCard.title}"
		onclose={() => (lightboxCard = null)}
		onclick={(e) => {
			if (e.target === e.currentTarget) lightboxCard = null;
		}}
		class="m-auto max-h-[92vh] w-[min(1200px,calc(100vw-1rem))] overflow-hidden rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/80"
	>
		<div class="flex items-center justify-between border-b border-border px-4 py-2.5">
			<p class="truncate text-ui font-medium text-text">{lightboxCard.title}</p>
			<button
				type="button"
				onclick={() => (lightboxCard = null)}
				aria-label="Close preview"
				class="inline-flex size-8 items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text"
			>
				<X size={16} />
			</button>
		</div>
		<div class="max-h-[calc(92vh-48px)] overflow-auto bg-bg p-2">
			<img src={lightboxCard.url} alt={lightboxCard.title} class="mx-auto max-w-full rounded-xs" />
		</div>
	</dialog>
{/if}
