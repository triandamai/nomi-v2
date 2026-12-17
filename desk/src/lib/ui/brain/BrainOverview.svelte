<script lang="ts">
	import { ArrowUpRight, Bot, Cpu, Globe, Layers, Palette, ShieldAlert, Smartphone, Sparkles, Terminal } from '@lucide/svelte';
	import {
		BRAIN_BASELINE,
		CREW_ROSTER,
		NOMI_DOMAINS,
		PRODUCT_OVERVIEW,
		WORKSPACES,
		type BrainSectionId,
	} from '$lib/domain/brain';
	import type { WikiPage } from '$lib/domain/types';

	let {
		onSelectTab,
		relatedWiki = [],
	}: {
		onSelectTab: (tab: BrainSectionId) => void;
		relatedWiki?: Pick<WikiPage, 'slug' | 'title'>[];
	} = $props();

	const HERO_CARDS: { title: string; description: string; tab: BrainSectionId; icon: typeof Sparkles }[] = [
		{
			title: 'The 12-Agent Crew',
			description: 'Nomi, Rena, Sora, Koda, Iris, and 7 everyday specialists — their Rust crates, tools, and approval boundaries.',
			tab: 'crew',
			icon: Sparkles,
		},
		{
			title: 'System Architecture',
			description: '48 backend crates, SvelteKit v2 frontend, Relay BaaS + Deno runtime, Nomi Desk, and Native KMP apps.',
			tab: 'architecture',
			icon: Cpu,
		},
		{
			title: 'UX & Design System',
			description: 'Code-first Design System v4, screenshot-captured /flows, OKLCH tokens, lint gates, and honesty rules.',
			tab: 'design',
			icon: Palette,
		},
		{
			title: 'AI Agent Fast-Boot',
			description: 'Copyable role starter briefs, harness setup, and live llms.txt / JSON endpoints synced with Team Wiki.',
			tab: 'agents',
			icon: Bot,
		},
	];

	const WORKSPACE_ICONS = [Terminal, Layers, Globe, Sparkles, Smartphone];
</script>

