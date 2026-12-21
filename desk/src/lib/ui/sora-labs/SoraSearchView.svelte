<script lang="ts">
	import {
		Check,
		Compass,
		Copy,
		Crown,
		Eye,
		Globe,
		LoaderCircle,
		Moon,
		RefreshCw,
		Search,
		Sparkles,
		Sun,
		X,
	} from '@lucide/svelte';
	import Pill, { type Tone } from '$lib/ui/Pill.svelte';

	type MatchTier = 'strong' | 'good' | 'related' | 'discovery';

	export type SoraSearchResult = {
		slug: string;
		brand_name: string;
		title: string;
		source_url: string | null;
		mode: string;
		vertical: string;
		style_primary: string | null;
		display_font: string | null;
		body_font: string | null;
		mono_font: string | null;
		palette_5: string[];
		why_it_matches: string;
		match_tier: MatchTier;
		score: number;
		glicko_mu: number | null;
		is_golden: boolean;
		similar_slugs: string[];
		hero_image_url: string | null;
		schema_version: string | number | null;
		llm_enriched: boolean;
	};

	type SoraSearchResponse = {
		query: string;
		total_indexed: number;
		matched_count: number;
		results: SoraSearchResult[];
		discovery: SoraSearchResult | null;
		groups: {
			strong: SoraSearchResult[];
			good: SoraSearchResult[];
			related: SoraSearchResult[];
			discovery: SoraSearchResult[];
		};
	};

	let {
		oninspect,
	}: {
		oninspect: (slug: string) => void;
	} = $props();

	const STARTER_PROMPTS = [
		'Dark developer GPU cloud',
		'Fun AI agents',
		'Warm editorial serif',
		'Quiet fintech dashboard',
	];

	const MODE_OPTIONS: { id: 'any' | 'dark' | 'light'; label: string }[] = [
		{ id: 'any', label: 'Any' },
		{ id: 'dark', label: 'Dark' },
		{ id: 'light', label: 'Light' },
	];

	const TIER_META: Record<MatchTier, { label: string; tone: Tone; description: string }> = {
		strong: { label: 'Strong', tone: 'go', description: 'Closest match across mood, type, and surface craft.' },
		good: { label: 'Good', tone: 'info', description: 'Aligned visual direction with useful token overlap.' },
		related: { label: 'Related', tone: 'warn', description: 'Adjacent palette, layout, or vertical cues.' },
		discovery: { label: 'Discovery', tone: 'muted', description: 'Unexpected pairing worth keeping in the moodboard.' },
	};

	const TIER_ORDER: MatchTier[] = ['strong', 'good', 'related', 'discovery'];

	let prompt = $state('');
	let mode = $state<'any' | 'dark' | 'light'>('any');
	let similarTo = $state<{ slug: string; label: string } | null>(null);
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);
	let hasSearched = $state(false);
	let response = $state<SoraSearchResponse | null>(null);
	let copiedSlug = $state<string | null>(null);
	let failedImages = $state<Record<string, boolean>>({});
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	function normalizeTier(raw: unknown): MatchTier {
		if (raw === 'strong' || raw === 'good' || raw === 'related' || raw === 'discovery') {
			return raw;
		}
		return 'related';
	}

	function normalizeResult(item: Record<string, unknown>): SoraSearchResult {
		const slug = typeof item.slug === 'string' ? item.slug : '';
		const brandName =
			(typeof item.brand_name === 'string' && item.brand_name.trim()) ||
			(typeof item.title === 'string' && item.title.trim()) ||
			slug;
		const title = (typeof item.title === 'string' && item.title.trim()) || brandName;
		const palette = Array.isArray(item.palette_5)
			? item.palette_5.filter((c): c is string => typeof c === 'string' && c.trim().length > 0).slice(0, 5)
			: [];
		const similar = Array.isArray(item.similar_slugs)
			? item.similar_slugs.filter((s): s is string => typeof s === 'string' && s.trim().length > 0)
			: [];
		return {
			slug,
			brand_name: brandName,
			title,
			source_url: typeof item.source_url === 'string' ? item.source_url : null,
			mode: typeof item.mode === 'string' && item.mode.trim() ? item.mode.trim() : 'dark',
			vertical: typeof item.vertical === 'string' && item.vertical.trim() ? item.vertical.trim() : 'general',
			style_primary: typeof item.style_primary === 'string' && item.style_primary.trim() ? item.style_primary.trim() : null,
			display_font: typeof item.display_font === 'string' && item.display_font.trim() ? item.display_font.trim() : null,
			body_font: typeof item.body_font === 'string' && item.body_font.trim() ? item.body_font.trim() : null,
			mono_font: typeof item.mono_font === 'string' && item.mono_font.trim() ? item.mono_font.trim() : null,
			palette_5: palette,
			why_it_matches: typeof item.why_it_matches === 'string' ? item.why_it_matches.trim() : '',
			match_tier: normalizeTier(item.match_tier),
			score: Number.isFinite(Number(item.score)) ? Number(item.score) : 0,
			glicko_mu: item.glicko_mu !== null && item.glicko_mu !== undefined && Number.isFinite(Number(item.glicko_mu)) ? Number(item.glicko_mu) : null,
			is_golden: Boolean(item.is_golden),
			similar_slugs: similar,
			hero_image_url: typeof item.hero_image_url === 'string' && item.hero_image_url.trim() ? item.hero_image_url.trim() : null,
			schema_version: typeof item.schema_version === 'string' || typeof item.schema_version === 'number' ? item.schema_version : null,
			llm_enriched: Boolean(item.llm_enriched),
		};
	}

	function normalizeResponse(raw: Record<string, unknown>, fallbackQuery: string): SoraSearchResponse {
		const results = Array.isArray(raw.results)
			? raw.results.filter((r): r is Record<string, unknown> => Boolean(r) && typeof r === 'object').map(normalizeResult)
			: [];
		const discovery = raw.discovery && typeof raw.discovery === 'object'
			? normalizeResult(raw.discovery as Record<string, unknown>)
			: null;

		const rawGroups = raw.groups && typeof raw.groups === 'object' ? (raw.groups as Record<string, unknown>) : null;
		const mapGroup = (key: MatchTier): SoraSearchResult[] => {
			if (rawGroups && Array.isArray(rawGroups[key])) {
				return (rawGroups[key] as unknown[])
					.filter((r): r is Record<string, unknown> => Boolean(r) && typeof r === 'object')
					.map(normalizeResult);
			}
			return results.filter((r) => r.match_tier === key);
		};

		const groups = {
			strong: mapGroup('strong'),
			good: mapGroup('good'),
			related: mapGroup('related'),
			discovery: mapGroup('discovery'),
		};

		if (discovery && !groups.discovery.some((item) => item.slug === discovery.slug)) {
			groups.discovery = [discovery, ...groups.discovery];
		}

		return {
			query: typeof raw.query === 'string' ? raw.query : fallbackQuery,
			total_indexed: Number.isFinite(Number(raw.total_indexed)) ? Number(raw.total_indexed) : results.length,
			matched_count: Number.isFinite(Number(raw.matched_count)) ? Number(raw.matched_count) : results.length,
			results,
			discovery,
			groups,
		};
	}

	async function runSearch(options?: { query?: string; similar?: { slug: string; label: string } | null; nextMode?: 'any' | 'dark' | 'light' }) {
		const nextQuery = options?.query !== undefined ? options.query : prompt;
		const nextSimilar = options?.similar !== undefined ? options.similar : similarTo;
		const nextMode = options?.nextMode !== undefined ? options.nextMode : mode;

		const trimmed = nextQuery.trim();
		if (!trimmed && !nextSimilar && nextMode === 'any') {
			return;
		}

		prompt = nextQuery;
		similarTo = nextSimilar;
		mode = nextMode;
		loading = true;
		errorMsg = null;
		hasSearched = true;

		try {
			const payload: Record<string, unknown> = {
				prompt: trimmed,
				limit: 12,
			};
			if (nextMode !== 'any') payload.mode = nextMode;
			if (nextSimilar) payload.similar_to = nextSimilar.slug;

			const res = await fetch('/api/sora-labs/search', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(payload),
			});
			if (!res.ok) {
				errorMsg = 'Could not search the moodboard right now. Try again in a moment.';
				return;
			}
			const data = (await res.json()) as Record<string, unknown>;
			response = normalizeResponse(data, trimmed);
		} catch {
			errorMsg = 'Could not reach the server. Check your connection and try again.';
		} finally {
			loading = false;
		}
	}

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		void runSearch();
	}

	function handleStarterClick(starter: string) {
		void runSearch({ query: starter, similar: null });
	}

	function handleModeChange(next: 'any' | 'dark' | 'light') {
		mode = next;
		if (hasSearched || prompt.trim() || similarTo) {
			void runSearch({ nextMode: next });
		}
	}

	function handleFindSimilar(item: SoraSearchResult) {
		void runSearch({ similar: { slug: item.slug, label: item.brand_name || item.title } });
	}

	function clearSimilar() {
		similarTo = null;
		if (prompt.trim() || mode !== 'any') {
			void runSearch({ similar: null });
		} else {
			response = null;
			hasSearched = false;
			errorMsg = null;
		}
	}

	function clearAll() {
		prompt = '';
		mode = 'any';
		similarTo = null;
		response = null;
		errorMsg = null;
		hasSearched = false;
	}

	function safeHeroUrl(item: SoraSearchResult): string | null {
		if (failedImages[item.slug]) return null;
		if (item.hero_image_url) return item.hero_image_url;
		if (item.slug) return `/api/sora-labs/media/${encodeURIComponent(item.slug)}`;
		return null;
	}

	function markImageFailed(slug: string) {
		failedImages = { ...failedImages, [slug]: true };
	}

	function sanitizeSwatch(hex: string): string {
		const clean = hex.trim();
		if (/^#[0-9a-fA-F]{3,8}$/.test(clean)) return clean;
		if (/^(rgb|hsl|oklch|oklab)a?\([^;{}]+\)$/i.test(clean)) return clean;
		return 'transparent';
	}

	async function copyBundle(item: SoraSearchResult) {
		const bundle = {
			reference: item.slug,
			brand_name: item.brand_name,
			source_url: item.source_url,
			mode: item.mode,
			vertical: item.vertical,
			style_primary: item.style_primary,
			typography: {
				display_font: item.display_font,
				body_font: item.body_font,
				mono_font: item.mono_font,
			},
			palette_5: item.palette_5,
			sora_prompt: [
				`Use ${item.brand_name} as a structural and tonal reference (${item.mode} mode${item.style_primary ? `, ${item.style_primary}` : ''}).`,
				item.display_font ? `Typography: pair ${item.display_font} display with ${item.body_font || item.display_font} body${item.mono_font ? ` and ${item.mono_font} mono` : ''}.` : '',
				item.palette_5.length > 0 ? `Palette tokens: ${item.palette_5.join(', ')}.` : '',
				item.why_it_matches ? `Focus: ${item.why_it_matches}` : '',
			]
				.filter(Boolean)
				.join(' '),
		};
		try {
			await navigator.clipboard.writeText(JSON.stringify(bundle, null, 2));
			copiedSlug = item.slug;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				if (copiedSlug === item.slug) copiedSlug = null;
			}, 1800);
		} catch {
			errorMsg = 'Clipboard access was blocked by the browser. Copy manually from the inspector.';
		}
	}

	const groupedSections = $derived.by(() => {
		if (!response) return [];
		return TIER_ORDER.map((tier) => ({
			tier,
			meta: TIER_META[tier],
			items: response!.groups[tier] ?? [],
		})).filter((section) => section.items.length > 0);
	});

	const totalRendered = $derived(
		groupedSections.reduce((sum, section) => sum + section.items.length, 0),
	);
