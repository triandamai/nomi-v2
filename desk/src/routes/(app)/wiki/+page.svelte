<script lang="ts">
	import {
		BookOpen,
		Bot,
		CalendarDays,
		Code2,
		Compass,
		Cpu,
		Download,
		Layers,
		Megaphone,
		Palette,
		PlayCircle,
		Rocket,
		Scale,
		Shield,
		Sparkles,
		Terminal,
	} from '@lucide/svelte';
	import type { Component } from 'svelte';
	import { sortWikiPages } from '$lib/domain/wiki';
	import { timeAgo } from '$lib/ui/ws';

	let { data } = $props();

	const ordered = $derived(sortWikiPages(data.wikiPages));
	const nonTechChapters = $derived(ordered.filter((p) => p.audience !== 'technical'));
	const techChapters = $derived(ordered.filter((p) => p.audience === 'technical'));
	const recent = $derived([...data.wikiPages].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)).slice(0, 4));

	const FEATURE_CARDS = [
		{
			title: 'Company & Product',
			description: 'Our core promise, how Nomi serves Indonesian builders, the 12 crew agents, and brand stealth naming rules.',
			href: '/wiki/welcome-to-nomi',
			icon: PlayCircle,
		},
		{
			title: 'GTM & Operations',
			description: 'Weekly @nomibuild posting rotation, founder content goals, Desk release approvals, and PSE legal basics.',
			href: '/wiki/content-and-daily-cadence',
			icon: Megaphone,
		},
		{
			title: 'Design & UX',
			description: 'How Nomi.pen governs every screen, the 3-gate /ship pipeline, and our visual language principles.',
			href: '/wiki/ux-gated-pipeline',
			icon: Layers,
		},
		{
			title: 'Engineering & API',
			description: 'Deep map of all 5 monorepo workspaces, 48 Rust crates, Relay BaaS, local boot, and AI agent feeds.',
			href: '/wiki/system-architecture',
			icon: Code2,
		},
	];

	const CHAPTER_ICONS: Record<string, Component<any>> = {
		'welcome-to-nomi': Compass,
		'meet-the-crew': Sparkles,
		'brand-voice-and-stealth-rules': Shield,
		'content-and-daily-cadence': CalendarDays,
		'releases-for-non-engineers': Rocket,
		'legal-privacy-and-compliance': Scale,
		'ux-gated-pipeline': Layers,
		'design-language': Palette,
		'system-architecture': Cpu,
		'local-dev-and-ci': Terminal,
		'working-with-ai-agents': Bot,
	};
</script>

<svelte:head><title>Nomi documentation · Wiki</title></svelte:head>

<div class="flex flex-col gap-14">
	<header class="flex flex-col gap-7">
		<div class="flex flex-col gap-2">
			<span class="text-caption font-medium text-text-3">Get started</span>
			<h1 class="text-display font-semibold tracking-display text-text">Introducing Nomi documentation</h1>
			<p class="max-w-165 text-body leading-relaxed text-text-2">
				Find every guide, playbook, and architectural reference for the Nomi team — written for both non-technical teammates and engineers, synced live with Source brain.
			</p>
		</div>

		<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
			{#each FEATURE_CARDS as card (card.title)}
				{@const CardIcon = card.icon}
				<a
					href={card.href}
					class="group flex min-w-0 flex-col gap-3 rounded-lg border border-border bg-surface p-5 transition-colors hover:border-border-strong"
				>
					<span class="inline-flex size-8 items-center justify-center rounded-md border border-border bg-bg text-text-2 transition-colors group-hover:text-text">
						<CardIcon size={18} strokeWidth={1.5} />
					</span>
					<div class="flex flex-col gap-1.5">
						<h2 class="text-ui font-semibold text-text">{card.title}</h2>
						<p class="text-caption leading-relaxed text-text-2">{card.description}</p>
					</div>
				</a>
			{/each}
		</div>
	</header>

	<section class="flex flex-col gap-6">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-semibold text-text">Explore non-technical & company guides</h2>
			<p class="text-ui text-text-2">Plain-language handbooks for founders, GTM, product, design, and new joiners.</p>
		</div>

		<div class="grid gap-x-8 gap-y-7 sm:grid-cols-2 lg:grid-cols-3">
			{#each nonTechChapters as chapter (chapter.slug)}
				{@const ChapterIcon = CHAPTER_ICONS[chapter.slug] ?? BookOpen}
				<a href="/wiki/{chapter.slug}" class="group flex min-w-0 items-start gap-3.5">
					<span class="mt-0.5 inline-flex size-9 shrink-0 items-center justify-center rounded-md border border-border bg-surface text-text-2 transition-colors group-hover:border-border-strong group-hover:text-text">
						<ChapterIcon size={17} strokeWidth={1.5} />
					</span>
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<h3 class="text-ui font-semibold text-text group-hover:text-accent">{chapter.title}</h3>
						{#if chapter.summary}
							<p class="line-clamp-3 text-caption leading-relaxed text-text-2">{chapter.summary}</p>
						{/if}
					</div>
				</a>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-6 border-t border-border pt-12">
		<div class="flex flex-col gap-1">
			<h2 class="text-heading font-semibold text-text">Explore engineering & AI agent guides</h2>
			<p class="text-ui text-text-2">Technical deep dives into the monorepo, local setup, quality gates, and machine-readable context.</p>
		</div>

		<div class="grid gap-x-8 gap-y-7 sm:grid-cols-2 lg:grid-cols-3">
			{#each techChapters as chapter (chapter.slug)}
				{@const ChapterIcon = CHAPTER_ICONS[chapter.slug] ?? Terminal}
				<a href="/wiki/{chapter.slug}" class="group flex min-w-0 items-start gap-3.5">
					<span class="mt-0.5 inline-flex size-9 shrink-0 items-center justify-center rounded-md border border-border bg-surface text-text-2 transition-colors group-hover:border-border-strong group-hover:text-text">
						<ChapterIcon size={17} strokeWidth={1.5} />
					</span>
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<h3 class="text-ui font-semibold text-text group-hover:text-accent">{chapter.title}</h3>
						{#if chapter.summary}
							<p class="line-clamp-3 text-caption leading-relaxed text-text-2">{chapter.summary}</p>
						{/if}
					</div>
				</a>
			{/each}
		</div>
	</section>

	<footer class="flex flex-wrap items-center justify-between gap-4 border-t border-border pt-8 text-caption text-text-3">
		<div class="flex flex-wrap items-center gap-x-4 gap-y-1">
			<span>{ordered.length} chapters synced to Source brain</span>
			{#if recent[0]}
				<span>· Last updated {timeAgo(recent[0].updatedAt)}{recent[0].updatedByName ? ` by ${recent[0].updatedByName}` : ''}</span>
			{/if}
		</div>
		<div class="flex items-center gap-4">
			<a href="/api/wiki/export.md" target="_blank" rel="noreferrer" class="inline-flex items-center gap-1.5 text-text-2 hover:text-text">
				<Download size={13} strokeWidth={1.5} /> Export Markdown
			</a>
			<a href="/brain" class="text-text-2 hover:text-text">Open Source brain →</a>
		</div>
	</footer>
</div>