<div class="flex flex-col gap-14">
	<header class="flex flex-col gap-7">
		<div class="flex flex-col gap-2">
			<span class="text-caption font-medium text-text-3">Source brain · {BRAIN_BASELINE.version} ({BRAIN_BASELINE.stagingBranch})</span>
			<h1 class="text-display font-semibold tracking-display text-text">{PRODUCT_OVERVIEW.promise}</h1>
			<p class="max-w-170 text-body leading-relaxed text-text-2">
				{PRODUCT_OVERVIEW.positioning} {PRODUCT_OVERVIEW.audience}
			</p>
			{#if relatedWiki.length}
				<div class="flex flex-wrap items-center gap-2 pt-1">
					<span class="text-caption text-text-3">Deep dive in Wiki:</span>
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
		</div>

		<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
			{#each HERO_CARDS as card (card.title)}
				{@const CardIcon = card.icon}
				<button
					type="button"
					onclick={() => onSelectTab(card.tab)}
					class="group flex min-w-0 flex-col gap-3 rounded-lg border border-border bg-surface p-5 text-left transition-colors hover:border-border-strong"
				>
					<span class="inline-flex size-8 items-center justify-center rounded-md border border-border bg-bg text-text-2 transition-colors group-hover:text-text">
						<CardIcon size={18} strokeWidth={1.5} />
					</span>
					<div class="flex flex-col gap-1.5">
						<h2 class="text-ui font-semibold text-text">{card.title}</h2>
						<p class="text-caption leading-relaxed text-text-2">{card.description}</p>
					</div>
				</button>
			{/each}
		</div>
	</header>

	<section class="flex flex-col gap-6">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<div class="flex flex-col gap-1">
				<h2 class="text-heading font-semibold text-text">Explore by workspace</h2>
				<p class="text-ui text-text-2">Five active surfaces powering Nomi across web, native, BaaS, and internal ops.</p>
			</div>
			<button type="button" onclick={() => onSelectTab('architecture')} class="text-caption font-medium text-text-2 hover:text-text">
				Full architecture →
			</button>
		</div>

		<div class="grid gap-x-8 gap-y-7 sm:grid-cols-2 lg:grid-cols-3">
			{#each WORKSPACES as ws, idx (ws.path)}
				{@const WsIcon = WORKSPACE_ICONS[idx] ?? Cpu}
				<button type="button" onclick={() => onSelectTab('architecture')} class="group flex min-w-0 items-start gap-3.5 text-left">
					<span class="mt-0.5 inline-flex size-9 shrink-0 items-center justify-center rounded-md border border-border bg-surface text-text-2 transition-colors group-hover:border-border-strong group-hover:text-text">
						<WsIcon size={17} strokeWidth={1.5} />
					</span>
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<h3 class="text-ui font-semibold text-text group-hover:text-accent">{ws.name}</h3>
						<code class="font-mono text-label text-text-3">{ws.path}</code>
						<p class="line-clamp-3 text-caption leading-relaxed text-text-2">{ws.summary}</p>
					</div>
				</button>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-6 border-t border-border pt-12">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<div class="flex flex-col gap-1">
				<h2 class="text-heading font-semibold text-text">Explore the Crew</h2>
				<p class="text-ui text-text-2">12 specialist agents collaborating inside one thread, plus user-extensible personal crew.</p>
			</div>
			<button type="button" onclick={() => onSelectTab('crew')} class="text-caption font-medium text-text-2 hover:text-text">
				All 12 agents →
			</button>
		</div>

		<div class="grid gap-x-8 gap-y-6 sm:grid-cols-2 lg:grid-cols-3">
			{#each CREW_ROSTER.slice(0, 6) as member (member.id)}
				<button type="button" onclick={() => onSelectTab('crew')} class="group flex min-w-0 items-start gap-3.5 text-left">
					<span
						aria-hidden="true"
						class="mt-0.5 inline-flex size-9 shrink-0 items-center justify-center rounded-md font-mono text-ui font-semibold"
						style:background-color={`var(${member.bgVar})`}
						style:color={`var(${member.inkVar})`}
						style:border={`1px solid var(${member.colorVar})`}
					>
						{member.name.slice(0, 1)}
					</span>
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<div class="flex items-baseline gap-2">
							<h3 class="text-ui font-semibold text-text group-hover:text-accent">{member.name}</h3>
							<code class="font-mono text-label text-text-3">{member.agentType}</code>
						</div>
						<p class="line-clamp-2 text-caption leading-relaxed text-text-2">{member.role}</p>
					</div>
				</button>
			{/each}
		</div>
	</section>

	<section class="flex flex-col gap-6 border-t border-border pt-12">
		<aside class="flex items-start gap-3 rounded-lg border border-border border-l-2 border-l-warning bg-surface px-4 py-3.5">
			<span class="mt-0.5 shrink-0 text-warning"><ShieldAlert size={15} strokeWidth={1.5} /></span>
			<div class="flex min-w-0 flex-1 flex-col gap-1.5">
				<div class="flex flex-wrap items-baseline gap-2">
					<span class="text-ui font-semibold text-text">External stealth naming rule</span>
					<span class="font-mono text-label text-text-3">{PRODUCT_OVERVIEW.stealthRule.source}</span>
				</div>
				<p class="text-caption leading-relaxed text-text-2">{PRODUCT_OVERVIEW.stealthRule.rule}</p>
				<div class="mt-1 flex flex-wrap gap-1.5">
					{#each PRODUCT_OVERVIEW.stealthRule.forbiddenNames as name (name)}
						<code class="rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-label text-text">{name}</code>
					{/each}
				</div>
			</div>
		</aside>

		<div class="flex flex-col gap-3">
			<div class="flex flex-wrap items-baseline justify-between gap-2">
				<h2 class="text-heading font-semibold text-text">Domains & legal operator</h2>
				<span class="font-mono text-label text-text-3">{PRODUCT_OVERVIEW.operator.entity} · NIB {PRODUCT_OVERVIEW.operator.nib}</span>
			</div>

			<div class="overflow-x-auto rounded-lg border border-border">
				<table class="w-full min-w-140 text-ui">
					<thead>
						<tr class="border-b border-border bg-surface text-left font-mono text-label tracking-label text-text-3 uppercase">
							<th class="px-4 py-2.5 font-normal">Host</th>
							<th class="px-4 py-2.5 font-normal">Surface</th>
							<th class="px-4 py-2.5 font-normal">Access</th>
							<th class="px-4 py-2.5 font-normal">Role</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-border">
						{#each NOMI_DOMAINS as d (d.host)}
							<tr>
								<td class="px-4 py-3 font-mono text-caption font-medium whitespace-nowrap text-text">{d.host}</td>
								<td class="px-4 py-3 whitespace-nowrap text-text">{d.surface}</td>
								<td class="px-4 py-3 whitespace-nowrap font-mono text-label uppercase">
									<span class={d.visibility === 'internal' ? 'text-warning' : 'text-text-3'}>{d.visibility}</span>
								</td>
								<td class="px-4 py-3 text-caption leading-normal text-text-2">{d.notes}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</div>
	</section>
</div>
