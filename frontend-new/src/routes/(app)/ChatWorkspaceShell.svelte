<script lang="ts">
	import type { Snippet } from 'svelte';
	import {
		Bot,
		FolderPlus,
		House,
		Inbox,
		Layers,
		MessageCircle,
		MessageSquare,
		Moon,
		PanelLeft,
		Pencil,
		Pin,
		PinOff,
		Plus,
		Search,
		Settings,
		SquarePen,
		Sun,
		Trash2,
		X,
	} from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import type { Recent } from '$lib/adapters/shell';
	import type { CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/agentShapes';
	import { chatHeader } from '$lib/chat/header.svelte';
	import {
		GROUPS_CHANGED_EVENT,
		allBoundDmSessionIds,
		findDmRecentWithServer,
		forgetAgentDmSession,
		getMergedGroupChats,
		getPinnedAgents,
		getPinnedGroups,
		renameGroupChat,
		togglePinnedAgent,
		togglePinnedGroup,
	} from '$lib/chat/dmThreads';
	import { toasts } from '$lib/toasts';
	import { getThemeContext } from '$lib/themeContext';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { searchGroups, type SearchGroup, type SearchHit } from '$lib/search';
	import type { Theme } from '$lib/theme';
	import '$lib/ui/tokens.css';
	import AppShell from '$lib/ui/shells/AppShell.svelte';
	import PlanCard from '$lib/ui/blocks/PlanCard.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import NewAgentDialog from './NewAgentDialog.svelte';
	import CustomAgentDialog, { type ManagedAgent } from './CustomAgentDialog.svelte';
	import MobileDrawer, { type DrawerCrewEntry, type DrawerGroupEntry, type DrawerWorkspace } from './MobileDrawer.svelte';
	import {
		applyRubberBand,
		BUTTON_SPRING,
		DRAG_SPRING,
		shouldOpenDrawer,
		stepSpring,
	} from './drawerSpring';
	import { setMobileDrawer } from './mobileDrawer';

	type UsageSummary = {
		card: { plan: string; used: number; caption: string };
		meter: { share: string; resets: string };
	} | null;

	type CrewMember = {
		agent?: CrewId;
		look?: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		agentType?: string;
		isOwn?: boolean;
		name: string;
		role: string;
		state?: string;
	};

	type Props = {
		theme: Theme;
		personName?: string;
		recents: Recent[];
		unread?: number;
		usage?: UsageSummary;
		crew?: CrewMember[];
		streaming?: boolean;
		showBottomBar?: boolean;
		railOpen?: boolean;
		searchOpen?: boolean;
		drawerOpen?: boolean;
		crewScope?: 'all' | 'active';
		onNewChat?: () => void;
		topbar?: Snippet;
		children: Snippet;
	};

	const CORE_CREW: CrewId[] = ['nomi', 'koda', 'dana', 'sora', 'kala'];

	let {
		theme,
		personName = '',
		recents = [],
		unread = 0,
		usage = null,
		crew = [],
		streaming = false,
		showBottomBar: _showBottomBar = false,
		railOpen = $bindable(true),
		searchOpen = $bindable(false),
		drawerOpen = $bindable(false),
		crewScope = 'all',
		onNewChat,
		topbar,
		children,
	}: Props = $props();

	const themeCtx = getThemeContext();
	const header = chatHeader();
	setMobileDrawer({
		get isOpen() {
			return drawerOpen;
		},
		get unread() {
			return unread;
		},
		open: () => (drawerOpen = true),
		close: () => (drawerOpen = false),
		toggle: () => (drawerOpen = !drawerOpen),
	});
	let rootEl = $state<HTMLDivElement>();
	let canvasEl = $state<HTMLDivElement>();
	let veilEl = $state<HTMLDivElement>();
	let drawerPanelEl = $state<HTMLElement>();

	let drawerX = 0;
	let drawerVel = 0;
	let drawerRaf = 0;
	let drawerTarget = 0;
	let drawerSpringCfg = BUTTON_SPRING;
	let drawerLastFrame = 0;
	let lastSyncedOpen = false;

	let gPointerId = -1;
	let gTouchId: number | null = null;
	let gStartX = 0;
	let gStartY = 0;
	let gLastX = 0;
	let gLastTime = 0;
	let gLockOffsetX = 0;
	let gStartPos = 0;
	let gWasOpen = false;
	let gAxis: 'x' | 'y' | null = null;
	let gDragging = false;
	let gVel = 0;
	let gSuppressClickUntil = 0;
	let railQuery = $state('');
	let railFilter = $state<'all' | 'active'>('all');
	let plusOpen = $state(false);
	let newAgentOpen = $state(false);
	let managedAgent = $state<ManagedAgent | null>(null);
	let manageOpen = $state(false);
	let manageConfirmDelete = $state(false);
	let manageSessionId = $state<string | null>(null);
	let pinnedKeys = $state<string[]>(getPinnedAgents());
	let pinnedGroupIds = $state<string[]>(getPinnedGroups());
	let ctxMenu = $state<{
		x: number;
		y: number;
		member: CrewMember;
		dmKey: string;
		href: string;
		dmId: string;
	} | null>(null);
	let groupCtxMenu = $state<{
		x: number;
		y: number;
		group: { id: string; name: string; href: string };
	} | null>(null);
	let renameGroupOpen = $state(false);
	let renameGroupTarget = $state<{ id: string; name: string } | null>(null);
	let renameGroupValue = $state('');
	let renameGroupInput = $state<HTMLInputElement>();
	let deleteGroupOpen = $state(false);
	let deleteGroupTarget = $state<{ id: string; name: string } | null>(null);
	let groupActionBusy = $state(false);
	let searchQuery = $state('');
	let searchResults = $state<SearchGroup[] | null>(null);
	let searching = $state(false);
	let searchFailed = $state(false);
	let searchInput = $state<HTMLInputElement>();
	let searchTimer: ReturnType<typeof setTimeout> | undefined;

	const currentTheme = $derived<Theme>(themeCtx?.theme ?? theme);
	const resolvedTheme = $derived<'dark' | 'light'>(
		currentTheme === 'light' || currentTheme === 'dark'
			? currentTheme
			: browser && window.matchMedia('(prefers-color-scheme: light)').matches
				? 'light'
				: 'dark',
	);

	const initials = $derived(
		personName
			.split(/\s+/)
			.filter(Boolean)
			.slice(0, 2)
			.map((p) => p.charAt(0).toUpperCase())
			.join('') || 'N',
	);

	const path = $derived(page.url.pathname);
	const activeCrewQuery = $derived(page.url.searchParams.get('crew'));
	const activeAgentQuery = $derived(page.url.searchParams.get('agent'));
	const leaving = $derived(new Set(header.leaving.map((id) => `/chat/${id}`)));
	const visibleRecents = $derived(
		recents
			.filter((item) => !leaving.has(item.href))
			.filter((item) => {
				if (!railQuery.trim()) return true;
				const q = railQuery.trim().toLowerCase();
				const title = header.shown(item.href.split('/').pop() ?? '', 'title', item.title);
				return title.toLowerCase().includes(q);
			}),
	);

	const validChatIds = $derived(
		new Set(
			recents
				.filter((item) => item.kind === 'chat' && item.href.startsWith('/chat/'))
				.map((item) => item.href.slice('/chat/'.length)),
		),
	);
	let groupTick = $state(0);
	$effect(() => {
		if (!browser) return;
		const onGroupsChanged = () => {
			groupTick += 1;
			pinnedGroupIds = getPinnedGroups();
		};
		window.addEventListener(GROUPS_CHANGED_EVENT, onGroupsChanged);
		return () => window.removeEventListener(GROUPS_CHANGED_EVENT, onGroupsChanged);
	});

	const boundDmIds = $derived(allBoundDmSessionIds(validChatIds));
	const mergedGroups = $derived.by(() => {
		void groupTick;
		return getMergedGroupChats(recents, crew);
	});
	const groupIds = $derived(new Set(mergedGroups.map((g) => g.id)));
	const groupChats = $derived.by(() => {
		const q = railQuery.trim().toLowerCase();
		const pinnedSet = new Set(pinnedGroupIds);
		const mapped = mergedGroups
			.map((group) => {
				const recent = recents.find((r) => r.href === `/chat/${group.id}`);
				const rawTitle = recent ? header.shown(group.id, 'title', recent.title).trim() : '';
				const fallbackPreview = group.memberNames?.length ? group.memberNames.join(', ') : 'Group chat';
				const preview =
					!rawTitle || rawTitle.toLowerCase() === group.name.trim().toLowerCase()
						? fallbackPreview
						: rawTitle;
				const isPinned = pinnedSet.has(group.id) || Boolean(recent?.pinned);
				const isWorking = Boolean(recent?.working);
				return {
					...group,
					href: `/chat/${group.id}`,
					when: recent?.when ?? '',
					preview,
					isPinned,
					isWorking,
				};
			})
			.filter((group) => !leaving.has(group.href))
			.filter((group) => (railFilter === 'active' ? group.isWorking : true))
			.filter((group) => !q || group.name.toLowerCase().includes(q) || group.preview.toLowerCase().includes(q));
		return [
			...mapped.filter((group) => group.isPinned),
			...mapped.filter((group) => !group.isPinned),
		];
	});
	const uniqueBy = <T, K>(list: T[], keyOf: (item: T) => K): T[] => {
		const seen = new Set<K>();
		const out: T[] = [];
		for (const item of list) {
			const key = keyOf(item);
			if (seen.has(key)) continue;
			seen.add(key);
			out.push(item);
		}
		return out;
	};
	const projectRecents = $derived(
		uniqueBy(
			visibleRecents.filter((item) => item.kind === 'project' && (railFilter === 'active' ? Boolean(item.working) : true)),
			(item) => item.href,
		),
	);
	const searchChatMatches = $derived(
		railQuery.trim()
			? uniqueBy(
					visibleRecents.filter((item) => item.kind !== 'project'),
					(item) => item.href,
				)
			: [],
	);
	const fallbackNomiDm = $derived(
		recents.find((item) => {
			if (item.kind !== 'chat' || leaving.has(item.href)) return false;
			const sid = item.href.slice('/chat/'.length);
			if (boundDmIds.has(sid) || groupIds.has(sid)) return false;
			if (item.agents?.length && !item.agents.includes('chitchat')) return false;
			return true;
		}) ?? null,
	);

	const allCrewEntries = $derived.by(() => {
		const seenNames = new Set<string>();
		const seenDmKeys = new Set<string>();
		const ordered: CrewMember[] = [];
		const byId = new Map<string, CrewMember>();
		for (const member of crew) {
			if (member.agent && !byId.has(member.agent)) byId.set(member.agent, member);
		}
		for (const id of CORE_CREW) {
			const match = byId.get(id);
			if (match) {
				ordered.push(match);
				seenNames.add(match.name.toLowerCase());
				seenDmKeys.add(id.toLowerCase());
			}
		}
		for (const member of crew) {
			if (member.agent) continue;
			const key = member.name.toLowerCase();
			if (seenNames.has(key) || seenDmKeys.has(key)) continue;
			ordered.push(member);
			seenNames.add(key);
			seenDmKeys.add(key);
		}
		const pinnedSet = new Set(pinnedKeys);
		const entries = ordered
			.map((member) => {
				const isCustom = !member.agent;
				const id = member.agent ?? member.look ?? 'koda';
				const dmKey = isCustom ? member.name : id;
				const dmRecent =
					findDmRecentWithServer(dmKey, recents, crew, groupIds) ??
					(id === 'nomi' && !isCustom ? fallbackNomiDm : null);
				const dmId = dmRecent?.href.startsWith('/chat/') ? dmRecent.href.slice('/chat/'.length) : '';
				const dmTitle = dmRecent ? header.shown(dmId, 'title', dmRecent.title) : null;
				const href = dmRecent
					? dmRecent.href
					: isCustom
						? `/chat/new?agent=${encodeURIComponent(member.name)}`
						: `/chat/new?crew=${id}`;
				const active = dmRecent
					? path === dmRecent.href
					: isCustom
						? path === '/chat/new' && activeAgentQuery === member.name
						: path === '/chat/new' && activeCrewQuery === id;
				const isPinned = pinnedSet.has(dmKey.toLowerCase()) || Boolean(dmRecent?.pinned);
				const isWorking = Boolean(member.state || dmRecent?.working);
				return { member, isCustom, id, dmKey, dmRecent, dmId, dmTitle, href, active, isPinned, isWorking };
			})
			.filter((entry) => !(entry.dmRecent && leaving.has(entry.dmRecent.href)));
		return [...entries.filter((e) => e.isPinned), ...entries.filter((e) => !e.isPinned)];
	});

	const directCrewEntries = $derived.by(() => {
		const q = railQuery.trim().toLowerCase();
		return allCrewEntries.filter((entry) => {
			if (railFilter === 'active' && !entry.isWorking) return false;
			if (crewScope === 'active' && !q && !entry.dmRecent && !entry.isWorking) return false;
			if (!q) return true;
			return (
				entry.member.name.toLowerCase().includes(q) ||
				entry.member.role.toLowerCase().includes(q) ||
				(entry.dmTitle ? entry.dmTitle.toLowerCase().includes(q) : false)
			);
		});
	});

	const drawerWorkspaces = $derived(
		uniqueBy(
			((page.data.workspaces as DrawerWorkspace[] | undefined) ?? []).map((ws) => ({
				id: ws.id,
				name: ws.name,
				chosen: ws.chosen,
			})),
			(ws) => ws.id,
		),
	);
	const activeWorkspaceName = $derived(
		(page.data.projectsWorkspace as { name?: string } | undefined)?.name ??
			drawerWorkspaces.find((w) => w.chosen)?.name ??
			'Personal',
	);
	const drawerGroups = $derived<DrawerGroupEntry[]>(
		groupChats.map((group) => ({
			id: group.id,
			name: group.name,
			href: group.href,
			when: group.when,
			preview: group.preview,
			isPinned: group.isPinned,
			isWorking: group.isWorking,
			members: group.agents.slice(0, 3).map((agentId, idx) => {
				const mName = group.memberNames?.[idx] ?? '';
				const match = crew.find(
					(c) => (mName && c.name.toLowerCase() === mName.toLowerCase()) || c.agent === agentId,
				);
				return {
					agent: match?.agent ?? match?.look ?? agentId,
					shape: match?.shape,
					tone: match?.tone,
					name: match?.name ?? mName ?? agentId,
				};
			}),
		})),
	);
	const drawerProjects = $derived(
		projectRecents.map((item) => ({
			href: item.href,
			title: header.shown(item.href.split('/').pop() ?? '', 'title', item.title),
			when: item.when ?? '',
		})),
	);

	async function chooseDrawerWorkspace(id: string) {
		const name = drawerWorkspaces.find((w) => w.id === id)?.name ?? '';
		const res = await fetch('/preferences/project-org', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ org_id: id }),
		}).catch(() => null);
		if (!res?.ok) {
			toasts.show({ kind: 'error', title: m.workspace_choose_failed() });
			return;
		}
		await Promise.all([invalidate('app:shell'), invalidate('app:projects')]);
		if (name) toasts.show({ kind: 'success', title: m.workspace_chosen({ name }) });
	}

	function togglePinCrewEntry(entry: DrawerCrewEntry) {
		const wasPinned = entry.isPinned;
		const nextPinned = !wasPinned;
		if (pinnedKeys.includes(entry.dmKey.toLowerCase()) !== nextPinned) {
			pinnedKeys = togglePinnedAgent(entry.dmKey);
		}
		if (entry.dmId) {
			void fetch(`/chat/${entry.dmId}/api/session`, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ pinned: nextPinned }),
			})
				.then((res) => {
					if (res.ok) void invalidate('app:shell');
				})
				.catch(() => undefined);
		}
		toasts.show({ kind: 'success', title: wasPinned ? `Unpinned ${entry.member.name}` : `Pinned ${entry.member.name}` });
	}

	function editCrewEntry(entry: DrawerCrewEntry, confirmDelete: boolean) {
		if (!entry.member.isOwn || !entry.member.agentType) return;
		managedAgent = {
			agentType: entry.member.agentType,
			name: entry.member.name,
			role: entry.member.role,
			look: entry.member.look ?? 'koda',
			shape: entry.member.shape,
			tone: entry.member.tone,
		};
		manageSessionId = entry.dmId || null;
		manageConfirmDelete = confirmDelete;
		manageOpen = true;
	}

	function togglePinGroupEntry(group: DrawerGroupEntry) {
		const wasPinned = group.isPinned;
		const nextPinned = !wasPinned;
		if (pinnedGroupIds.includes(group.id) !== nextPinned) {
			pinnedGroupIds = togglePinnedGroup(group.id);
		}
		if (header.sessionId === group.id) header.pinned = nextPinned;
		void fetch(`/chat/${group.id}/api/session`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ pinned: nextPinned }),
		})
			.then((res) => {
				if (res.ok) void invalidate('app:shell');
			})
			.catch(() => undefined);
		toasts.show({ kind: 'success', title: wasPinned ? `Unpinned ${group.name}` : `Pinned ${group.name}` });
	}

	function renameGroupEntry(group: DrawerGroupEntry) {
		renameGroupTarget = { id: group.id, name: group.name };
		renameGroupValue = group.name;
		renameGroupOpen = true;
		requestAnimationFrame(() => {
			renameGroupInput?.focus();
			renameGroupInput?.select();
		});
	}

	function deleteGroupEntry(group: DrawerGroupEntry) {
		deleteGroupTarget = { id: group.id, name: group.name };
		deleteGroupOpen = true;
	}

	function drawerWidth(): number {
		if (!browser) return 304;
		return drawerPanelEl?.offsetWidth || Math.min(window.innerWidth * 0.82, 304);
	}

	function stopDrawerSpring() {
		if (drawerRaf) {
			cancelAnimationFrame(drawerRaf);
			drawerRaf = 0;
		}
		drawerLastFrame = 0;
	}

	function paintDrawer(x: number, isActive: boolean, allowVeilClick: boolean) {
		if (!canvasEl || !drawerPanelEl || !veilEl) return;
		if (!browser || window.innerWidth > 768) {
			canvasEl.style.transform = '';
			canvasEl.style.willChange = '';
			delete canvasEl.dataset.shifted;
			veilEl.style.opacity = '';
			veilEl.style.pointerEvents = '';
			drawerPanelEl.style.transform = '';
			drawerPanelEl.style.visibility = '';
			drawerPanelEl.style.pointerEvents = '';
			drawerPanelEl.style.willChange = '';
			return;
		}
		const w = drawerWidth();
		const clamped = Math.max(0, x);
		const progress = w > 0 ? Math.max(0, Math.min(1, clamped / w)) : 0;

		if (clamped <= 0.3 && !isActive) {
			canvasEl.style.transform = '';
			canvasEl.style.willChange = '';
			delete canvasEl.dataset.shifted;
			veilEl.style.pointerEvents = 'none';
			drawerPanelEl.style.transform = 'translate3d(-100%, 0, 0)';
			drawerPanelEl.style.visibility = 'hidden';
			drawerPanelEl.style.pointerEvents = 'none';
			drawerPanelEl.style.willChange = '';
			return;
		}

		canvasEl.style.willChange = isActive ? 'transform' : '';
		canvasEl.style.transform = `translate3d(${clamped.toFixed(2)}px, 0, 0)`;
		if (progress > 0.01) canvasEl.dataset.shifted = 'true';
		else delete canvasEl.dataset.shifted;

		const panelShift = Math.min(0, clamped - w);
		drawerPanelEl.style.willChange = isActive ? 'transform' : '';
		drawerPanelEl.style.visibility = 'visible';
		drawerPanelEl.style.transform = `translate3d(${panelShift.toFixed(2)}px, 0, 0)`;
		drawerPanelEl.style.pointerEvents = progress > 0.15 && !gDragging ? 'auto' : 'none';

		veilEl.style.pointerEvents = allowVeilClick ? 'auto' : 'none';
	}

	function animateDrawerTo(targetX: number, initialVelocity: number, fromDrag: boolean) {
		stopDrawerSpring();
		if (!browser || window.innerWidth > 768) {
			drawerX = 0;
			drawerVel = 0;
			paintDrawer(0, false, false);
			return;
		}
		const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const opening = targetX > 0;
		if (reduced) {
			drawerX = targetX;
			drawerVel = 0;
			paintDrawer(targetX, false, opening);
			return;
		}
		drawerTarget = targetX;
		drawerVel = initialVelocity;
		drawerSpringCfg = fromDrag ? DRAG_SPRING : BUTTON_SPRING;
		drawerLastFrame = performance.now();

		const tick = (now: number) => {
			const dt = (now - drawerLastFrame) / 1000;
			drawerLastFrame = now;
			const next = stepSpring({ x: drawerX, v: drawerVel }, drawerTarget, dt, drawerSpringCfg);
			drawerX = Math.max(0, next.x);
			drawerVel = next.v;
			if (next.done) {
				drawerRaf = 0;
				drawerX = drawerTarget;
				drawerVel = 0;
				paintDrawer(drawerX, false, drawerTarget > 0);
				return;
			}
			paintDrawer(drawerX, true, drawerTarget > 0);
			drawerRaf = requestAnimationFrame(tick);
		};

		paintDrawer(drawerX, true, opening);
		drawerRaf = requestAnimationFrame(tick);
	}

	$effect(() => {
		const isOpen = drawerOpen;
		if (!browser) return;
		if (window.innerWidth > 768) {
			lastSyncedOpen = isOpen;
			stopDrawerSpring();
			drawerX = 0;
			drawerVel = 0;
			paintDrawer(0, false, false);
			return;
		}
		if (isOpen === lastSyncedOpen) return;
		lastSyncedOpen = isOpen;
		animateDrawerTo(isOpen ? drawerWidth() : 0, drawerVel, false);
	});

	$effect(() => {
		if (!browser) return;
		const onResize = () => {
			if (window.innerWidth > 768) {
				stopDrawerSpring();
				drawerX = 0;
				drawerVel = 0;
				if (drawerOpen) {
					lastSyncedOpen = false;
					drawerOpen = false;
				}
				paintDrawer(0, false, false);
			} else if (drawerOpen && !gDragging && !drawerRaf) {
				drawerX = drawerWidth();
				paintDrawer(drawerX, false, true);
			}
		};
		window.addEventListener('resize', onResize);
		return () => {
			window.removeEventListener('resize', onResize);
			stopDrawerSpring();
		};
	});

	function hasOpenOverlay(): boolean {
		return Boolean(
			rootEl?.querySelector(
				'[role="dialog"][aria-modal="true"]:not(.mdr-panel), .nv-pop-panel, .mp-pop, .rd-sheet[data-expanded="true"]',
			),
		);
	}

	function insideScrollableHorizontal(target: HTMLElement | null): boolean {
		let cur = target;
		while (cur && cur !== rootEl) {
			if (
				cur.matches(
					'input, textarea, select, [contenteditable="true"], .sc-row, .rd-cards-rail, .rd-sheet, pre, code, [data-swipe-ignore]',
				)
			) {
				return true;
			}
			if (cur.scrollWidth > cur.clientWidth + 2 && cur.scrollLeft > 0) {
				const style = getComputedStyle(cur);
				if (style.overflowX === 'auto' || style.overflowX === 'scroll') return true;
			}
			cur = cur.parentElement;
		}
		return false;
	}

	function beginHorizontalGesture(clientX: number, clientY: number, target: HTMLElement | null): boolean {
		if (!browser || window.innerWidth > 768) return false;
		if (hasOpenOverlay()) return false;
		const isClosed = drawerX <= 2 && !drawerOpen;
		if (isClosed && clientX > 36 && insideScrollableHorizontal(target)) return false;

		gStartX = clientX;
		gStartY = clientY;
		gLastX = clientX;
		gLastTime = performance.now();
		gStartPos = drawerX;
		gWasOpen = drawerOpen;
		gLockOffsetX = 0;
		gAxis = null;
		gDragging = false;
		gVel = 0;
		return true;
	}

	function moveHorizontalGesture(clientX: number, clientY: number): 'locked-x' | 'locked-y' | 'pending' {
		const dx = clientX - gStartX;
		const dy = clientY - gStartY;
		const w = drawerWidth();

		if (!gAxis) {
			const dist = Math.hypot(dx, dy);
			const edgeBoost = gStartX <= 36 && dx >= 8;
			if (dist < 10 && !edgeBoost) return 'pending';

			const atClosed = gStartPos <= 2;
			if (Math.abs(dy) > Math.abs(dx) * 1.25) {
				gAxis = 'y';
				return 'locked-y';
			}
			if (Math.abs(dx) >= Math.abs(dy) * 0.85) {
				if (atClosed && dx <= 0) {
					gAxis = 'y';
					return 'locked-y';
				}
				gAxis = 'x';
				gDragging = true;
				stopDrawerSpring();
				gStartPos = drawerX;
				gLockOffsetX = dx;
				document.body.style.userSelect = 'none';
			} else {
				return 'pending';
			}
		}

		if (gAxis !== 'x') return 'locked-y';

		const now = performance.now();
		const dt = Math.max(4, now - gLastTime);
		const instantVel = ((clientX - gLastX) / dt) * 1000;
		gVel = gVel * 0.45 + instantVel * 0.55;
		gLastX = clientX;
		gLastTime = now;

		const rawX = gStartPos + (dx - gLockOffsetX);
		drawerX = applyRubberBand(rawX, 0, w, 0.18);
		drawerVel = gVel;
		paintDrawer(drawerX, true, false);
		return 'locked-x';
	}

	function endHorizontalGesture() {
		const wasDragging = gDragging;
		gPointerId = -1;
		gTouchId = null;
		gAxis = null;
		gDragging = false;
		document.body.style.userSelect = '';
		if (!wasDragging) return;

		gSuppressClickUntil = performance.now() + 260;
		const w = drawerWidth();
		const nextOpen = shouldOpenDrawer(drawerX, w, gVel, gWasOpen);
		lastSyncedOpen = nextOpen;
		drawerOpen = nextOpen;
		animateDrawerTo(nextOpen ? w : 0, gVel, true);
	}

	$effect(() => {
		if (!browser || !rootEl) return;
		const el = rootEl;

		const onTouchStart = (event: TouchEvent) => {
			if (event.touches.length !== 1) return;
			const touch = event.touches[0];
			if (beginHorizontalGesture(touch.clientX, touch.clientY, event.target as HTMLElement | null)) {
				gTouchId = touch.identifier;
			}
		};

		const onTouchMove = (event: TouchEvent) => {
			if (gTouchId === null) return;
			const touch = Array.from(event.touches).find((t) => t.identifier === gTouchId);
			if (!touch) return;
			const state = moveHorizontalGesture(touch.clientX, touch.clientY);
			if (state === 'locked-y') {
				gTouchId = null;
				return;
			}
			if (state === 'locked-x' && event.cancelable) {
				event.preventDefault();
			}
		};

		const onTouchEnd = (event: TouchEvent) => {
			if (gTouchId === null) return;
			const ended = Array.from(event.changedTouches).some((t) => t.identifier === gTouchId);
			if (ended) endHorizontalGesture();
		};

		const onPointerDown = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.button !== 0) return;
			if (beginHorizontalGesture(event.clientX, event.clientY, event.target as HTMLElement | null)) {
				gPointerId = event.pointerId;
			}
		};

		const onWindowPointerMove = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== gPointerId) return;
			const state = moveHorizontalGesture(event.clientX, event.clientY);
			if (state === 'locked-y') {
				gPointerId = -1;
			}
		};

		const onWindowPointerUp = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.pointerId !== gPointerId) return;
			endHorizontalGesture();
		};

		const onDragStart = (event: DragEvent) => {
			if (window.innerWidth <= 768) event.preventDefault();
		};

		const onClickCapture = (event: MouseEvent) => {
			if (performance.now() < gSuppressClickUntil) {
				event.preventDefault();
				event.stopPropagation();
			}
		};

		el.addEventListener('touchstart', onTouchStart, { passive: true, capture: true });
		el.addEventListener('touchmove', onTouchMove, { passive: false, capture: true });
		el.addEventListener('touchend', onTouchEnd, { passive: true, capture: true });
		el.addEventListener('touchcancel', onTouchEnd, { passive: true, capture: true });
		el.addEventListener('pointerdown', onPointerDown, { capture: true });
		el.addEventListener('dragstart', onDragStart, { capture: true });
		el.addEventListener('click', onClickCapture, { capture: true });
		window.addEventListener('pointermove', onWindowPointerMove);
		window.addEventListener('pointerup', onWindowPointerUp);
		window.addEventListener('pointercancel', onWindowPointerUp);

		return () => {
			el.removeEventListener('touchstart', onTouchStart, true);
			el.removeEventListener('touchmove', onTouchMove, true);
			el.removeEventListener('touchend', onTouchEnd, true);
			el.removeEventListener('touchcancel', onTouchEnd, true);
			el.removeEventListener('pointerdown', onPointerDown, true);
			el.removeEventListener('dragstart', onDragStart, true);
			el.removeEventListener('click', onClickCapture, true);
			window.removeEventListener('pointermove', onWindowPointerMove);
			window.removeEventListener('pointerup', onWindowPointerUp);
			window.removeEventListener('pointercancel', onWindowPointerUp);
		};
	});

	const isEmptyActiveRail = $derived(
		crewScope === 'active' &&
			!railQuery.trim() &&
			railFilter === 'all' &&
			projectRecents.length === 0 &&
			groupChats.length === 0 &&
			directCrewEntries.length === 0,
	);

	function openAgentContextMenu(
		event: MouseEvent,
		member: CrewMember,
		dmKey: string,
		href: string,
		dmId: string,
	) {
		event.preventDefault();
		groupCtxMenu = null;
		const menuWidth = 224;
		const menuHeight = member.isOwn ? 176 : 104;
		const x = browser ? Math.min(event.clientX, window.innerWidth - menuWidth - 12) : event.clientX;
		const y = browser ? Math.min(event.clientY, window.innerHeight - menuHeight - 12) : event.clientY;
		ctxMenu = { x: Math.max(12, x), y: Math.max(12, y), member, dmKey, href, dmId };
	}

	function openGroupContextMenu(event: MouseEvent, group: { id: string; name: string; href: string }) {
		event.preventDefault();
		ctxMenu = null;
		const menuWidth = 224;
		const menuHeight = 204;
		const x = browser ? Math.min(event.clientX, window.innerWidth - menuWidth - 12) : event.clientX;
		const y = browser ? Math.min(event.clientY, window.innerHeight - menuHeight - 12) : event.clientY;
		groupCtxMenu = { x: Math.max(12, x), y: Math.max(12, y), group };
	}

	function togglePinForGroupContext() {
		if (!groupCtxMenu) return;
		const { group } = groupCtxMenu;
		const current = groupChats.find((g) => g.id === group.id);
		const wasPinned = current ? current.isPinned : pinnedGroupIds.includes(group.id);
		const nextPinned = !wasPinned;
		if (pinnedGroupIds.includes(group.id) !== nextPinned) {
			pinnedGroupIds = togglePinnedGroup(group.id);
		}
		if (header.sessionId === group.id) header.pinned = nextPinned;
		groupCtxMenu = null;
		void fetch(`/chat/${group.id}/api/session`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ pinned: nextPinned }),
		})
			.then((res) => {
				if (res.ok) void invalidate('app:shell');
			})
			.catch(() => undefined);
		toasts.show({ kind: 'success', title: wasPinned ? `Unpinned ${group.name}` : `Pinned ${group.name}` });
	}

	function openRenameGroupFromContext() {
		if (!groupCtxMenu) return;
		const { group } = groupCtxMenu;
		groupCtxMenu = null;
		renameGroupTarget = { id: group.id, name: group.name };
		renameGroupValue = group.name;
		renameGroupOpen = true;
		requestAnimationFrame(() => {
			renameGroupInput?.focus();
			renameGroupInput?.select();
		});
	}

	async function submitRenameGroup(event?: SubmitEvent) {
		event?.preventDefault();
		if (!renameGroupTarget || groupActionBusy) return;
		const next = renameGroupValue.trim();
		if (!next) return;
		const target = renameGroupTarget;
		if (next === target.name) {
			renameGroupOpen = false;
			renameGroupTarget = null;
			return;
		}
		groupActionBusy = true;
		renameGroupChat(target.id, next);
		if (header.sessionId === target.id) header.title = next;
		const response = await fetch(`/chat/${target.id}/api/session`, {
			method: 'PATCH',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ title: next }),
		}).catch(() => null);
		groupActionBusy = false;
		renameGroupOpen = false;
		renameGroupTarget = null;
		if (response?.ok) {
			await invalidate('app:shell');
		}
		toasts.show({ kind: 'success', title: `Renamed group to ${next}` });
	}

	function openDeleteGroupFromContext() {
		if (!groupCtxMenu) return;
		const { group } = groupCtxMenu;
		groupCtxMenu = null;
		deleteGroupTarget = { id: group.id, name: group.name };
		deleteGroupOpen = true;
	}

	async function confirmDeleteGroup() {
		if (!deleteGroupTarget || groupActionBusy) return;
		const target = deleteGroupTarget;
		groupActionBusy = true;
		const response = await fetch(`/chat/${target.id}/api/session`, {
			method: 'DELETE',
		}).catch(() => null);
		groupActionBusy = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: "Couldn't delete the group. Try again." });
			return;
		}
		deleteGroupOpen = false;
		deleteGroupTarget = null;
		forgetAgentDmSession(target.id);
		pinnedGroupIds = getPinnedGroups();
		if (!header.leaving.includes(target.id)) {
			header.leaving = [...header.leaving, target.id];
		}
		toasts.show({ kind: 'success', title: `Deleted ${target.name}` });
		await invalidate('app:shell');
		if (path === `/chat/${target.id}`) {
			void goto('/chats');
		}
	}

	function togglePinForContext() {
		if (!ctxMenu) return;
		const { member, dmKey, dmId } = ctxMenu;
		const entry = directCrewEntries.find((e) => e.dmKey.toLowerCase() === dmKey.toLowerCase());
		const wasPinned = entry ? entry.isPinned : pinnedKeys.includes(dmKey.toLowerCase());
		const nextPinned = !wasPinned;
		if (pinnedKeys.includes(dmKey.toLowerCase()) !== nextPinned) {
			pinnedKeys = togglePinnedAgent(dmKey);
		}
		ctxMenu = null;
		if (dmId) {
			void fetch(`/chat/${dmId}/api/session`, {
				method: 'PATCH',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ pinned: nextPinned }),
			})
				.then((res) => {
					if (res.ok) void invalidate('app:shell');
				})
				.catch(() => undefined);
		}
		toasts.show({ kind: 'success', title: wasPinned ? `Unpinned ${member.name}` : `Pinned ${member.name}` });
	}

	function openManageFromContext(confirmDelete: boolean) {
		if (!ctxMenu) return;
		const { member, dmId } = ctxMenu;
		ctxMenu = null;
		if (!member.isOwn || !member.agentType) return;
		managedAgent = {
			agentType: member.agentType,
			name: member.name,
			role: member.role,
			look: member.look ?? 'koda',
			shape: member.shape,
			tone: member.tone,
		};
		manageSessionId = dmId || null;
		manageConfirmDelete = confirmDelete;
		manageOpen = true;
	}

	const activeCount = $derived(
		crew.filter((c) => Boolean(c.state)).length +
			recents.filter((r) => Boolean(r.working) && !leaving.has(r.href)).length +
			unread,
	);
	const isAppsHub = $derived(path === '/projects' || path === '/projects/');
	const isAppMode = $derived(path.startsWith('/projects') && !isAppsHub);

	$effect(() => {
		if (browser && window.innerWidth < 1024) {
			railOpen = false;
		}
	});

	function toggleTheme() {
		const next: Theme = resolvedTheme === 'dark' ? 'light' : 'dark';
		if (rootEl) {
			rootEl.setAttribute('data-theme-switching', '');
			void rootEl.offsetHeight;
		}
		void themeCtx?.changeTheme(next);
		if (browser && rootEl) {
			requestAnimationFrame(() => {
				rootEl?.removeAttribute('data-theme-switching');
			});
		}
	}

	$effect(() => {
		if (searchOpen && browser) {
			requestAnimationFrame(() => searchInput?.focus());
		}
	});

	function openSearch() {
		searchOpen = true;
	}

	function closeSearch() {
		searchOpen = false;
		searchQuery = '';
		searchResults = null;
		searchFailed = false;
	}

	function moveThroughFound(event: KeyboardEvent & { currentTarget: HTMLElement }) {
		if (event.key === 'Escape') {
			event.preventDefault();
			closeSearch();
			return;
		}
		if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
		const rows = [...(event.currentTarget.closest('.cws-cmd-panel')?.querySelectorAll<HTMLButtonElement>('.cws-cmd-row') ?? [])];
		if (rows.length === 0) return;
		event.preventDefault();
		event.stopPropagation();
		const at = rows.indexOf(document.activeElement as HTMLButtonElement);
		const next = event.key === 'ArrowDown' ? Math.min(at + 1, rows.length - 1) : at - 1;
		if (next < 0) searchInput?.focus();
		else rows[next].focus();
	}

	function runSearch(query: string) {
		clearTimeout(searchTimer);
		const wanted = query.trim();
		searchResults = null;
		searchFailed = false;
		searching = Boolean(wanted);
		if (!wanted) return;
		searchTimer = setTimeout(async () => {
			const response = await fetch(`/search?q=${encodeURIComponent(wanted)}`).catch(() => null);
			const answer = response?.ok ? ((await response.json().catch(() => null)) as { results: SearchHit[] } | null) : null;
			if (searchQuery.trim() !== wanted) return;
			searching = false;
			if (!answer) {
				searchFailed = true;
				return;
			}
			searchResults = searchGroups(answer.results, new Date());
		}, 220);
	}

	function onkeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			if (searchOpen) closeSearch();
			else openSearch();
		} else if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key.toLowerCase() === 'o') {
			event.preventDefault();
			void goto('/chat/new');
		} else if (event.key === 'Escape' && ctxMenu) {
			event.preventDefault();
			ctxMenu = null;
		} else if (event.key === 'Escape' && groupCtxMenu) {
			event.preventDefault();
			groupCtxMenu = null;
		} else if (event.key === 'Escape' && plusOpen) {
			event.preventDefault();
			plusOpen = false;
		} else if (event.key === 'Escape' && searchOpen) {
			event.preventDefault();
			closeSearch();
		}
	}
