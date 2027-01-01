<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { tick } from 'svelte';
	import {
		BookOpen,
		CalendarDays,
		FolderKanban, GraduationCap,
		Hash,
		Inbox,
		Keyboard,
		LayoutDashboard,
		Library,
		ListChecks,
		Lock,
		MessageSquare,
		Moon,
		Palette,
		PanelLeft,
		Plus,
		Search,
		Settings,
		Sparkles,
		Sun,
		Users,
	} from '@lucide/svelte';
	import { channelDisplayName, messageSnippet } from '$lib/domain/chat';
	import type { ChatMessage } from '$lib/domain/types';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import { chatUi, getPreferredChatHref } from './chat/chat.svelte';
	import { openIssue, openNewIssue, openPost, toggleSidebar, ui } from './client.svelte';
	import { themeState, toggleDeskTheme } from './theme.svelte';
	import type { Workspace } from './ws';
	import ProjectIcon from './pm/ProjectIcon.svelte';
	import StatusIcon from './pm/StatusIcon.svelte';

	const ws = $derived(page.data.ws as Workspace);
	const pm = $derived(page.data.pm as ProjectsWorkspace);
	const meId = $derived(page.data.user?.memberId ?? null);

	let q = $state('');
	let activeIdx = $state(0);
	let inputEl = $state<HTMLInputElement>();
	let chatHits = $state<ChatMessage[]>([]);
	let searchTimer: ReturnType<typeof setTimeout> | undefined;

	$effect(() => {
		const term = q.trim();
		clearTimeout(searchTimer);
		if (!ui.palette || term.length < 2) {
			chatHits = [];
			return;
		}
		searchTimer = setTimeout(() => {
			void fetch(`/api/chat/search?q=${encodeURIComponent(term)}&limit=6`)
				.then((r) => (r.ok ? r.json() : { messages: [] }))
				.then((j: { messages: ChatMessage[] }) => (chatHits = j.messages ?? []))
				.catch(() => (chatHits = []));
		}, 180);
	});

	type PaletteItem = {
		id: string;
		group: string;
		label: string;
		meta?: string;
		shortcut?: string;
		kind: 'action' | 'nav' | 'project' | 'issue';
		icon?: any;
		project?: ProjectsWorkspace['projects'][number];
		issue?: ProjectsWorkspace['issues'][number];
		run: () => void;
	};

	function close() {
		ui.palette = false;
		q = '';
		activeIdx = 0;
	}

	const items = $derived.by((): PaletteItem[] => {
		const term = q.trim().toLowerCase();
		const out: PaletteItem[] = [];

		const actions: PaletteItem[] = [
			{ id: 'act-issue', group: 'Actions', label: 'Create new issue', shortcut: 'N', kind: 'action', icon: Plus, run: () => { close(); openNewIssue({ projectId: pm?.projects[0]?.id }); } },
			{ id: 'act-project', group: 'Actions', label: 'Create new project', shortcut: 'P', kind: 'action', icon: FolderKanban, run: () => { close(); ui.newProject = true; } },
			{ id: 'act-channel', group: 'Actions', label: 'Create new chat channel', kind: 'action', icon: Hash, run: () => { close(); chatUi.newChannelModal = true; } },
			{ id: 'act-dm', group: 'Actions', label: 'New direct message', kind: 'action', icon: MessageSquare, run: () => { close(); chatUi.newDmModal = true; } },
			{ id: 'act-post', group: 'Actions', label: 'Create new social post', kind: 'action', icon: Plus, run: () => { close(); openPost(null, { ownerId: meId }); } },
			{ id: 'act-nomi', group: 'Actions', label: 'Ask Nomi AI assistant', meta: 'Plan, draft, analyze', kind: 'action', icon: Sparkles, run: () => { close(); ui.agent = true; } },
			{ id: 'act-sidebar', group: 'Actions', label: ui.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar', shortcut: '[', kind: 'action', icon: PanelLeft, run: () => { close(); toggleSidebar(); } },
			{ id: 'act-theme', group: 'Actions', label: themeState.current === 'dark' ? 'Switch to light theme' : 'Switch to dark theme', shortcut: '⌘⇧L', kind: 'action', icon: themeState.current === 'dark' ? Sun : Moon, run: () => { close(); toggleDeskTheme(); } },
			{ id: 'act-keys', group: 'Actions', label: 'Keyboard shortcuts', shortcut: '?', kind: 'action', icon: Keyboard, run: () => { close(); ui.shortcuts = true; } },
		];

		const navs: PaletteItem[] = [
			{ id: 'nav-home', group: 'Go to', label: 'Home', shortcut: 'G H', kind: 'nav', icon: LayoutDashboard, run: () => { close(); goto('/'); } },
			{ id: 'nav-chat', group: 'Go to', label: 'Team Chat', shortcut: '⌘⇧M', kind: 'nav', icon: MessageSquare, run: () => { close(); goto(getPreferredChatHref()); } },
			{ id: 'nav-inbox', group: 'Go to', label: 'Inbox', shortcut: 'G I', kind: 'nav', icon: Inbox, run: () => { close(); goto('/inbox'); } },
			{ id: 'nav-mywork', group: 'Go to', label: 'My Work', shortcut: 'G T', kind: 'nav', icon: ListChecks, run: () => { close(); goto('/my-work'); } },
			{ id: 'nav-projects', group: 'Go to', label: 'Projects directory', shortcut: 'G P', kind: 'nav', icon: FolderKanban, run: () => { close(); goto('/projects'); } },
			{ id: 'nav-issues', group: 'Go to', label: 'All Issues', shortcut: 'G L', kind: 'nav', icon: ListChecks, run: () => { close(); goto('/issues'); } },
			{ id: 'nav-cal', group: 'Go to', label: 'Unified Calendar', shortcut: 'G C', kind: 'nav', icon: CalendarDays, run: () => { close(); goto('/calendar'); } },
			{ id: 'nav-learn', group: 'Go to', label: 'Learn', kind: 'nav', icon: GraduationCap, run: () => { close(); goto('/learn'); } },
			{ id: 'nav-wiki', group: 'Go to', label: 'Team Wiki', shortcut: 'G W', kind: 'nav', icon: Library, run: () => { close(); goto('/wiki'); } },
			{ id: 'nav-brain', group: 'Go to', label: 'Source Brain', shortcut: 'G B', kind: 'nav', icon: BookOpen, run: () => { close(); goto('/brain'); } },
			{ id: 'nav-sora-labs', group: 'Go to', label: 'Sora Labs', shortcut: 'G D', kind: 'nav', icon: Palette, run: () => { close(); goto('/sora-labs'); } },
			{ id: 'nav-team', group: 'Go to', label: 'Team', shortcut: 'G M', kind: 'nav', icon: Users, run: () => { close(); goto('/team'); } },
			{ id: 'nav-settings', group: 'Go to', label: 'Settings', shortcut: 'G S', kind: 'nav', icon: Settings, run: () => { close(); goto('/settings'); } },
		];

		const matchingChannels = (chatUi.overview.channels ?? [])
			.filter((c) => {
				const name = channelDisplayName(c, ws?.members ?? [], meId).toLowerCase();
				return !term || name.includes(term) || (c.topic ?? '').toLowerCase().includes(term);
			})
			.slice(0, term ? 6 : 4);
		for (const c of matchingChannels) {
			const name = channelDisplayName(c, ws?.members ?? [], meId);
			out.push({
				id: `chat-ch-${c.id}`,
				group: 'Chat channels',
				label: c.kind === 'public' || c.kind === 'private' ? `#${name}` : name,
				meta: c.unreadCount > 0 ? `${c.unreadCount} unread` : c.topic || undefined,
				kind: 'nav',
				icon: c.kind === 'private' ? Lock : c.kind === 'public' ? Hash : MessageSquare,
				run: () => {
					close();
					goto(`/chat/${c.id}`);
				},
			});
		}

		for (const m of chatHits) {
			const ch = chatUi.overview.channels.find((c) => c.id === m.channelId);
			const chName = ch ? (ch.kind === 'public' || ch.kind === 'private' ? `#${ch.name}` : channelDisplayName(ch, ws?.members ?? [], meId)) : 'Chat';
			out.push({
				id: `chat-msg-${m.id}`,
				group: 'Chat messages',
				label: messageSnippet(m.body, m.attachments.length),
				meta: chName,
				kind: 'nav',
				icon: MessageSquare,
				run: () => {
					close();
					goto(`/chat/${m.channelId}${m.parentId ? `?thread=${m.parentId}` : ''}`);
				},
			});
		}

		const matchingProjects = (pm?.projects ?? [])
			.filter((p) => !p.archived && (!term || `${p.key} ${p.name}`.toLowerCase().includes(term)))
			.slice(0, 6);
		for (const p of matchingProjects) {
			out.push({
				id: `proj-${p.id}`,
				group: 'Projects',
				label: p.name,
				meta: p.key,
				kind: 'project',
				project: p,
				run: () => {
					close();
					goto(`/projects/${p.key}`);
				},
			});
		}

		const matchingIssues = (pm?.issues ?? [])
			.filter((i) => !i.archived && (!term ? true : `${i.key} ${i.title} ${i.labels.join(' ')}`.toLowerCase().includes(term)))
			.slice(0, term ? 10 : 5);
		for (const i of matchingIssues) {
			out.push({
				id: `iss-${i.id}`,
				group: term ? 'Issues' : 'Recent issues',
				label: i.title,
				meta: i.key,
				kind: 'issue',
				issue: i,
				run: () => {
					close();
					openIssue(i.id);
				},
			});
		}

		for (const a of actions) {
			if (!term || `${a.label} ${a.meta ?? ''}`.toLowerCase().includes(term)) out.push(a);
		}
		for (const n of navs) {
			if (!term || n.label.toLowerCase().includes(term)) out.push(n);
		}
		return out;
	});

	$effect(() => {
		q;
		activeIdx = 0;
	});

	function modal(d: HTMLDialogElement) {
		d.showModal();
		tick().then(() => inputEl?.focus());
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			activeIdx = items.length ? (activeIdx + 1) % items.length : 0;
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			activeIdx = items.length ? (activeIdx - 1 + items.length) % items.length : 0;
		} else if (e.key === 'Enter' && items[activeIdx]) {
			e.preventDefault();
			items[activeIdx].run();
		}
	}
</script>

{#if ui.palette}
	<dialog
		use:modal
		aria-label="Command palette"
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto mt-[12vh] w-[min(600px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<div class="flex items-center gap-2.5 border-b border-border px-3.5 py-2.5">
			<Search size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
			<input
				bind:this={inputEl}
				bind:value={q}
				onkeydown={onKey}
				placeholder="Search issues (KAN-44), channels, messages, or commands…"
				class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3"
			/>
			<kbd class="rounded-xs border border-border px-1.5 py-0.5 font-mono text-label text-text-3">ESC</kbd>
		</div>

		<div class="max-h-[55vh] overflow-y-auto p-1.5">
			{#each items as item, idx (item.id)}
				{@const prevGroup = idx > 0 ? items[idx - 1].group : null}
				{#if item.group !== prevGroup}
					<div class="px-2.5 pt-2 pb-1 font-mono text-label tracking-label text-text-3 uppercase">{item.group}</div>
				{/if}
				<button
					type="button"
					onmouseenter={() => (activeIdx = idx)}
					onclick={item.run}
					class={[
						'flex w-full items-center gap-2.5 rounded-sm px-2.5 py-2 text-left text-ui transition-colors',
						activeIdx === idx ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2/60 hover:text-text',
					]}
				>
					{#if item.kind === 'project' && item.project}
						<ProjectIcon icon={item.project.icon} color={item.project.color} size="xs" />
					{:else if item.kind === 'issue' && item.issue}
						<StatusIcon status={item.issue.status} size={14} />
					{:else if item.icon}
						{@const Icon = item.icon}
						<Icon size={14} strokeWidth={1.75} class="shrink-0 text-text-3" />
					{/if}
					{#if item.kind === 'issue' && item.meta}
						<span class="shrink-0 font-mono text-caption text-text-3 whitespace-nowrap">{item.meta}</span>
					{/if}
					<span class="min-w-0 flex-1 truncate">{item.label}</span>
					{#if item.kind !== 'issue' && item.meta}
						<span class="shrink-0 font-mono text-label text-text-3">{item.meta}</span>
					{/if}
					{#if item.shortcut}
						<kbd class="shrink-0 rounded-xs border border-border bg-bg px-1.5 py-0.5 font-mono text-label text-text-3">{item.shortcut}</kbd>
					{/if}
				</button>
			{:else}
				<p class="px-4 py-8 text-center text-caption text-text-3">No matching issues, projects, or commands for “{q}”.</p>
			{/each}
		</div>

		<div class="flex items-center justify-between border-t border-border px-3.5 py-2 text-label text-text-3">
			<span>↑↓ navigate · ↵ select</span>
			<button
				type="button"
				onclick={() => { close(); ui.agent = true; }}
				class="inline-flex items-center gap-1.5 text-accent hover:underline"
			>
				<Sparkles size={12} /> Ask Nomi AI instead
			</button>
		</div>
	</dialog>
{/if}
