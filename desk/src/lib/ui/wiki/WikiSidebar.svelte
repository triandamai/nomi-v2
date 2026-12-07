<script lang="ts">
	import { ArrowUpRight, BookOpen, Bot, Compass, Home, Lock, ShieldCheck, Terminal } from '@lucide/svelte';
	import type { WikiPage } from '$lib/domain/types';
	import { WIKI_SPACES, filterWikiPages, sortWikiPages, type WikiAudienceFilter } from '$lib/domain/wiki';

	let {
		pages,
		activeSlug = '',
		audience = $bindable<WikiAudienceFilter>('all'),
		canEditWiki,
		canManageAccess,
		onManageAccess,
		onNavigate,
	}: {
		pages: WikiPage[];
		activeSlug?: string;
		audience?: WikiAudienceFilter;
		canEditWiki: boolean;
		canManageAccess: boolean;
		onManageAccess: () => void;
		onNavigate?: () => void;
	} = $props();

	const visible = $derived(sortWikiPages(filterWikiPages(pages, audience)));

	const TOP_LINKS = [
		{ label: 'Home', href: '/wiki', icon: Home, match: (slug: string) => !slug },
		{ label: 'Getting started', href: '/wiki/welcome-to-nomi', icon: Compass, match: () => false },
		{ label: 'Meet the Crew', href: '/wiki/meet-the-crew', icon: BookOpen, match: () => false },
		{ label: 'System Architecture', href: '/wiki/system-architecture', icon: Terminal, match: () => false },
		{ label: 'AI Agent Fast-Boot', href: '/brain?tab=agents', icon: Bot, match: () => false },
	];
</script>

<div class="flex h-full min-h-0 flex-col">
	<nav class="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-3 py-4" aria-label="Wiki navigation">
		<div class="flex flex-col gap-0.5">
			{#each TOP_LINKS as item (item.href)}
				{@const LinkIcon = item.icon}
				{@const isCurrent = item.match(activeSlug)}
				<a
					href={item.href}
					onclick={() => onNavigate?.()}
					aria-current={isCurrent ? 'page' : undefined}
					class={[
						'flex h-8 items-center gap-2.5 rounded-sm px-2.5 text-ui transition-colors',
						isCurrent ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text',
					]}
				>
					<span class={isCurrent ? 'text-text' : 'text-text-3'}><LinkIcon size={15} strokeWidth={1.5} /></span>
					<span class="truncate">{item.label}</span>
				</a>
			{/each}
		</div>

		<div class="flex items-center gap-1 px-1">
			{#each [
				{ id: 'all', label: 'All' },
				{ id: 'non-technical', label: 'Non-tech' },
				{ id: 'technical', label: 'Tech' },
			] as opt (opt.id)}
				<button
					type="button"
					onclick={() => (audience = opt.id as WikiAudienceFilter)}
					class={[
						'flex-1 rounded-sm px-1.5 py-1 font-mono text-label whitespace-nowrap transition-colors',
						audience === opt.id ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text',
					]}
				>
					{opt.label}
				</button>
			{/each}
		</div>

		{#each WIKI_SPACES as space (space.id)}
			{@const chapters = visible.filter((p) => p.space === space.id)}
			{#if chapters.length}
				<div class="flex flex-col gap-1">
					<div class="px-2.5 pb-1 text-caption font-medium text-text-3">{space.label}</div>
					<div class="flex flex-col gap-0.5">
						{#each chapters as chapter (chapter.slug)}
							{@const isCurrent = activeSlug === chapter.slug}
							<a
								href="/wiki/{chapter.slug}"
								onclick={() => onNavigate?.()}
								aria-current={isCurrent ? 'page' : undefined}
								class={[
									'relative flex min-h-8 items-center rounded-sm px-2.5 py-1.5 text-ui transition-colors',
									isCurrent
										? 'bg-surface-2 font-medium text-text before:absolute before:inset-y-1.5 before:left-0 before:w-0.5 before:rounded-full before:bg-text'
										: 'text-text-2 hover:bg-surface-2 hover:text-text',
								]}
							>
								<span class="truncate">{chapter.title}</span>
							</a>
						{/each}
					</div>
				</div>
			{/if}
		{/each}
	</nav>

	<div class="flex flex-col gap-1 border-t border-border p-3 text-caption">
		{#if !canEditWiki}
			<div class="flex items-center gap-2 px-2 py-1 text-text-3">
				<Lock size={13} strokeWidth={1.5} />
				<span>Read-only access</span>
			</div>
		{/if}
		{#if canManageAccess}
			<button
				type="button"
				onclick={onManageAccess}
				class="flex items-center gap-2 rounded-sm px-2 py-1.5 text-text-2 hover:bg-surface-2 hover:text-text lg:hidden"
			>
				<ShieldCheck size={13} strokeWidth={1.5} />
				<span>Permissions</span>
			</button>
		{/if}
		<a href="/brain" onclick={() => onNavigate?.()} class="flex items-center justify-between rounded-sm px-2 py-1.5 text-text-2 hover:bg-surface-2 hover:text-text">
			<span>Source brain</span>
			<ArrowUpRight size={13} strokeWidth={1.5} />
		</a>
	</div>
</div>