</script>

<svelte:window {onkeydown} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	bind:this={rootEl}
	class="cws-root"
	data-nv-root
	data-theme={resolvedTheme}
>
	<MobileDrawer
		bind:open={drawerOpen}
		bind:panelEl={drawerPanelEl}
		{personName}
		{initials}
		workspaces={drawerWorkspaces}
		activeWorkspace={activeWorkspaceName}
		directCrew={allCrewEntries}
		groups={drawerGroups}
		projects={drawerProjects}
		{usage}
		{unread}
		{streaming}
		{resolvedTheme}
		onClose={() => (drawerOpen = false)}
		onToggleTheme={toggleTheme}
		onOpenSearch={openSearch}
		onNewCrew={() => (newAgentOpen = true)}
		onChooseWorkspace={(id) => void chooseDrawerWorkspace(id)}
		onPinCrew={togglePinCrewEntry}
		onEditCrew={editCrewEntry}
		onPinGroup={togglePinGroupEntry}
		onRenameGroup={renameGroupEntry}
		onDeleteGroup={deleteGroupEntry}
	/>

	<div bind:this={canvasEl} class="cws-canvas" data-shifted={drawerOpen ? 'true' : undefined}>
		<AppShell
			{railOpen}
			{topbar}
			onBackdropClick={isAppsHub ? () => (railOpen = false) : undefined}
			bottomBar={isAppsHub ? mobileTabbar : undefined}
		>
		{#snippet spine()}
			<div class="cws-spine-group">
				<a href="/" class="cws-brand" aria-label={m.app_name()} title={m.app_name()}>
					{#if streaming}
						<span class="cws-brand-halo" aria-hidden="true"></span>
					{/if}
					<Mascot agent="nomi" size={32} live mood={streaming ? 'thinking' : 'idle'} />
				</a>
				<a
					href="/"
					class="cws-spine-btn"
					data-active={path === '/'}
					aria-label={m.nav_home()}
					title={m.nav_home()}
					aria-current={path === '/' ? 'page' : undefined}
				>
					<Icon icon={House} size={16} />
				</a>
				<a
					href="/chats"
					class="cws-spine-btn"
					data-active={path.startsWith('/chat')}
					aria-label={m.nav_chats()}
					title={m.nav_chats()}
					aria-current={path.startsWith('/chats') ? 'page' : undefined}
				>
					<Icon icon={MessageSquare} size={16} />
				</a>
				<a
					href="/projects"
					class="cws-spine-btn"
					data-active={path.startsWith('/projects')}
					aria-label={m.nav_projects()}
					title={m.nav_projects()}
					aria-current={path.startsWith('/projects') ? 'page' : undefined}
				>
					<Icon icon={Layers} size={16} />
				</a>
				<a
					href="/inbox"
					class="cws-spine-btn"
					data-active={path.startsWith('/inbox')}
					aria-label={m.nav_inbox()}
					title={m.nav_inbox()}
					aria-current={path.startsWith('/inbox') ? 'page' : undefined}
				>
					<Icon icon={Inbox} size={16} />
					{#if unread > 0}
						<span class="cws-badge" aria-label="{unread} unread">{unread}</span>
					{/if}
				</a>
			</div>

			<div class="cws-spine-group">
				<button type="button" class="cws-spine-btn" aria-label="Search (Cmd+K)" title="Search (⌘K)" onclick={openSearch}>
					<Icon icon={Search} size={16} />
				</button>
				<button
					type="button"
					class="cws-spine-btn"
					aria-label={railOpen ? 'Collapse sidebar' : 'Expand sidebar'}
					title={railOpen ? 'Collapse sidebar' : 'Expand sidebar'}
					aria-pressed={railOpen}
					onclick={() => (railOpen = !railOpen)}
				>
					<Icon icon={PanelLeft} size={16} />
				</button>
				<button
					type="button"
					class="cws-spine-btn"
					aria-label={resolvedTheme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
					title={resolvedTheme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
					onclick={toggleTheme}
				>
					<Icon icon={resolvedTheme === 'dark' ? Sun : Moon} size={16} />
				</button>
				<a
					href="/settings"
					class="cws-spine-btn"
					data-active={path.startsWith('/settings')}
					aria-label={m.nav_settings()}
					title={m.nav_settings()}
					aria-current={path.startsWith('/settings') ? 'page' : undefined}
				>
					<Icon icon={Settings} size={16} />
				</a>
				{#if personName}
					<a href="/settings" class="cws-avatar" aria-label={personName} title={personName}>
						{initials}
					</a>
				{/if}
			</div>
		{/snippet}

		{#snippet rail()}
			<div class="cws-rail" role="navigation" aria-label={m.nav_main()}>
				<div class="cws-rail-head">
					<div class="cws-mode-switch" role="tablist" aria-label="Workspace mode">
						<button
							type="button"
							role="tab"
							aria-selected={!isAppMode}
							class="cws-mode-tab"
							onclick={() => {
								if (isAppMode) void goto('/chats');
							}}
						>
							<Icon icon={MessageSquare} size={13} />
							<span>Crew</span>
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={isAppMode}
							class="cws-mode-tab"
							onclick={() => void goto('/projects')}
						>
							<Icon icon={Layers} size={13} />
							<span>App</span>
						</button>
					</div>
				</div>

				<div class="cws-search-row">
					<label class="cws-rail-search">
						<Icon icon={Search} size={14} />
						<input
							bind:value={railQuery}
							type="search"
							placeholder="Search"
							aria-label={m.chats_search()}
							class="outline-none"
						/>
					</label>
					<div class="cws-plus-anchor">
						<button
							type="button"
							class="cws-rail-plus"
							aria-label="New"
							title="New crew, chat, or app"
							aria-haspopup="menu"
							aria-expanded={plusOpen}
							onclick={() => (plusOpen = !plusOpen)}
						>
							<Icon icon={Plus} size={16} />
						</button>
						{#if plusOpen}
							<div class="cws-plus-backdrop" role="presentation" onclick={() => (plusOpen = false)}></div>
							<div class="cws-plus-menu" role="menu" aria-label="Create new">
								<button
									type="button"
									role="menuitem"
									class="cws-plus-item"
									onclick={() => {
										plusOpen = false;
										newAgentOpen = true;
									}}
								>
									<Icon icon={Bot} size={16} />
									<span>New crew</span>
								</button>
								<a
									href="/chat/new"
									role="menuitem"
									class="cws-plus-item"
									onclick={() => (plusOpen = false)}
								>
									<Icon icon={MessageCircle} size={16} />
									<span>{m.nav_new_chat()}</span>
								</a>
								<a
									href="/projects"
									role="menuitem"
									class="cws-plus-item"
									onclick={() => (plusOpen = false)}
								>
									<Icon icon={FolderPlus} size={16} />
									<span>New app</span>
								</a>
							</div>
						{/if}
					</div>
				</div>

				<div class="cws-filter-tabs" role="tablist" aria-label="Filter chats">
					<button
						type="button"
						role="tab"
						aria-selected={railFilter === 'all'}
						class="cws-cf-tab"
						onclick={() => (railFilter = 'all')}
					>
						All
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={railFilter === 'active'}
						class="cws-cf-tab"
						onclick={() => (railFilter = 'active')}
					>
						<span>Unread</span>
						{#if activeCount > 0}
							<span class="cws-cf-count">{activeCount}</span>
						{/if}
					</button>
				</div>

				<div class="cws-rail-scroll" data-nv-scroll>
					{#if isEmptyActiveRail}
						<div class="cws-empty-hero">
							<div class="cws-empty-art" aria-hidden="true">
								<span class="cws-empty-side"><Mascot agent="koda" size={20} live /></span>
								<span class="cws-empty-main"><Mascot agent="nomi" size={32} live /></span>
								<span class="cws-empty-side"><Mascot agent="dana" size={20} live /></span>
							</div>
							<p class="cws-empty-heading">No chats yet</p>
							<p class="cws-empty-sub">Start one with the crew and it shows up here.</p>
							{#if onNewChat}
								<button type="button" class="cws-empty-cta" onclick={() => onNewChat()}>
									<Icon icon={Plus} size={13} />
									<span>{m.nav_new_chat()}</span>
								</button>
							{/if}
						</div>
					{/if}
					{#if projectRecents.length > 0}
						<div class="cws-section">
							<span class="cws-sec-label">Project rooms</span>
							<div class="cws-list">
								{#each projectRecents as item (item.href)}
									{@const active = item.href === path}
									{@const label = header.shown(item.href.split('/').pop() ?? '', 'title', item.title)}
									<a
										href={item.href}
										class="cws-crew-row"
										data-active={active}
										aria-current={active ? 'page' : undefined}
									>
										<span class="cws-mascot-slot">
											<span class="cws-cluster" aria-hidden="true">
												<Mascot agent="nomi" size={16} live={false} />
												<Mascot agent="koda" size={16} live={false} />
												<Mascot agent="sora" size={16} live={false} />
												<Mascot agent="dana" size={16} live={false} />
											</span>
										</span>
										<span class="cws-row-body">
											<span class="cws-row-top">
												<span class="cws-row-name">{label}</span>
												{#if item.when}
													<span class="cws-row-time">{item.when}</span>
												{/if}
											</span>
											<span class="cws-row-preview">App building room</span>
										</span>
									</a>
								{/each}
							</div>
						</div>
					{/if}

					{#if searchChatMatches.length > 0}
						<div class="cws-section">
							<span class="cws-sec-label">Matching chats</span>
							<div class="cws-list">
								{#each searchChatMatches as item (item.href)}
									{@const active = item.href === path}
									{@const label = header.shown(item.href.split('/').pop() ?? '', 'title', item.title)}
									<a
										href={item.href}
										class="cws-crew-row"
										data-active={active}
										aria-current={active ? 'page' : undefined}
									>
										<span class="cws-mascot-slot">
											<Mascot agent="nomi" size={32} live />
										</span>
										<span class="cws-row-body">
											<span class="cws-row-top">
												<span class="cws-row-name">{label}</span>
												{#if item.when}
													<span class="cws-row-time">{item.when}</span>
												{/if}
											</span>
											<span class="cws-row-preview">Tap to open</span>
										</span>
									</a>
								{/each}
							</div>
						</div>
					{/if}

					{#if groupChats.length > 0}
						<div class="cws-section">
							<span class="cws-sec-label">Groups</span>
							<div class="cws-list">
								{#each groupChats as group (group.id)}
									{@const active = group.href === path}
									<a
										href={group.href}
										class="cws-crew-row"
										data-active={active}
										data-context-open={groupCtxMenu?.group.id === group.id ? 'true' : undefined}
										aria-current={active ? 'page' : undefined}
										oncontextmenu={(event) => openGroupContextMenu(event, group)}
									>
										<span class="cws-mascot-slot">
											<span class="cws-group-stack" aria-hidden="true">
												{#each group.agents.slice(0, 3) as cid, idx (idx)}
													<span class="cws-group-item">
														<Mascot agent={cid} size={20} live />
													</span>
												{/each}
											</span>
											{#if group.isWorking}
												<span class="cws-working-dot" aria-label="Working"></span>
											{/if}
										</span>
										<span class="cws-row-body">
											<span class="cws-row-top">
												<span class="cws-row-name">{group.name}</span>
												{#if group.isPinned}
													<span class="cws-pin-icon" aria-label="Pinned"><Icon icon={Pin} size={12} /></span>
												{/if}
												{#if group.when}
													<span class="cws-row-time">{group.when}</span>
												{/if}
											</span>
											<span class="cws-row-preview">{group.preview}</span>
										</span>
									</a>
								{/each}
							</div>
						</div>
					{/if}

					{#if directCrewEntries.length > 0}
						<div class="cws-section">
							<span class="cws-sec-label">Crew</span>
							<div class="cws-list">
								{#each directCrewEntries as entry (entry.member.name)}
									<a
										href={entry.href}
										class="cws-crew-row"
										data-active={entry.active}
										data-context-open={ctxMenu?.dmKey.toLowerCase() === entry.dmKey.toLowerCase() ? 'true' : undefined}
										oncontextmenu={(event) => openAgentContextMenu(event, entry.member, entry.dmKey, entry.href, entry.dmId)}
									>
										<span class="cws-mascot-slot">
											<Mascot
												agent={entry.id}
												shape={entry.member.shape}
												tone={entry.member.tone}
												size={32}
												live
												mood={entry.member.state ? 'thinking' : 'idle'}
											/>
											{#if entry.member.state}
												<span class="cws-working-dot" aria-label="Working"></span>
											{/if}
										</span>
										<span class="cws-row-body">
											<span class="cws-row-top">
												<span class="cws-row-name">{entry.member.name}</span>
												{#if entry.isPinned}
													<span class="cws-pin-icon" aria-label="Pinned"><Icon icon={Pin} size={12} /></span>
												{/if}
												{#if entry.dmRecent?.when}
													<span class="cws-row-time">{entry.dmRecent.when}</span>
												{/if}
											</span>
											<span class="cws-row-preview">{entry.member.state ?? entry.dmTitle ?? entry.member.role}</span>
										</span>
									</a>
								{/each}
							</div>
						</div>
					{:else if !isEmptyActiveRail && searchChatMatches.length === 0 && projectRecents.length === 0 && groupChats.length === 0}
						<div class="cws-empty-box">
							<p class="cws-empty-title">{railFilter === 'active' ? 'No unread chats' : 'No chats match'}</p>
							{#if railQuery.trim()}
								<button type="button" class="cws-empty-clear" onclick={() => (railQuery = '')}>Clear search</button>
							{/if}
						</div>
					{/if}
				</div>

				{#if usage}
					<div class="cws-rail-foot">
						<PlanCard
							plan={usage.card.plan}
							percent={Math.round(usage.card.used * 100)}
							usageText={usage.meter.share}
							resetDate={usage.meter.resets}
							onclick={() => void goto('/settings/plan')}
						/>
					</div>
				{/if}
			</div>
		{/snippet}

		{@render children()}
		</AppShell>
		<div
			bind:this={veilEl}
			class="cws-stage-veil"
			role="presentation"
			onclick={() => (drawerOpen = false)}
		></div>
	</div>

	<NewAgentDialog bind:open={newAgentOpen} onclose={() => (newAgentOpen = false)} />

	<CustomAgentDialog
		bind:open={manageOpen}
		agent={managedAgent}
		sessionId={manageSessionId}
		initialConfirmDelete={manageConfirmDelete}
		onclose={() => {
			manageOpen = false;
			manageConfirmDelete = false;
		}}
	/>

	{#if ctxMenu}
		{@const pinnedNow = directCrewEntries.find((e) => e.dmKey.toLowerCase() === ctxMenu?.dmKey.toLowerCase())?.isPinned ?? pinnedKeys.includes(ctxMenu.dmKey.toLowerCase())}
		<div
			class="cws-ctx-backdrop"
			role="presentation"
			onclick={() => (ctxMenu = null)}
			oncontextmenu={(event) => {
				event.preventDefault();
				ctxMenu = null;
			}}
		></div>
		<div
			class="cws-ctx-menu"
			role="menu"
			aria-label="{ctxMenu.member.name} options"
			style:left="{ctxMenu.x}px"
			style:top="{ctxMenu.y}px"
		>
			<button
				type="button"
				role="menuitem"
				class="cws-ctx-item"
				onclick={() => {
					const targetHref = ctxMenu?.href;
					ctxMenu = null;
					if (targetHref) void goto(targetHref);
				}}
			>
				<Icon icon={MessageCircle} size={16} />
				<span>Open chat</span>
			</button>
			<span class="cws-ctx-sep" role="separator"></span>
			<button type="button" role="menuitem" class="cws-ctx-item" onclick={togglePinForContext}>
				<Icon icon={pinnedNow ? PinOff : Pin} size={16} />
				<span>{pinnedNow ? 'Unpin' : 'Pin'}</span>
			</button>
			{#if ctxMenu.member.isOwn && ctxMenu.member.agentType}
				<button type="button" role="menuitem" class="cws-ctx-item" onclick={() => openManageFromContext(false)}>
					<Icon icon={SquarePen} size={16} />
					<span>Edit crew</span>
				</button>
				<span class="cws-ctx-sep" role="separator"></span>
				<button
					type="button"
					role="menuitem"
					class="cws-ctx-item cws-ctx-danger"
					onclick={() => openManageFromContext(true)}
				>
					<Icon icon={Trash2} size={16} />
					<span>Delete {ctxMenu.member.name}</span>
				</button>
			{/if}
		</div>
	{/if}

	{#if groupCtxMenu}
		{@const groupPinnedNow = groupChats.find((g) => g.id === groupCtxMenu?.group.id)?.isPinned ?? pinnedGroupIds.includes(groupCtxMenu.group.id)}
		<div
			class="cws-ctx-backdrop"
			role="presentation"
			onclick={() => (groupCtxMenu = null)}
			oncontextmenu={(event) => {
				event.preventDefault();
				groupCtxMenu = null;
			}}
		></div>
		<div
			class="cws-ctx-menu"
			role="menu"
			aria-label="{groupCtxMenu.group.name} options"
			style:left="{groupCtxMenu.x}px"
			style:top="{groupCtxMenu.y}px"
		>
			<button
				type="button"
				role="menuitem"
				class="cws-ctx-item"
				onclick={() => {
					const targetHref = groupCtxMenu?.group.href;
					groupCtxMenu = null;
					if (targetHref) void goto(targetHref);
				}}
			>
				<Icon icon={MessageCircle} size={16} />
				<span>Open chat</span>
			</button>
			<span class="cws-ctx-sep" role="separator"></span>
			<button type="button" role="menuitem" class="cws-ctx-item" onclick={togglePinForGroupContext}>
				<Icon icon={groupPinnedNow ? PinOff : Pin} size={16} />
				<span>{groupPinnedNow ? 'Unpin' : 'Pin'}</span>
			</button>
			<button type="button" role="menuitem" class="cws-ctx-item" onclick={openRenameGroupFromContext}>
				<Icon icon={Pencil} size={16} />
				<span>Rename group</span>
			</button>
			<span class="cws-ctx-sep" role="separator"></span>
			<button
				type="button"
				role="menuitem"
				class="cws-ctx-item cws-ctx-danger"
				onclick={openDeleteGroupFromContext}
			>
				<Icon icon={Trash2} size={16} />
				<span>Delete group</span>
			</button>
		</div>
	{/if}

	<Dialog
		bind:open={renameGroupOpen}
		title="Rename group"
		size="sm"
		onclose={() => {
			renameGroupOpen = false;
			renameGroupTarget = null;
		}}
	>
		<form id="cws-rename-group-form" class="cws-dlg-form" onsubmit={submitRenameGroup}>
			<label class="cws-dlg-field">
				<span class="cws-dlg-label">Group name</span>
				<input
					bind:this={renameGroupInput}
					bind:value={renameGroupValue}
					type="text"
					class="cws-dlg-input"
					placeholder="e.g. Launch squad"
					maxlength="80"
				/>
			</label>
		</form>
		{#snippet footer()}
			<div class="cws-dlg-actions">
				<Button
					variant="secondary"
					disabled={groupActionBusy}
					onclick={() => {
						renameGroupOpen = false;
						renameGroupTarget = null;
					}}
				>
					Cancel
				</Button>
				<Button
					variant="primary"
					type="submit"
					form="cws-rename-group-form"
					loading={groupActionBusy}
					disabled={!renameGroupValue.trim()}
				>
					Save
				</Button>
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		bind:open={deleteGroupOpen}
		title="Delete group"
		size="sm"
		onclose={() => {
			deleteGroupOpen = false;
			deleteGroupTarget = null;
		}}
	>
		<p class="cws-dlg-copy">
			Delete <strong>{deleteGroupTarget?.name ?? 'this group'}</strong>? This removes the group chat and its messages from your workspace.
		</p>
		{#snippet footer()}
			<div class="cws-dlg-actions">
				<Button
					variant="secondary"
					disabled={groupActionBusy}
					onclick={() => {
						deleteGroupOpen = false;
						deleteGroupTarget = null;
					}}
				>
					Cancel
				</Button>
				<Button variant="danger" loading={groupActionBusy} onclick={confirmDeleteGroup}>
					Delete group
				</Button>
			</div>
		{/snippet}
	</Dialog>

	{#if searchOpen}
		<div class="cws-cmd-backdrop" role="presentation" onclick={closeSearch}>
			<div
				class="cws-cmd-panel"
				role="dialog"
				aria-modal="true"
				aria-label="Quick search"
				tabindex="-1"
				onclick={(e) => e.stopPropagation()}
				onkeydown={moveThroughFound}
			>
				<div class="cws-cmd-input-row">
					<Icon icon={Search} size={15} />
					<input
						bind:this={searchInput}
						bind:value={searchQuery}
						type="search"
						class="cws-cmd-input outline-none"
						aria-label={m.search_field()}
						placeholder={m.search_field()}
						oninput={() => runSearch(searchQuery)}
					/>
					<button type="button" class="cws-cmd-close" aria-label="Close search" onclick={closeSearch}>
						<Icon icon={X} size={14} />
					</button>
				</div>
				<div class="cws-cmd-body" data-nv-scroll>
					{#if searching}
						<p class="cws-cmd-state">{m.search_searching()}</p>
					{:else if searchFailed}
						<p class="cws-cmd-state">{m.search_failed()}</p>
					{:else if searchResults && searchResults.length === 0}
						<p class="cws-cmd-state">{m.search_empty({ query: searchQuery.trim() })}</p>
					{:else if searchResults}
						{#each searchResults as group (group.kind)}
							<div class="cws-cmd-group">
								<span class="cws-cmd-group-label">
									{group.kind === 'chat' ? m.search_group_chat() : group.kind === 'memory' ? m.search_group_memory() : m.search_group_file()}
								</span>
								{#each group.rows as row (row.id)}
									<button
										type="button"
										class="cws-cmd-row"
										onclick={() => {
											closeSearch();
											void goto(row.href);
										}}
									>
										<span class="cws-cmd-row-title">{row.title}{#if row.snippet}<span class="cws-cmd-row-snippet"> · {row.snippet}</span>{/if}</span>
										{#if row.meta}
											<span class="cws-cmd-row-meta">{row.meta}</span>
										{/if}
									</button>
								{/each}
							</div>
						{/each}
					{:else}
						<div class="cws-cmd-group">
							<span class="cws-cmd-group-label">Quick jump</span>
							<button
								type="button"
								class="cws-cmd-row"
								onclick={() => {
									closeSearch();
									void goto('/chat/new');
								}}
							>
								<span class="cws-cmd-row-title">{m.nav_new_chat()}</span>
							</button>
							<button
								type="button"
								class="cws-cmd-row"
								onclick={() => {
									closeSearch();
									void goto('/projects');
								}}
							>
								<span class="cws-cmd-row-title">{m.nav_projects()}</span>
							</button>
							<button
								type="button"
								class="cws-cmd-row"
								onclick={() => {
									closeSearch();
									newAgentOpen = true;
								}}
							>
								<span class="cws-cmd-row-title">Create new crew</span>
							</button>
						</div>
					{/if}
				</div>
			</div>
		</div>
	{/if}
</div>

{#snippet mobileTabbar()}
	<nav class="cws-mobile-tabbar" aria-label="Mobile navigation">
		<a
			href="/"
			class="cws-m-tab"
			data-active={path === '/'}
			aria-current={path === '/' ? 'page' : undefined}
		>
			<Icon icon={House} size={18} />
			<span>Home</span>
		</a>
		<a
			href="/chats"
			class="cws-m-tab"
			data-active={path.startsWith('/chat')}
			aria-current={path.startsWith('/chats') ? 'page' : undefined}
		>
			<span class="cws-m-tab-icon">
				<Icon icon={MessageSquare} size={18} />
			</span>
			<span>Crew</span>
		</a>
		<a
			href="/projects"
			class="cws-m-tab"
			data-active={isAppsHub}
			aria-current={isAppsHub ? 'page' : undefined}
		>
			<Icon icon={Layers} size={18} />
			<span>Apps</span>
		</a>
		<a
			href="/inbox"
			class="cws-m-tab"
			data-active={path.startsWith('/inbox')}
			aria-current={path.startsWith('/inbox') ? 'page' : undefined}
		>
			<span class="cws-m-tab-icon">
				<Icon icon={Inbox} size={18} />
				{#if unread > 0}
					<span class="cws-m-tab-badge" aria-label="{unread} unread">{unread}</span>
				{/if}
			</span>
			<span>Inbox</span>
		</a>
		<a
			href="/settings"
			class="cws-m-tab"
			data-active={path.startsWith('/settings')}
			aria-current={path.startsWith('/settings') ? 'page' : undefined}
		>
			<Icon icon={Settings} size={18} />
			<span>Settings</span>
		</a>
	</nav>
{/snippet}

<style>
	.cws-root {
		position: relative;
		height: 100dvh;
		width: 100%;
		overflow: hidden;
		background: var(--nv-rail);
	}

	.cws-canvas {
		position: relative;
		height: 100%;
		width: 100%;
	}

	.cws-stage-veil {
		display: none;
	}

	@media (max-width: 768px) {
		.cws-root {
			touch-action: pan-y;
		}

		.cws-canvas {
			z-index: 2;
			height: 100dvh;
			width: 100%;
			overflow: hidden;
			background: var(--nv-bg);
			touch-action: pan-y;
		}

		.cws-canvas[data-shifted='true'] {
			box-shadow: none;
			border-inline-start: 1px solid var(--nv-border);
		}

		.cws-stage-veil {
			display: block;
			position: absolute;
			inset: 0;
			z-index: 50;
			background: transparent;
			pointer-events: none;
		}
	}

	.cws-spine-group {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
	}

	.cws-brand {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		border-radius: 11px;
		margin-bottom: 6px;
		text-decoration: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cws-brand:hover {
		transform: scale(1.05);
	}

	.cws-brand:active {
		transform: scale(0.95);
	}

	.cws-brand-halo {
		position: absolute;
		inset: -6px;
		border-radius: 999px;
		background: conic-gradient(
			from 0deg in oklab,
			var(--nv-aura-1),
			var(--nv-aura-2),
			var(--nv-aura-4),
			var(--nv-aura-5),
			var(--nv-aura-3)
		);
		filter: blur(11px);
		opacity: 0.9;
		pointer-events: none;
	}

	.cws-spine-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		text-decoration: none;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.cws-spine-btn:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.cws-spine-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.cws-spine-btn:active {
		transform: scale(0.94);
	}

	.cws-badge {
		position: absolute;
		top: 2px;
		right: 2px;
		min-width: 15px;
		height: 15px;
		padding: 0 4px;
		border-radius: 999px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 10px;
		font-weight: 700;
		line-height: 15px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}

	.cws-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		margin-top: 4px;
		border-radius: 999px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 11px;
		font-weight: 600;
		text-decoration: none;
	}

	.cws-rail {
		display: flex;
		flex-direction: column;
		min-height: 0;
		flex: 1;
	}

	.cws-rail-head {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		padding: 0 10px;
	}

	.cws-mode-switch {
		display: grid;
		width: 100%;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
		padding: 3px;
		border-radius: 10px;
		background: var(--nv-bg);
		border: 1px solid var(--nv-border);
	}

	.cws-mode-tab {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 28px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.cws-mode-tab:hover {
		color: var(--nv-text);
	}

	.cws-mode-tab[aria-selected='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.cws-search-row {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 2px 12px 6px;
	}

	.cws-plus-anchor {
		position: relative;
		flex-shrink: 0;
	}

	.cws-plus-backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
	}

	.cws-plus-menu {
		position: absolute;
		top: calc(100% + 6px);
		right: 0;
		z-index: 50;
		width: 196px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-lg, 0 16px 40px rgba(0, 0, 0, 0.2));
		animation: cws-pop var(--nv-dur-fast) var(--nv-ease-out);
	}

	@keyframes cws-pop {
		from {
			opacity: 0;
			transform: translateY(-4px) scale(0.97);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	.cws-plus-item {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 9px 11px;
		border-radius: 9px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 500;
		text-decoration: none;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.cws-plus-item:hover {
		background: var(--nv-surface-2);
	}

	.cws-rail-plus {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		border-radius: 999px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		color: var(--nv-text);
		cursor: pointer;
		box-shadow: var(--nv-specular);
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.cws-rail-plus:hover {
		background: var(--nv-surface-hover);
	}

	.cws-rail-plus:active {
		transform: scale(0.94);
	}

	.cws-rail-search {
		display: flex;
		flex: 1;
		min-width: 0;
		height: 34px;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
	}

	.cws-rail-search:focus-within {
		border-color: var(--nv-border-strong);
	}

	.cws-rail-search input {
		width: 100%;
		min-width: 0;
		height: 100%;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
	}

	.cws-rail-search input::placeholder {
		color: var(--nv-text-3);
	}

	.cws-filter-tabs {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 2px 14px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.cws-cf-tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 0 8px;
		border: 0;
		border-bottom: 2px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.cws-cf-tab[aria-selected='true'] {
		color: var(--nv-text);
		border-bottom-color: var(--nv-text);
	}

	.cws-cf-count {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.cws-rail-scroll {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-height: 0;
		flex: 1;
		overflow-y: auto;
		padding: 10px 8px 12px;
	}

	.cws-section {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.cws-sec-label {
		padding: 0 8px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.02em;
		color: var(--nv-text-3);
	}

	.cws-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.cws-crew-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 8px 9px;
		border-radius: 12px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.cws-crew-row:hover {
		background: var(--nv-surface-hover);
	}

	.cws-crew-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		box-shadow: var(--nv-specular);
	}

	.cws-mascot-slot {
		position: relative;
		display: inline-flex;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
	}

	.cws-cluster {
		display: grid;
		grid-template-columns: 16px 16px;
		gap: 2px;
	}

	.cws-group-stack {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.cws-group-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.cws-group-item + .cws-group-item {
		margin-left: -8px;
	}

	.cws-working-dot {
		position: absolute;
		right: -1px;
		bottom: -1px;
		width: 9px;
		height: 9px;
		border-radius: 999px;
		background: var(--nv-accent);
		border: 2px solid var(--nv-rail);
	}

	.cws-row-body {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.cws-row-top {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.cws-row-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
		white-space: nowrap;
	}

	.cws-row-time {
		margin-inline-start: auto;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.cws-row-preview {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.cws-empty-box {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 24px 12px;
		text-align: center;
	}

	.cws-empty-title {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.cws-empty-clear {
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12px;
		border-radius: 8px;
		padding: 4px 10px;
		cursor: pointer;
	}

	.cws-empty-hero {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 8px;
		margin: auto 0;
		padding: 28px 16px;
		text-align: center;
	}

	.cws-empty-art {
		display: inline-flex;
		align-items: flex-end;
		gap: 4px;
		margin-bottom: 4px;
	}

	.cws-empty-side {
		opacity: 0.9;
	}

	.cws-empty-main {
		display: inline-flex;
	}

	.cws-empty-heading {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cws-empty-sub {
		margin: 0;
		font-size: 12px;
		line-height: 1.45;
		color: var(--nv-text-3);
		max-width: 190px;
	}

	.cws-empty-cta {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		margin-top: 4px;
		padding: 6px 12px;
		border-radius: 9px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		box-shadow: var(--nv-specular);
		transition: background var(--nv-dur-fast) ease;
	}

	.cws-empty-cta:hover {
		background: var(--nv-surface-hover);
	}

	.cws-rail-foot {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 8px 8px 4px;
		flex-shrink: 0;
	}

	.cws-cmd-backdrop {
		position: fixed;
		inset: 0;
		z-index: 95;
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding: 80px 16px 24px;
		background: oklch(0 0 0 / 0.45);
	}

	.cws-cmd-panel {
		display: flex;
		flex-direction: column;
		width: 100%;
		max-width: 520px;
		max-height: min(460px, 75dvh);
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-float);
		overflow: hidden;
	}

	.cws-cmd-input-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-3);
	}

	.cws-cmd-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: var(--nv-text-body);
	}

	.cws-cmd-close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.cws-cmd-close:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.cws-cmd-body {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 10px;
		overflow-y: auto;
	}

	.cws-cmd-state {
		margin: 0;
		padding: 16px 8px;
		text-align: center;
		font-size: var(--nv-text-ui);
		color: var(--nv-text-3);
	}

	.cws-cmd-group {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.cws-cmd-group-label {
		padding: 4px 8px;
		font-size: var(--nv-text-label);
		font-weight: 600;
		color: var(--nv-text-3);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.cws-cmd-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		width: 100%;
		padding: 8px 10px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--nv-text);
		font-size: var(--nv-text-ui);
		text-align: start;
		cursor: pointer;
	}

	.cws-cmd-row:hover {
		background: var(--nv-surface-hover);
	}

	.cws-cmd-row-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
	}

	.cws-cmd-row-snippet {
		color: var(--nv-text-3);
		font-weight: 400;
	}

	.cws-cmd-row-meta {
		font-size: var(--nv-text-label);
		color: var(--nv-text-3);
		flex-shrink: 0;
		max-width: 45%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cws-crew-row[data-context-open='true'] {
		background: var(--nv-surface-2);
	}

	.cws-pin-icon {
		display: inline-flex;
		align-items: center;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.cws-ctx-backdrop {
		position: fixed;
		inset: 0;
		z-index: 85;
	}

	.cws-ctx-menu {
		position: fixed;
		z-index: 90;
		min-width: 224px;
		max-width: 260px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-lg, 0 18px 44px rgba(0, 0, 0, 0.22));
		animation: cws-pop var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cws-ctx-item {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		padding: 10px 12px;
		border-radius: 12px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.cws-ctx-item:hover {
		background: var(--nv-surface-2);
	}

	.cws-ctx-item span {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cws-ctx-sep {
		height: 1px;
		margin: 4px 10px;
		background: var(--nv-border);
	}

	.cws-ctx-danger {
		color: var(--nv-danger);
	}

	.cws-ctx-danger:hover {
		background: var(--nv-danger-soft);
	}

	.cws-dlg-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.cws-dlg-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.cws-dlg-label {
		font-size: var(--nv-text-label);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.cws-dlg-input {
		width: 100%;
		min-width: 0;
		min-height: 40px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: var(--nv-text-body);
		outline: none;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.cws-dlg-input:focus {
		border-color: var(--nv-accent);
	}

	.cws-dlg-copy {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.cws-dlg-copy strong {
		color: var(--nv-text);
		font-weight: 600;
	}

	.cws-dlg-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	@media (max-width: 768px) {
		.cws-mobile-tabbar {
			display: grid;
			grid-template-columns: repeat(5, minmax(0, 1fr));
			flex-shrink: 0;
			padding: 6px 6px max(8px, env(safe-area-inset-bottom, 0px));
			border-top: 1px solid var(--nv-border);
			background: color-mix(in oklab, var(--nv-rail) 94%, transparent);
			backdrop-filter: blur(14px);
			-webkit-backdrop-filter: blur(14px);
		}

		.cws-m-tab {
			display: flex;
			flex-direction: column;
			align-items: center;
			justify-content: center;
			gap: 3px;
			min-width: 0;
			min-height: 48px;
			border: 0;
			border-radius: 10px;
			background: transparent;
			color: var(--nv-text-3);
			font-size: 11px;
			font-weight: 500;
			white-space: nowrap;
			text-decoration: none;
			cursor: pointer;
			-webkit-tap-highlight-color: transparent;
		}

		.cws-m-tab[data-active='true'] {
			color: var(--nv-accent-text);
			font-weight: 600;
		}

		.cws-m-tab-icon {
			position: relative;
			display: inline-flex;
			align-items: center;
			justify-content: center;
		}

		.cws-m-tab-badge {
			position: absolute;
			top: -5px;
			right: -9px;
			min-width: 15px;
			height: 15px;
			padding: 0 4px;
			border-radius: 999px;
			background: var(--nv-accent);
			color: var(--nv-accent-ink);
			font-size: 9.5px;
			font-weight: 700;
			line-height: 15px;
			text-align: center;
			font-variant-numeric: tabular-nums;
		}

		.cws-cmd-backdrop {
			padding: calc(14px + env(safe-area-inset-top, 0px)) 12px 16px;
		}

		.cws-cmd-panel {
			border-radius: 18px;
			max-height: 82dvh;
		}

		.cws-cmd-input {
			font-size: 16px;
		}

		.cws-cmd-row {
			min-height: 44px;
		}
	}

	@media (max-width: 640px) {
		.cws-dlg-actions {
			display: grid;
			grid-template-columns: 1fr 1fr;
		}

		.cws-dlg-actions :global(.nv-btn) {
			width: 100%;
		}
	}
</style>
