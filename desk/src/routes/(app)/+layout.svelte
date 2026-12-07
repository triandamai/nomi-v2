<script lang="ts">
	import { onMount } from 'svelte';
	import { invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { BookOpen, CalendarCheck, CalendarDays, ChartColumn, Clapperboard, GitBranch, LayoutDashboard, Library, Lightbulb, ListChecks, LogOut, Megaphone, Menu, Plus, Rocket, Sparkles, Users, Wallet, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import NavGroupLabel from '$ds/navigation/NavGroupLabel.svelte';
	import NavItem from '$ds/navigation/NavItem.svelte';
	import { setRowStyle } from '$ds/navigation/rowStyle';
	import { weekStart, addDays } from '$lib/domain/dates';
	import { weekNeeds } from '$lib/domain/schedule';
	import PostPeek from '$lib/ui/PostPeek.svelte';
	import IdeaPeek from '$lib/ui/IdeaPeek.svelte';
	import ItemPeek from '$lib/ui/ItemPeek.svelte';
	import AgentPanel from '$lib/ui/AgentPanel.svelte';
	import Person from '$lib/ui/Person.svelte';
	import { openPost, ui } from '$lib/ui/client.svelte';
	import { attention } from '$lib/ui/ws';

	let { data, children } = $props();
	setRowStyle({ dense: true, icon: 'text-2' });

	const ws = $derived(data.ws);
	const meId = $derived(data.user.memberId);
	const path = $derived(page.url.pathname);
	const att = $derived(attention(ws).length);
	const myNeeds = $derived.by(() => {
		const me = ws.members.find((m) => m.id === meId);
		if (!me?.isFounder) return 0;
		const w = weekStart(ws.today);
		return weekNeeds(ws.posts, me.id, w, ws.settings.targets) + weekNeeds(ws.posts, me.id, addDays(w, 7), ws.settings.targets);
	});
	const ideasOpen = $derived(ws.ideas.filter((i) => i.status === 'open').length);
	const active = (href: string) => (href === '/' ? path === '/' : path.startsWith(href));
	const fullBleed = $derived(path.startsWith('/wiki') || path.startsWith('/brain'));

	// Everyone sees each other's changes: refresh when the tab comes back and every 30 seconds while it's open.
	onMount(() => {
		const refresh = () => document.visibilityState === 'visible' && !ui.peek && !ui.idea && !ui.item && !ui.agent && invalidate('desk:workspace');
		const t = setInterval(refresh, 30_000);
		document.addEventListener('visibilitychange', refresh);
		return () => {
			clearInterval(t);
			document.removeEventListener('visibilitychange', refresh);
		};
	});

	// Deep links from the activity feed: /calendar?post=12 opens that post.
	$effect(() => {
		const id = Number(page.url.searchParams.get('post'));
		if (id && !ui.peek) {
			const p = ws.posts.find((x) => x.id === id);
			if (p) openPost(p);
		}
	});
	$effect(() => {
		path;
		ui.navOpen = false;
	});

	function onkey(e: KeyboardEvent) {
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			ui.agent = !ui.agent;
			return;
		}
		const t = e.target as HTMLElement;
		if (t.closest('input, textarea, select, [contenteditable]') || e.metaKey || e.ctrlKey || e.altKey) return;
		if (e.key === 'n' && !ui.peek) {
			e.preventDefault();
			openPost(null, { ownerId: meId });
		}
	}
</script>

<svelte:window onkeydown={onkey} />

<div class="flex h-full min-h-0 bg-bg text-text">
	<!-- Sidebar -->
	<aside
		class={[
			'fixed inset-y-0 left-0 z-30 flex w-60 shrink-0 flex-col border-r border-border bg-bg transition-transform md:static md:translate-x-0',
			ui.navOpen ? 'translate-x-0 shadow-float' : '-translate-x-full',
		]}
		aria-label="Desk navigation"
	>
		<div class="flex h-12 items-center gap-2 px-3">
			<img src="/favicon.svg" alt="" class="size-5" />
			<span class="text-ui font-semibold tracking-wordmark">nomi</span><span class="text-ui text-text-3">desk</span>
			<span class="flex-1"></span>
			<span class="md:hidden"><IconButton icon={X} label="Close menu" variant="ghost" onclick={() => (ui.navOpen = false)} /></span>
		</div>
		<div class="px-2 pb-2">
			<button
				type="button"
				onclick={() => openPost(null, { ownerId: meId })}
				class="flex h-8 w-full items-center gap-2.5 rounded-sm border border-border-strong bg-surface px-2.5 text-ui text-text-2 hover:text-text"
			>
				<Plus size={16} strokeWidth={1.5} /><span class="flex-1 text-left">New post</span><kbd class="font-mono text-label text-text-3">N</kbd>
			</button>
			<button
				type="button"
				onclick={() => (ui.agent = true)}
				class="mt-1 flex h-8 w-full items-center gap-2.5 rounded-sm px-2.5 text-ui text-text-2 hover:bg-surface-2 hover:text-text"
			>
				<span class="inline-flex text-accent"><Sparkles size={16} strokeWidth={1.5} /></span><span class="flex-1 text-left">Ask Nomi</span><kbd class="font-mono text-label text-text-3">⌘K</kbd>
			</button>
		</div>
		<nav class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-2 pb-3">
			<NavItem href="/" icon={LayoutDashboard} label="Home" active={active('/')} count={att || undefined} />
			<NavItem href="/week" icon={CalendarCheck} label="My week" active={active('/week')} count={myNeeds || undefined} />
			<NavGroupLabel label="Content" />
			<NavItem href="/calendar" icon={CalendarDays} label="Calendar" active={active('/calendar')} />
			<NavItem href="/posts" icon={Clapperboard} label="Posts" active={active('/posts')} />
			<NavItem href="/ideas" icon={Lightbulb} label="Ideas" active={active('/ideas')} count={ideasOpen || undefined} />
			<NavItem href="/stats" icon={ChartColumn} label="Stats" active={active('/stats')} />
			<NavGroupLabel label="Launch" />
			<NavItem href="/plan" icon={ListChecks} label="Plan" active={active('/plan')} count={ws.items.filter((i) => i.status !== 'done').length || undefined} />
			<NavItem href="/branches" icon={GitBranch} label="Branches" active={active('/branches')} />
			<NavItem href="/releases" icon={Rocket} label="Releases" active={active('/releases')} />
			<NavItem href="/channels" icon={Megaphone} label="Channels" active={active('/channels')} />
			<NavItem href="/budget" icon={Wallet} label="Budget" active={active('/budget')} />
			<NavGroupLabel label="Workspace" />
			<NavItem href="/wiki" icon={Library} label="Wiki" active={active('/wiki')} />
			<NavItem href="/brain" icon={BookOpen} label="Source brain" active={active('/brain')} />
			<NavItem href="/team" icon={Users} label="Team" active={active('/team')} />
		</nav>
		<div class="flex items-center gap-2 border-t border-border px-3 py-2.5">
			<Person name={data.user.name} hideName size="md" />
			<div class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-ui font-medium">{data.user.name}</span>
				<span class="truncate text-caption text-text-3">{data.user.email}</span>
			</div>
			<form method="POST" action="/logout"><IconButton type="submit" icon={LogOut} label="Sign out" variant="ghost" /></form>
		</div>
	</aside>
	{#if ui.navOpen}<button type="button" aria-label="Close menu" class="fixed inset-0 z-20 bg-overlay md:hidden" onclick={() => (ui.navOpen = false)}></button>{/if}

	<!-- Page -->
	<div class="flex min-w-0 flex-1 flex-col">
		<div class="flex h-12 items-center gap-2 border-b border-border px-3 md:hidden">
			<IconButton icon={Menu} label="Open menu" variant="ghost" onclick={() => (ui.navOpen = true)} />
			<span class="text-ui font-semibold tracking-wordmark">nomi</span><span class="text-ui text-text-3">desk</span>
			<span class="flex-1"></span>
			{#if !fullBleed}
				<Button label="New" iconStart={Plus} variant="secondary" onclick={() => openPost(null, { ownerId: meId })} />
			{/if}
		</div>
		<main class={['min-h-0 flex-1', fullBleed ? 'overflow-hidden' : 'overflow-y-auto']}>
			{#if fullBleed}
				<div class="h-full min-h-0 w-full">
					{@render children()}
				</div>
			{:else}
				<div class="mx-auto w-full max-w-280 px-4 pt-6 pb-16 md:px-10 md:pt-10">
					{@render children()}
				</div>
			{/if}
		</main>
	</div>
</div>

<PostPeek />
<IdeaPeek />
<ItemPeek />
<AgentPanel />

{#if ui.toast}
	<div role="status" class="fixed bottom-5 left-1/2 z-50 -translate-x-1/2 rounded-sm bg-text px-3.5 py-2 text-ui text-bg shadow-float">{ui.toast}</div>
{/if}