</script>

<div class="flex flex-col gap-5">
	<!-- Prompt Search Surface -->
	<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-3.5 sm:p-4" aria-label="Moodboard prompt search">
		<form onsubmit={handleSubmit} class="flex flex-col gap-2.5 sm:flex-row sm:items-center">
			<div class="relative min-w-0 flex-1">
				<Search
					size={15}
					strokeWidth={1.75}
					class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-text-3"
				/>
				<input
					type="search"
					bind:value={prompt}
					placeholder="Describe the vibe, product, or style..."
					aria-label="Describe the vibe, product, or style"
					class="h-10 w-full rounded-sm border border-border-strong bg-bg pr-9 pl-9.5 text-ui text-text outline-none placeholder:text-text-3 focus:border-accent"
				/>
				{#if prompt}
					<button
						type="button"
						onclick={() => (prompt = '')}
						aria-label="Clear prompt"
						class="absolute top-1/2 right-2.5 -translate-y-1/2 rounded-xs p-0.5 text-text-3 transition-colors hover:bg-surface-2 hover:text-text"
					>
						<X size={14} />
					</button>
				{/if}
			</div>

			<button
				type="submit"
				disabled={loading || (!prompt.trim() && !similarTo && mode === 'any')}
				class="inline-flex h-10 w-full shrink-0 items-center justify-center gap-1.5 rounded-sm bg-accent px-4 text-caption font-semibold text-accent-ink transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50 sm:w-auto"
			>
				{#if loading}
					<LoaderCircle size={14} class="animate-spin" />
					<span>Searching</span>
				{:else}
					<Sparkles size={14} strokeWidth={1.75} />
					<span>Search</span>
				{/if}
			</button>
		</form>

		<div class="flex flex-col gap-2.5 lg:flex-row lg:items-center lg:justify-between">
			<!-- Mode Pills -->
			<div role="group" aria-label="Appearance mode" class="inline-flex w-fit shrink-0 items-center rounded-sm border border-border-strong bg-bg p-0.5">
				{#each MODE_OPTIONS as opt (opt.id)}
					<button
						type="button"
						aria-pressed={mode === opt.id}
						onclick={() => handleModeChange(opt.id)}
						class={[
							'inline-flex h-7 items-center gap-1 rounded-xs px-2.5 text-caption font-medium transition-colors',
							mode === opt.id ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text',
						]}
					>
						{#if opt.id === 'dark'}
							<Moon size={12} strokeWidth={1.75} />
						{:else if opt.id === 'light'}
							<Sun size={12} strokeWidth={1.75} />
						{/if}
						<span>{opt.label}</span>
					</button>
				{/each}
			</div>

			<!-- Starter Prompt Chips -->
			<div class="flex flex-wrap items-center gap-1.5">
				{#each STARTER_PROMPTS as starter (starter)}
					<button
						type="button"
						onclick={() => handleStarterClick(starter)}
						class="inline-flex h-7 items-center rounded-full border border-border bg-bg px-2.5 text-label text-text-2 transition-colors hover:border-border-strong hover:bg-surface-2 hover:text-text"
					>
						{starter}
					</button>
				{/each}
			</div>
		</div>

		{#if similarTo || (response && hasSearched)}
			<div class="flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5">
				<div class="flex flex-wrap items-center gap-2">
					{#if similarTo}
						<span class="inline-flex h-6.5 items-center gap-1.5 rounded-full border border-accent bg-accent-bg px-2.5 text-label font-medium text-accent">
							<Compass size={12} strokeWidth={1.75} />
							<span class="truncate max-w-[180px]">Similar to {similarTo.label}</span>
							<button
								type="button"
								onclick={clearSimilar}
								aria-label="Clear similar reference"
								class="rounded-full p-0.5 text-accent transition-opacity hover:opacity-75"
							>
								<X size={11} />
							</button>
						</span>
					{/if}
					{#if hasSearched && (prompt.trim() || similarTo || mode !== 'any')}
						<button
							type="button"
							onclick={clearAll}
							class="text-label text-text-3 underline-offset-2 transition-colors hover:text-text hover:underline"
						>
							Clear search
						</button>
					{/if}
				</div>
				{#if response}
					<span class="font-mono text-label text-text-3 tabular-nums">
						{totalRendered} shown · {response.matched_count} direct · {response.total_indexed} indexed
					</span>
				{/if}
			</div>
		{/if}
	</section>

	{#if errorMsg}
		<div role="alert" class="flex flex-col gap-3 rounded-md border border-danger-border bg-danger-bg px-4 py-3 sm:flex-row sm:items-center sm:justify-between">
			<p class="text-caption text-danger">{errorMsg}</p>
			<button
				type="button"
				onclick={() => void runSearch()}
				class="inline-flex h-8 w-full shrink-0 items-center justify-center gap-1.5 rounded-sm border border-danger-border bg-surface px-3 text-caption font-medium text-text transition-colors hover:bg-surface-2 sm:w-auto"
			>
				<RefreshCw size={13} />
				<span>Retry</span>
			</button>
		</div>
	{/if}

	{#if loading}
		<div class="grid gap-3.5 sm:grid-cols-2 lg:grid-cols-3" aria-label="Searching moodboard">
			{#each Array(6) as _, i (i)}
				<div class="flex flex-col overflow-hidden rounded-md border border-border bg-surface">
					<div class="aspect-[16/10] w-full animate-pulse bg-surface-2"></div>
					<div class="flex flex-col gap-2.5 p-3.5">
						<div class="flex items-center justify-between gap-2">
							<div class="h-4 w-1/2 animate-pulse rounded-xs bg-surface-2"></div>
							<div class="h-4 w-14 animate-pulse rounded-xs bg-surface-2"></div>
						</div>
						<div class="flex gap-1.5">
							{#each Array(5) as __, d (d)}
								<div class="size-4 animate-pulse rounded-full bg-surface-2"></div>
							{/each}
						</div>
						<div class="h-3 w-full animate-pulse rounded-xs bg-surface-2"></div>
						<div class="h-8 w-full animate-pulse rounded-sm bg-surface-2"></div>
					</div>
				</div>
			{/each}
		</div>
	{:else if !hasSearched}
		<section class="flex flex-col items-center justify-center gap-4 rounded-md border border-dashed border-border-strong bg-surface px-5 py-14 text-center">
			<span class="flex size-10 items-center justify-center rounded-md bg-surface-2 text-accent">
				<Sparkles size={19} strokeWidth={1.75} />
			</span>
			<div class="max-w-md space-y-1.5">
				<h2 class="text-body font-semibold text-text">Search by vibe, palette, or craft</h2>
				<p class="text-ui text-text-2">
					Describe the product mood you want to explore or pick a starter prompt above. Results are ranked into Strong, Good, Related, and Discovery tiers.
				</p>
			</div>
		</section>
	{:else if totalRendered === 0}
		<section class="flex flex-col items-center justify-center gap-3 rounded-md border border-dashed border-border-strong bg-surface px-5 py-14 text-center">
			<span class="flex size-10 items-center justify-center rounded-md bg-surface-2 text-text-3">
				<Globe size={18} strokeWidth={1.75} />
			</span>
			<div class="max-w-sm space-y-1">
				<h2 class="text-ui font-semibold text-text">No moodboard matches found</h2>
				<p class="text-caption text-text-3">
					Try a broader mood description, switch mode back to Any, or start from one of the starter prompts.
				</p>
			</div>
			<button
				type="button"
				onclick={clearAll}
				class="inline-flex h-8.5 items-center rounded-sm border border-border-strong bg-bg px-3.5 text-caption font-medium text-text transition-colors hover:bg-surface-2"
			>
				Reset search
			</button>
		</section>
	{:else}
		<div class="flex flex-col gap-7">
			{#each groupedSections as section (section.tier)}
				<section class="flex flex-col gap-3" aria-label="{section.meta.label} matches">
					<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-2">
						<div class="flex items-center gap-2">
							<Pill tone={section.meta.tone} label={section.meta.label} />
							<span class="text-caption text-text-2">{section.meta.description}</span>
						</div>
						<span class="font-mono text-label text-text-3 tabular-nums">
							{section.items.length} {section.items.length === 1 ? 'site' : 'sites'}
						</span>
					</div>

					<div class="grid gap-3.5 sm:grid-cols-2 lg:grid-cols-3">
						{#each section.items as item (`${section.tier}-${item.slug}`)}
							{@const hero = safeHeroUrl(item)}
							{@const isCopied = copiedSlug === item.slug}
							<article class="flex h-full flex-col overflow-hidden rounded-md border border-border bg-surface transition-colors hover:border-border-strong">
								<button
									type="button"
									onclick={() => oninspect(item.slug)}
									class="group relative block aspect-[16/10] w-full overflow-hidden bg-bg text-left"
								>
									{#if hero}
										<img
											src={hero}
											alt="{item.brand_name} preview"
											loading="lazy"
											decoding="async"
											onerror={() => markImageFailed(item.slug)}
											class="h-full w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.03]"
										/>
									{:else}
										<div class="flex h-full w-full flex-col items-center justify-center gap-1.5 text-text-3">
											<Globe size={22} strokeWidth={1.5} />
											<span class="font-mono text-micro">No capture</span>
										</div>
									{/if}

									<div class="absolute top-2 left-2 flex flex-wrap items-center gap-1.5">
										<Pill tone={section.meta.tone} label={section.meta.label} />
										<Pill tone={item.mode === 'light' ? 'info' : 'muted'} label={item.mode} />
									</div>

									{#if item.is_golden}
										<span
											title="Golden 10 reference"
											class="absolute top-2 right-2 inline-flex h-5 items-center gap-1 rounded-xs bg-warning-bg px-1.5 font-mono text-label text-warning ring-1 ring-border"
										>
											<Crown size={11} strokeWidth={1.75} />
											<span>G10</span>
										</span>
									{/if}
								</button>

								<div class="flex flex-1 flex-col gap-2.5 p-3.5">
									<div class="min-w-0">
										<div class="flex items-start justify-between gap-2">
											<h3 class="truncate text-ui font-semibold text-text">{item.brand_name}</h3>
											{#if item.display_font}
												<span class="shrink-0 rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-micro text-text-2">
													{item.display_font}
												</span>
											{/if}
										</div>
										<p class="mt-0.5 truncate font-mono text-micro text-text-3">
											{item.vertical}{item.style_primary ? ` · ${item.style_primary}` : ''}
										</p>
									</div>

									{#if item.palette_5.length > 0}
										<div class="flex items-center gap-1.5" aria-label="Color palette">
											{#each item.palette_5 as swatch, idx (`${item.slug}-${swatch}-${idx}`)}
												<span
													class="size-4 shrink-0 rounded-full border border-border-strong"
													style="background-color: {sanitizeSwatch(swatch)};"
													title={swatch}
												></span>
											{/each}
										</div>
									{/if}

									{#if item.why_it_matches}
										<p class="line-clamp-2 text-caption leading-snug text-text-2">{item.why_it_matches}</p>
									{/if}

									<div class="mt-auto grid grid-cols-3 gap-1.5 border-t border-border pt-2.5">
										<button
											type="button"
											onclick={() => oninspect(item.slug)}
											class="inline-flex h-8 items-center justify-center gap-1 rounded-sm border border-border-strong bg-bg px-2 text-label font-medium text-text transition-colors hover:bg-surface-2"
										>
											<Eye size={12} strokeWidth={1.75} />
											<span class="truncate">Inspect</span>
										</button>
										<button
											type="button"
											onclick={() => handleFindSimilar(item)}
											class="inline-flex h-8 items-center justify-center gap-1 rounded-sm border border-border bg-bg px-2 text-label font-medium text-text-2 transition-colors hover:border-border-strong hover:bg-surface-2 hover:text-text"
										>
											<Compass size={12} strokeWidth={1.75} />
											<span class="truncate">Similar</span>
										</button>
										<button
											type="button"
											onclick={() => void copyBundle(item)}
											class={[
												'inline-flex h-8 items-center justify-center gap-1 rounded-sm border px-2 text-label font-medium transition-colors',
												isCopied
													? 'border-accent bg-accent-bg text-accent'
													: 'border-border bg-bg text-text-2 hover:border-border-strong hover:bg-surface-2 hover:text-text',
											]}
										>
											{#if isCopied}
												<Check size={12} strokeWidth={2} />
												<span class="truncate">Copied</span>
											{:else}
												<Copy size={12} strokeWidth={1.75} />
												<span class="truncate">Bundle</span>
											{/if}
										</button>
									</div>
								</div>
							</article>
						{/each}
					</div>
				</section>
			{/each}
		</div>
	{/if}
</div>
