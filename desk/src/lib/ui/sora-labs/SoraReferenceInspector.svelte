<script lang="ts">
	import {
		Box,
		CircleAlert,
		Component,
		ExternalLink,
		Grid3x3,
		Image as ImageIcon,
		Info,
		Layers,
		LayoutTemplate,
		LoaderCircle,
		MousePointerClick,
		Navigation,
		Paintbrush,
		RefreshCw,
		Shapes,
		Sparkles,
		Type,
		X,
		Zap,
	} from '@lucide/svelte';
	import { isLightHex, type SoraReferenceDetail } from '$lib/domain/sora-labs';
	import Pill from '$lib/ui/Pill.svelte';

	let {
		slug,
		onclose,
	}: {
		slug: string | null;
		onclose: () => void;
	} = $props();

	type ModuleKey =
		| 'overview'
		| 'brand_identity'
		| 'colours'
		| 'typography'
		| 'surfaces'
		| 'layout'
		| 'elevation'
		| 'interactions'
		| 'structure'
		| 'motion_design'
		| 'navigation'
		| 'icons'
		| 'page_sections'
		| 'website_assets';

	const MODULES: { key: ModuleKey; label: string; icon: any }[] = [
		{ key: 'overview', label: 'Overview', icon: Info },
		{ key: 'brand_identity', label: 'Brand Identity', icon: Sparkles },
		{ key: 'colours', label: 'Colors', icon: Paintbrush },
		{ key: 'typography', label: 'Typography', icon: Type },
		{ key: 'surfaces', label: 'Surfaces', icon: Layers },
		{ key: 'layout', label: 'Layout', icon: Grid3x3 },
		{ key: 'elevation', label: 'Elevation', icon: Box },
		{ key: 'interactions', label: 'Interactions', icon: MousePointerClick },
		{ key: 'structure', label: 'Structure', icon: LayoutTemplate },
		{ key: 'motion_design', label: 'Motion Design', icon: Zap },
		{ key: 'navigation', label: 'Navigation', icon: Navigation },
		{ key: 'icons', label: 'Icons', icon: Shapes },
		{ key: 'page_sections', label: 'Page Sections', icon: Component },
		{ key: 'website_assets', label: 'Website Assets', icon: ImageIcon },
	];

	let activeModule = $state<ModuleKey>('overview');
	let loading = $state(false);
	let errorMsg = $state<string | null>(null);
	let detail = $state<SoraReferenceDetail | null>(null);
	let dialogEl = $state<HTMLDialogElement>();

	async function loadDetail(targetSlug: string) {
		loading = true;
		errorMsg = null;
		detail = null;
		try {
			const res = await fetch(`/api/sora-labs/references/${encodeURIComponent(targetSlug)}`);
			if (!res.ok) {
				errorMsg = 'Could not load this reference right now. Try again.';
				return;
			}
			const payload = (await res.json()) as SoraReferenceDetail;
			detail = payload;
		} catch {
			errorMsg = 'Could not reach the server. Check your connection and try again.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (!slug) {
			detail = null;
			errorMsg = null;
			activeModule = 'overview';
			return;
		}
		activeModule = 'overview';
		void loadDetail(slug);
	});

	function mountDialog(d: HTMLDialogElement) {
		dialogEl = d;
		if (!d.open) d.showModal();
		return {
			destroy() {
				if (d.open) d.close();
			},
		};
	}

	function str(v: unknown, fallback = '—'): string {
		if (typeof v === 'string' && v.trim()) return v.trim();
		if (typeof v === 'number' && Number.isFinite(v)) return String(v);
		return fallback;
	}

	function strList(v: unknown): string[] {
		if (!Array.isArray(v)) return [];
		return v
			.map((item) => (typeof item === 'string' ? item.trim() : typeof item === 'number' ? String(item) : ''))
			.filter(Boolean);
	}

	function safeHref(url: unknown): string | null {
		if (typeof url !== 'string') return null;
		const trimmed = url.trim();
		if (!trimmed) return null;
		if (/^https?:\/\//i.test(trimmed)) return trimmed;
		return null;
	}

	const norm = $derived((detail?.normalized_brand_system ?? {}) as Record<string, any>);
	const meta = $derived((detail?.metadata ?? {}) as Record<string, any>);
	const title = $derived(
		str(norm?.overview?.title, str(meta?.title, str(meta?.name, slug ?? 'Reference'))),
	);
	const heroUrl = $derived(
		typeof norm?.hero_image_url === 'string' && norm.hero_image_url
			? norm.hero_image_url
			: typeof meta?.hero_image_url === 'string' && meta.hero_image_url
				? meta.hero_image_url
				: Array.isArray(detail?.images) && detail.images[0]
					? detail.images[0]
					: slug
						? `/api/sora-labs/media/${encodeURIComponent(slug)}`
						: null,
	);
	const sourceUrl = $derived(safeHref(norm?.source_url ?? meta?.url));
	const tasteCard = $derived((norm?.taste_card ?? {}) as Record<string, any>);
	const tasteGround = $derived(str(tasteCard?.ground_hex, str(meta?.ground_hex, '#111113')));
	const tasteSurface = $derived(str(tasteCard?.surface_hex, str(meta?.surface_hex, '#1a1a1f')));
	const tasteInk = $derived(str(tasteCard?.ink_hex, str(meta?.ink_hex, '#f4f4f5')));
	const tasteAccent = $derived(str(tasteCard?.accent_hex, str(meta?.accent_hex, '#22c55e')));
	const tasteAccentText = $derived(isLightHex(tasteAccent) ? '#09090b' : '#ffffff');
	const tasteGroundIsLight = $derived(isLightHex(tasteGround));
	const tasteMutedText = $derived(tasteGroundIsLight ? '#52525b' : '#a1a1aa');
	const tasteBorder = $derived(tasteGroundIsLight ? 'rgba(9,9,11,0.12)' : 'rgba(255,255,255,0.12)');
	const colorTokens = $derived(
		Array.isArray(norm?.colours?.tokens) ? (norm.colours.tokens as Record<string, any>[]) : [],
	);
	const pageSections = $derived(
		Array.isArray(norm?.page_sections) ? (norm.page_sections as Record<string, any>[]) : [],
	);
	const websiteAssets = $derived(
		Array.isArray(norm?.website_assets) ? (norm.website_assets as Record<string, any>[]) : [],
	);
	const aestheticMode = $derived(str(norm?.overview?.aesthetic_mode, str(meta?.mode, 'dark')));
	const vertical = $derived(str(norm?.overview?.vertical, str(meta?.vertical, 'general')));
	const tier = $derived(str(norm?.confidence_tier, str(meta?.tier, 'standard')));
</script>

{#if slug}
	<dialog
		use:mountDialog
		aria-label="Reference inspector for {title}"
		onclose={onclose}
		onclick={(e) => {
			if (e.target === e.currentTarget) onclose();
		}}
		class="m-auto flex max-h-[90vh] w-[min(1080px,calc(100vw-1rem))] flex-col overflow-hidden rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/60 md:w-[min(1080px,calc(100vw-3rem))]"
	>
		<!-- Modal Header -->
		<header class="flex shrink-0 items-center justify-between gap-3 border-b border-border bg-bg px-4 py-3 md:px-5">
			<div class="min-w-0 flex-1">
				<div class="flex flex-wrap items-center gap-2">
					<h2 class="truncate text-body font-semibold text-text">{title}</h2>
					<Pill tone={aestheticMode === 'light' ? 'info' : 'muted'} label={aestheticMode} />
					{#if tier === 'gold'}
						<Pill tone="warn" label="Golden 10" />
					{/if}
				</div>
				<p class="mt-0.5 truncate font-mono text-label text-text-3">{vertical} · {slug}</p>
			</div>
			<div class="flex shrink-0 items-center gap-2">
				{#if sourceUrl}
					<a
						href={sourceUrl}
						target="_blank"
						rel="noopener noreferrer"
						class="inline-flex h-8 items-center gap-1.5 rounded-sm border border-border-strong bg-surface px-2.5 text-caption font-medium text-text transition-colors hover:bg-surface-2"
					>
						<span class="hidden sm:inline">Visit site</span>
						<ExternalLink size={13} strokeWidth={1.75} />
					</a>
				{/if}
				<button
					type="button"
					onclick={onclose}
					aria-label="Close inspector"
					class="inline-flex size-8 items-center justify-center rounded-sm text-text-2 transition-colors hover:bg-surface-2 hover:text-text"
				>
					<X size={16} strokeWidth={1.75} />
				</button>
			</div>
		</header>

		{#if loading}
			<div class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-20 text-text-2">
				<LoaderCircle size={22} class="animate-spin text-accent" />
				<p class="text-ui">Loading reference system…</p>
			</div>
		{:else if errorMsg}
			<div class="flex flex-1 flex-col items-center justify-center gap-3 px-6 py-16 text-center">
				<CircleAlert size={24} class="text-danger" />
				<p class="max-w-sm text-ui text-text">{errorMsg}</p>
				<button
					type="button"
					onclick={() => slug && loadDetail(slug)}
					class="inline-flex h-8.5 items-center gap-1.5 rounded-sm border border-border-strong bg-surface-2 px-3.5 text-caption font-medium text-text transition-colors hover:bg-border"
				>
					<RefreshCw size={13} />
					Retry
				</button>
			</div>
		{:else if detail}
			<div class="flex min-h-0 flex-1 flex-col md:flex-row">
				<!-- 13+ Module Navigation (horizontal scroll on mobile, sidebar on desktop) -->
				<nav
					aria-label="Brand system modules"
					class="flex shrink-0 gap-1 overflow-x-auto border-b border-border bg-bg/50 px-3 py-2 md:w-52 md:flex-col md:overflow-x-visible md:overflow-y-auto md:border-r md:border-b-0 md:p-2.5"
				>
					{#each MODULES as mod (mod.key)}
						{@const ModIcon = mod.icon}
						{@const isSelected = activeModule === mod.key}
						<button
							type="button"
							onclick={() => (activeModule = mod.key)}
							class={[
								'flex shrink-0 items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-caption whitespace-nowrap transition-colors md:w-full',
								isSelected
									? 'bg-surface-2 font-medium text-text ring-1 ring-border-strong'
									: 'text-text-2 hover:bg-surface-2/60 hover:text-text',
							]}
						>
							<ModIcon size={13} strokeWidth={1.75} class={['shrink-0', isSelected ? 'text-accent' : 'text-text-3']} />
							<span>{mod.label}</span>
						</button>
					{/each}
				</nav>

				<!-- Module Detail Canvas -->
				<div class="min-h-0 flex-1 overflow-y-auto p-4 md:p-6">
					{#if activeModule === 'overview'}
						<div class="flex flex-col gap-5">
							{#if heroUrl}
								<div class="overflow-hidden rounded-md border border-border bg-bg">
									<img
										src={heroUrl}
										alt="{title} preview"
										class="max-h-[320px] w-full object-cover object-top"
									/>
								</div>
							{/if}

							<div class="grid gap-4 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
								<div class="flex flex-col gap-3 rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Summary</p>
									<p class="text-ui leading-relaxed text-text">
										{str(norm?.overview?.summary, 'Extracted visual reference from the curated Sora Labs library.')}
									</p>
									{#if strList(norm?.overview?.evidence_notes).length > 0}
										<div class="mt-1 border-t border-border pt-3">
											<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Evidence notes</p>
											<ul class="flex flex-col gap-1.5 text-caption text-text-2">
												{#each strList(norm?.overview?.evidence_notes) as note}
													<li class="flex items-start gap-2">
														<span class="mt-1.5 size-1 shrink-0 rounded-full bg-accent"></span>
														<span>{note}</span>
													</li>
												{/each}
											</ul>
										</div>
									{/if}
								</div>

								<!-- Luminance-safe Taste Card Preview -->
								<div
									class="flex flex-col justify-between gap-4 rounded-md p-4"
									style="background-color: {tasteGround}; color: {tasteInk}; border: 1px solid {tasteBorder};"
								>
									<div class="flex flex-col gap-2">
										<div class="flex items-center justify-between gap-2">
											<span class="font-mono text-label tracking-label uppercase" style="color: {tasteMutedText};">
												Taste card
											</span>
											<span
												class="rounded-xs px-1.5 py-0.5 font-mono text-label"
												style="background-color: {tasteSurface}; color: {tasteInk}; border: 1px solid {tasteBorder};"
											>
												{aestheticMode}
											</span>
										</div>
										<h3 class="text-body font-semibold" style="color: {tasteInk};">
											{str(tasteCard?.title, title)}
										</h3>
										{#if strList(tasteCard?.numeric_rules).length > 0}
											<div class="flex flex-wrap gap-1.5 pt-1">
												{#each strList(tasteCard?.numeric_rules) as rule}
													<span
														class="rounded-xs px-2 py-0.5 font-mono text-micro"
														style="background-color: {tasteSurface}; color: {tasteMutedText}; border: 1px solid {tasteBorder};"
													>
														{rule}
													</span>
												{/each}
											</div>
										{/if}
									</div>
									<div class="flex items-center justify-between gap-3 pt-2">
										<div class="flex items-center gap-1.5">
											{#each [tasteGround, tasteSurface, tasteInk, tasteAccent] as hex}
												<span
													class="size-4 rounded-xs"
													style="background-color: {hex}; border: 1px solid {tasteBorder};"
													title={hex}
												></span>
											{/each}
										</div>
										<span
											class="inline-flex h-7 items-center rounded-sm px-3 text-caption font-medium"
											style="background-color: {tasteAccent}; color: {tasteAccentText};"
										>
											Sample action
										</span>
									</div>
								</div>
							</div>
						</div>
					{:else if activeModule === 'brand_identity'}
						{@const id = (norm?.brand_identity ?? {}) as Record<string, any>}
						<div class="flex flex-col gap-4">
							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Brand name</p>
									<p class="mt-1 text-ui font-medium text-text">{str(id.brand_name, title)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Visual archetype</p>
									<p class="mt-1 text-ui font-medium text-text">{str(id.visual_archetype, 'editorial')}</p>
								</div>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Voice & tone</p>
								<p class="mt-1 text-ui leading-relaxed text-text-2">{str(id.voice_tone, 'Clear, direct product voice')}</p>
							</div>
							{#if strList(id.avoid_rules).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Guardrails</p>
									<ul class="flex flex-col gap-1.5 text-caption text-text-2">
										{#each strList(id.avoid_rules) as rule}
											<li class="flex items-start gap-2">
												<span class="mt-1.5 size-1 shrink-0 rounded-full bg-danger"></span>
												<span>{rule}</span>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>
					{:else if activeModule === 'colours'}
						<div class="flex flex-col gap-4">
							<div class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border bg-bg px-4 py-3">
								<span class="font-mono text-label tracking-label text-text-3 uppercase">Color ratio rule</span>
								<span class="font-mono text-caption text-text">{str(norm?.colours?.ratio_rule, '60% ground · 30% surface/ink · 10% accent')}</span>
							</div>
							{#if colorTokens.length > 0}
								<div class="grid gap-3 sm:grid-cols-2">
									{#each colorTokens as token (`${token.role}-${token.hex}`)}
										<div class="flex items-start gap-3 rounded-md border border-border bg-bg p-3.5">
											<span
												class="mt-0.5 size-4 shrink-0 rounded-xs border border-border-strong"
												style="background-color: {str(token.hex, 'transparent')};"
											></span>
											<div class="min-w-0 flex-1">
												<div class="flex items-center justify-between gap-2">
													<span class="text-caption font-medium capitalize text-text">{str(token.role, 'token')}</span>
													<code class="font-mono text-label text-text-2">{str(token.hex)}</code>
												</div>
												{#if token.evidence}
													<p class="mt-1 text-label text-text-3">{str(token.evidence)}</p>
												{/if}
												{#if token.contrast_note}
													<p class="mt-0.5 text-micro text-text-3">{str(token.contrast_note)}</p>
												{/if}
											</div>
										</div>
									{/each}
								</div>
							{:else}
								<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No measured color tokens for this reference yet.</p>
							{/if}
						</div>
					{:else if activeModule === 'typography'}
						{@const typo = (norm?.typography ?? {}) as Record<string, any>}
						<div class="flex flex-col gap-4">
							<div class="grid gap-3 sm:grid-cols-3">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Display</p>
									<p class="mt-1 text-ui font-medium text-text">{str(typo.display_font)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Body</p>
									<p class="mt-1 text-ui font-medium text-text">{str(typo.body_font)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Mono</p>
									<p class="mt-1 font-mono text-ui text-text">{str(typo.mono_font)}</p>
								</div>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Open-license pairing</p>
								<p class="mt-1 text-caption text-text-2">{str(typo.open_license_swap)}</p>
							</div>
							{#if strList(typo.scale_steps).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Measured scale</p>
									<ul class="flex flex-col gap-1.5 font-mono text-caption text-text">
										{#each strList(typo.scale_steps) as step}
											<li class="rounded-xs border border-border bg-surface px-2.5 py-1.5">{step}</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>
					{:else if activeModule === 'surfaces'}
						{@const surf = (norm?.surfaces ?? {}) as Record<string, any>}
						<div class="flex flex-col gap-4">
							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Border style</p>
									<p class="mt-1 text-ui text-text">{str(surf.border_style)}</p>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="font-mono text-label tracking-label text-text-3 uppercase">Radius scale</p>
									<div class="mt-2 flex flex-wrap gap-1.5">
										{#each strList(surf.radius_scale) as r}
											<span class="rounded-xs border border-border bg-surface px-2 py-0.5 font-mono text-label text-text-2">{r}</span>
										{:else}
											<span class="text-caption text-text-3">—</span>
										{/each}
									</div>
								</div>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Material notes</p>
								<p class="mt-1 text-ui leading-relaxed text-text-2">{str(surf.material_notes, 'Flat clean surface layering.')}</p>
							</div>
						</div>
					{:else if activeModule === 'layout'}
						{@const lay = (norm?.layout ?? {}) as Record<string, any>}
						<div class="grid gap-3 sm:grid-cols-2">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Container max width</p>
								<p class="mt-1 font-mono text-ui text-text">{str(lay.container_max_width)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Grid system</p>
								<p class="mt-1 text-ui text-text">{str(lay.grid_system)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Spacing rhythm</p>
								<p class="mt-1 text-ui text-text">{str(lay.spacing_rhythm)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Column proportions</p>
								<p class="mt-1 text-ui text-text">{str(lay.column_proportions)}</p>
							</div>
						</div>
					{:else if activeModule === 'elevation'}
						{@const el = (norm?.elevation ?? {}) as Record<string, any>}
						<div class="flex flex-col gap-4">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Shadow strategy</p>
								<p class="mt-1 text-ui text-text">{str(el.shadow_strategy)}</p>
							</div>
							{#if strList(el.layering_stack).length > 0}
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Layering stack</p>
									<ul class="flex flex-col gap-1.5 font-mono text-caption text-text-2">
										{#each strList(el.layering_stack) as item}
											<li class="rounded-xs border border-border bg-surface px-2.5 py-1.5">{item}</li>
										{/each}
									</ul>
								</div>
							{/if}
						</div>
					{:else if activeModule === 'interactions'}
						{@const inter = (norm?.interactions ?? {}) as Record<string, any>}
						<div class="flex flex-col gap-4">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Focus & hover feedback</p>
								<p class="mt-1 text-ui text-text">{str(inter.focus_style)}</p>
							</div>
							<div class="grid gap-3 sm:grid-cols-2">
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Interactive controls</p>
									<div class="flex flex-wrap gap-1.5">
										{#each strList(inter.working_widgets) as w}
											<span class="rounded-xs border border-border bg-surface px-2 py-0.5 text-caption text-text">{w}</span>
										{:else}
											<span class="text-caption text-text-3">—</span>
										{/each}
									</div>
								</div>
								<div class="rounded-md border border-border bg-bg p-4">
									<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Static media notes</p>
									<div class="flex flex-wrap gap-1.5">
										{#each strList(inter.static_media) as m}
											<span class="rounded-xs border border-border bg-surface px-2 py-0.5 text-caption text-text-2">{m}</span>
										{:else}
											<span class="text-caption text-text-3">—</span>
										{/each}
									</div>
								</div>
							</div>
						</div>
					{:else if activeModule === 'structure'}
						{@const st = (norm?.structure ?? {}) as Record<string, any>}
						<div class="grid gap-3 sm:grid-cols-2">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Landmarks</p>
								<div class="flex flex-wrap gap-1.5">
									{#each strList(st.landmarks) as l}
										<span class="rounded-xs border border-border bg-surface px-2 py-0.5 font-mono text-label text-text">{l}</span>
									{:else}
										<span class="text-caption text-text-3">—</span>
									{/each}
								</div>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="mb-2 font-mono text-label tracking-label text-text-3 uppercase">Heading hierarchy</p>
								<ul class="flex flex-col gap-1 font-mono text-caption text-text-2">
									{#each strList(st.heading_hierarchy) as h}
										<li>{h}</li>
									{:else}
										<li class="text-text-3">—</li>
									{/each}
								</ul>
							</div>
						</div>
					{:else if activeModule === 'motion_design'}
						{@const mo = (norm?.motion_design ?? {}) as Record<string, any>}
						<div class="grid gap-3 sm:grid-cols-2">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">On load</p>
								<p class="mt-1 font-mono text-caption text-text">{str(mo.on_load)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Hover</p>
								<p class="mt-1 font-mono text-caption text-text">{str(mo.hover)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Press</p>
								<p class="mt-1 font-mono text-caption text-text">{str(mo.press)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Easing curve</p>
								<p class="mt-1 font-mono text-caption text-text">{str(mo.easing_curve)}</p>
							</div>
						</div>
						{#if mo.scroll_reveal}
							<div class="mt-3 rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Scroll reveal</p>
								<p class="mt-1 text-caption text-text-2">{str(mo.scroll_reveal)}</p>
							</div>
						{/if}
					{:else if activeModule === 'navigation'}
						{@const nv = (norm?.navigation ?? {}) as Record<string, any>}
						<div class="grid gap-3 sm:grid-cols-3">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Pattern</p>
								<p class="mt-1 text-ui capitalize text-text">{str(nv.pattern)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Items</p>
								<p class="mt-1 text-ui text-text">{strList(nv.items).join(', ') || '—'}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Mobile pattern</p>
								<p class="mt-1 text-ui text-text">{str(nv.mobile_pattern)}</p>
							</div>
						</div>
					{:else if activeModule === 'icons'}
						{@const ic = (norm?.icons ?? {}) as Record<string, any>}
						<div class="grid gap-3 sm:grid-cols-3">
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Library</p>
								<p class="mt-1 text-ui text-text">{str(ic.library)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Stroke weight</p>
								<p class="mt-1 font-mono text-ui text-text">{str(ic.stroke_weight)}</p>
							</div>
							<div class="rounded-md border border-border bg-bg p-4">
								<p class="font-mono text-label tracking-label text-text-3 uppercase">Sizing rule</p>
								<p class="mt-1 font-mono text-ui text-text">{str(ic.sizing_rule)}</p>
							</div>
						</div>
					{:else if activeModule === 'page_sections'}
						{#if pageSections.length > 0}
							<ol class="flex flex-col gap-2">
								{#each pageSections as sec, idx (`${sec.order ?? idx}-${sec.name}`)}
									<li class="flex items-start gap-3 rounded-md border border-border bg-bg p-3.5">
										<span class="mt-0.5 flex size-6 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-label text-text-2 tabular-nums">
											{sec.order ?? idx + 1}
										</span>
										<div class="min-w-0 flex-1">
											<div class="flex flex-wrap items-center gap-2">
												<span class="text-ui font-medium text-text">{str(sec.name, `Section ${idx + 1}`)}</span>
												<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-3">{str(sec.role, 'section')}</span>
											</div>
											{#if sec.notes}
												<p class="mt-1 text-caption text-text-3">{str(sec.notes)}</p>
											{/if}
										</div>
									</li>
								{/each}
							</ol>
						{:else}
							<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No page sections extracted yet.</p>
						{/if}
					{:else if activeModule === 'website_assets'}
						{#if websiteAssets.length > 0}
							<div class="grid gap-3 sm:grid-cols-2">
								{#each websiteAssets as asset, idx (`${asset.url ?? idx}`)}
									<div class="flex flex-col gap-1.5 rounded-md border border-border bg-bg p-3.5">
										<div class="flex items-center justify-between gap-2">
											<span class="rounded-xs bg-surface-2 px-1.5 py-0.5 font-mono text-micro text-text-2">{str(asset.kind, 'asset')}</span>
											<span class="font-mono text-micro text-text-3">{str(asset.dimensions, 'auto')}</span>
										</div>
										<p class="truncate text-caption font-medium text-text">{str(asset.label, 'Asset')}</p>
										{#if asset.license_action}
											<p class="text-label text-text-3">{str(asset.license_action)}</p>
										{/if}
									</div>
								{/each}
							</div>
						{:else}
							<p class="rounded-md border border-border bg-bg p-6 text-center text-caption text-text-3">No external assets cataloged for this reference.</p>
						{/if}
					{/if}
				</div>
			</div>
		{/if}
	</dialog>
{/if}
