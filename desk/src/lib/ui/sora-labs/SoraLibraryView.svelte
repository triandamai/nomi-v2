<script lang="ts">
	import { ChevronDown, Crown, Search, Sun, Moon, X } from '@lucide/svelte';
	import type { SoraReferenceSummary } from '$lib/domain/sora-labs';
	import Pill from '$lib/ui/Pill.svelte';

	let {
		initialReferences,
		initialTotal,
		verticals,
		oninspect,
	}: {
		initialReferences: SoraReferenceSummary[];
		initialTotal: number;
		verticals: string[];
		oninspect: (slug: string) => void;
	} = $props();

	const PAGE_SIZE = 48;

	let q = $state('');
	let mode = $state<'all' | 'light' | 'dark'>('all');
	let vertical = $state('');
	let goldenOnly = $state(false);

	let items = $state<SoraReferenceSummary[]>([]);
	let total = $state(0);
	let visibleCount = $state(PAGE_SIZE);
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);
	let initialized = $state(false);
	let debounceTimer: ReturnType<typeof setTimeout> | undefined;

	$effect(() => {
		if (!initialized) {
			items = initialReferences;
			total = initialTotal;
			initialized = true;
		}
	});

	function buildQuery(): string {
		const params = new URLSearchParams();
		if (q.trim()) params.set('q', q.trim());
		if (mode !== 'all') params.set('mode', mode);
		if (vertical) params.set('vertical', vertical);
		if (goldenOnly) params.set('golden', '1');
		return params.toString();
	}

	async function fetchReferences() {
		loading = true;
		errorMsg = null;

		try {
			const qs = buildQuery();
			const res = await fetch(`/api/sora-labs/references${qs ? `?${qs}` : ''}`);
			if (!res.ok) {
				errorMsg = 'Could not load the reference library. Try again.';
				return;
			}
			const data = await res.json();
			const nextRows: SoraReferenceSummary[] = Array.isArray(data.references) ? data.references : [];
			total = Number.isFinite(Number(data.total)) ? Number(data.total) : nextRows.length;
			items = nextRows;
			visibleCount = PAGE_SIZE;
		} catch {
			errorMsg = 'Could not reach the server. Check your connection and try again.';
		} finally {
			loading = false;
		}
	}

	function scheduleFilterFetch() {
		clearTimeout(debounceTimer);
		debounceTimer = setTimeout(() => {
			void fetchReferences();
		}, 180);
	}

	function clearFilters() {
		q = '';
		mode = 'all';
		vertical = '';
		goldenOnly = false;
		void fetchReferences();
	}

	const hasActiveFilters = $derived(Boolean(q.trim() || mode !== 'all' || vertical || goldenOnly));
	const visibleItems = $derived(items.slice(0, visibleCount));
	const hasMore = $derived(visibleItems.length < items.length);

	function heroUrl(ref: SoraReferenceSummary): string {
		return ref.hero_image_url || `/api/sora-labs/media/${encodeURIComponent(ref.slug)}`;
	}
</script>

<div class="flex flex-col gap-5">
	<!-- Filter Bar -->
	<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-3.5 md:flex-row md:flex-wrap md:items-center">
		<div class="relative min-w-0 flex-1 md:min-w-[220px]">
			<Search size={14} strokeWidth={1.75} class="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-text-3" />
			<input
				type="search"
				bind:value={q}
				oninput={scheduleFilterFetch}
				placeholder="Search sites, styles, or verticals…"
				aria-label="Search references"
				class="h-8.5 w-full rounded-sm border border-border-strong bg-bg pr-8 pl-8 text-caption text-text outline-none placeholder:text-text-3 focus:border-accent"
			/>
			{#if q}
				<button
					type="button"
					onclick={() => {
						q = '';
						void fetchReferences();
					}}
					aria-label="Clear search"
					class="absolute top-1/2 right-2 -translate-y-1/2 text-text-3 hover:text-text"
				>
					<X size={13} />
				</button>
			{/if}
		</div>

		<!-- Appearance Toggle -->
		<div role="group" aria-label="Appearance filter" class="inline-flex h-8.5 shrink-0 items-center rounded-sm border border-border-strong bg-bg p-0.5">
			{#each [
				{ id: 'all', label: 'All' },
				{ id: 'light', label: 'Light' },
				{ id: 'dark', label: 'Dark' },
			] as opt (opt.id)}
				<button
					type="button"
					onclick={() => {
						mode = opt.id as 'all' | 'light' | 'dark';
						void fetchReferences();
					}}
					class={[
						'inline-flex h-7 items-center gap-1 rounded-xs px-2.5 text-caption font-medium transition-colors',
						mode === opt.id ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text',
					]}
				>
					{#if opt.id === 'light'}<Sun size={12} />{:else if opt.id === 'dark'}<Moon size={12} />{/if}
					<span>{opt.label}</span>
				</button>
			{/each}
		</div>

		<!-- Vertical Select -->
		<div class="relative min-w-0 sm:w-44">
			<div
				aria-hidden="true"
				class="flex h-8.5 w-full items-center justify-between gap-2 rounded-sm border border-border-strong bg-bg px-2.5 text-caption text-text"
			>
				<span class="min-w-0 truncate">{vertical || 'All verticals'}</span>
				<ChevronDown size={14} strokeWidth={1.75} class="shrink-0 text-text-3" />
			</div>
			<select
				bind:value={vertical}
				onchange={() => void fetchReferences()}
				aria-label="Filter by vertical"
				class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
			>
				<option value="">All verticals</option>
				{#each verticals as v (v)}
					<option value={v}>{v}</option>
				{/each}
			</select>
		</div>

		<!-- Golden 10 Filter Pill -->
		<button
			type="button"
			aria-pressed={goldenOnly}
			onclick={() => {
				goldenOnly = !goldenOnly;
				void fetchReferences();
			}}
			class={[
				'inline-flex h-8.5 shrink-0 items-center justify-center gap-1.5 rounded-sm border px-3 text-caption font-medium transition-colors',
				goldenOnly
					? 'border-warning bg-warning-bg text-warning'
					: 'border-border-strong bg-bg text-text-2 hover:bg-surface-2 hover:text-text',
			]}
		>
			<Crown size={13} strokeWidth={1.75} />
			<span>Golden 10 only</span>
		</button>

		<span class="font-mono text-label text-text-3 tabular-nums md:ml-auto">
			{visibleItems.length} / {total}
		</span>
	</div>

	{#if errorMsg}
		<div role="alert" class="rounded-md border border-danger-border bg-danger-bg px-4 py-3 text-caption text-danger">
			{errorMsg}
		</div>
	{/if}

	{#if loading}
		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
			{#each Array(8) as _, i (i)}
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					<div class="aspect-[16/10] w-full animate-pulse bg-surface-2"></div>
					<div class="space-y-2 p-3">
						<div class="h-3.5 w-2/3 animate-pulse rounded-xs bg-surface-2"></div>
						<div class="h-3 w-1/3 animate-pulse rounded-xs bg-surface-2"></div>
					</div>
				</div>
			{/each}
		</div>
	{:else if items.length === 0}
		<div class="flex flex-col items-center justify-center gap-3 rounded-md border border-dashed border-border-strong bg-surface px-6 py-16 text-center">
			<p class="text-ui font-medium text-text">No references match those filters</p>
			<p class="text-caption text-text-3">Try broadening your search term or resetting filters.</p>
			{#if hasActiveFilters}
				<button
					type="button"
					onclick={clearFilters}
					class="inline-flex h-8 items-center rounded-sm border border-border-strong bg-bg px-3 text-caption font-medium text-text hover:bg-surface-2"
				>
					Reset filters
				</button>
			{/if}
		</div>
	{:else}
		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
			{#each visibleItems as ref (ref.slug)}
				<button
					type="button"
					onclick={() => oninspect(ref.slug)}
					class="group flex flex-col overflow-hidden rounded-md border border-border bg-surface text-left transition-colors hover:border-border-strong"
				>
					<div class="relative aspect-[16/10] w-full overflow-hidden bg-bg">
						<img
							src={heroUrl(ref)}
							alt="{ref.title || ref.name || ref.slug}"
							loading="lazy"
							decoding="async"
							class="h-full w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.03]"
						/>
						<div class="absolute top-2 left-2 flex items-center gap-1.5">
							<Pill tone={ref.mode === 'light' ? 'info' : 'muted'} label={ref.mode || 'dark'} />
							{#if ref.is_golden || ref.tier === 'gold'}
								<span class="inline-flex size-4.5 items-center justify-center rounded-xs bg-warning-bg text-warning ring-1 ring-border">
									<Crown size={10} />
								</span>
							{/if}
						</div>
					</div>
					<div class="flex items-center justify-between gap-2 p-3">
						<div class="min-w-0 flex-1">
							<p class="truncate text-caption font-semibold text-text">{ref.title || ref.name || ref.slug}</p>
							<p class="truncate font-mono text-micro text-text-3">{ref.vertical || 'general'}</p>
						</div>
						<div class="flex shrink-0 items-center gap-1" aria-hidden="true">
							{#if ref.ground_hex}
								<span class="size-3.5 rounded-full border border-border-strong" style="background-color: {ref.ground_hex};" title="Ground {ref.ground_hex}"></span>
							{/if}
							{#if ref.accent_hex}
								<span class="size-3.5 rounded-full border border-border-strong" style="background-color: {ref.accent_hex};" title="Accent {ref.accent_hex}"></span>
							{/if}
						</div>
					</div>
				</button>
			{/each}
		</div>

		{#if hasMore}
			<div class="flex justify-center pt-2">
				<button
					type="button"
					onclick={() => (visibleCount += PAGE_SIZE)}
					class="inline-flex h-9 w-full items-center justify-center gap-2 rounded-sm border border-border-strong bg-surface px-5 text-caption font-medium text-text transition-colors hover:bg-surface-2 sm:w-auto"
				>
					Load more ({items.length - visibleItems.length} remaining)
				</button>
			</div>
		{/if}
	{/if}
</div>
