<script lang="ts">
	import {
		Bell,
		Bot,
		PanelLeftOpen,
		Layers,
		MessageSquarePlus,
		Pencil,
		Pin,
		PinOff,
		Plus,
		Search,
		SlidersHorizontal,
		Trash2,
		X,
	} from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { goto, invalidate } from '$app/navigation';
	import { refreshInBackground } from '$lib/navigation/refresh';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { ThinkingLevel } from '$lib/adapters/api';
	import { mentionOptions, modelMenu, starters } from '$lib/adapters/chat';
	import { BUILDERS } from '$lib/chat/builders';
	import { CREW, type CrewId } from '$lib/ds/agents/crew';
	import type { AgentShapeName, AgentTone } from '$lib/agentShapes';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { isWorking } from '$lib/adapters/shell';
	import { chatList, type ChatListRow as Row } from '$lib/chat/chatList';
	import { clock } from '$lib/clock';
	import { callJson } from '$lib/chat/client';
	import { chatHeader } from '$lib/chat/header.svelte';
	import { later } from '$lib/chat/later';
	import {
		GROUPS_CHANGED_EVENT,
		allBoundDmSessionIds,
		findDmRecentWithServer,
		forgetAgentDmSession,
		getDmAgentForSession,
		getMergedGroupChats,
		getPinnedAgents,
		getPinnedGroups,
		renameGroupChat,
		togglePinnedAgent,
		togglePinnedGroup,
		type GroupChatEntry,
	} from '$lib/chat/dmThreads';
	import { startChat } from '$lib/chat/start';
	import { blockedReason, composeMessage, extensionOf, formatBytes, kindLabel, progressParts } from '$lib/chat/attachments';
	import { ComposerUploads, type Chip } from '$lib/chat/uploads.svelte';
	import AuraChatComposer from '$lib/chat/AuraChatComposer.svelte';
	import { toasts } from '$lib/toasts';
	import { longPress } from '$lib/longPress';
	import { phoneView } from '$lib/phone.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import ChatTopBar from '../ChatTopBar.svelte';
	import ChatWorkspaceShell from '../ChatWorkspaceShell.svelte';
	import CustomAgentDialog, { type ManagedAgent } from '../CustomAgentDialog.svelte';
	import NewAgentDialog from '../NewAgentDialog.svelte';

	const LETTERS = ['A', 'B', 'C', 'D'] as const;
	const HIDDEN_CREW = new Set<string>(['personality', 'supervisor']);
	const CORE_CREW_ORDER: CrewId[] = [...BUILDERS, 'dana', 'kala'];

	type CrewHubItem = {
		key: string;
		agent: CrewId;
		agentType?: string;
		isCustom: boolean;
		shape?: AgentShapeName;
		tone?: AgentTone;
		name: string;
		role: string;
		href: string;
		dmRow: Row | null;
		preview: string;
		time: string;
		pinned: boolean;
		working: boolean;
	};

	type GroupMemberLook = {
		agent: CrewId;
		shape?: AgentShapeName;
		tone?: AgentTone;
		name: string;
	};

	type MobileSheetTarget =
		| { kind: 'row'; row: Row }
		| { kind: 'crew'; item: CrewHubItem };

	let { data } = $props();

	const time = clock();
	const header = chatHeader();
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());

	let query = $state('');
	let hubFilter = $state<'all' | 'active'>('all');
	let drawerOpen = $state(false);
	let createMenuOpen = $state(false);
	let retrying = $state(false);
	let sheet = $state<MobileSheetTarget | null>(null);
	let renameTarget = $state<Row | null>(null);
	let renameValue = $state('');
	let renameInput = $state<HTMLInputElement>();
	let renaming = $state(false);
	let newAgentOpen = $state(false);
	let managedAgent = $state<ManagedAgent | null>(null);
	let manageOpen = $state(false);
	let manageSessionId = $state<string | null>(null);
	let changes = $state<Record<string, { title?: string; pinned?: boolean }>>({});
	let storeTick = $state(0);

	$effect(() => {
		if (!browser) return;
		const bump = () => {
			storeTick += 1;
		};
		window.addEventListener(GROUPS_CHANGED_EVENT, bump);
		window.addEventListener('storage', bump);
		window.addEventListener('focus', bump);
		return () => {
			window.removeEventListener(GROUPS_CHANGED_EVENT, bump);
			window.removeEventListener('storage', bump);
			window.removeEventListener('focus', bump);
		};
	});

	$effect(() => {
		if (renameTarget) {
			requestAnimationFrame(() => {
				renameInput?.focus();
				renameInput?.select();
			});
		}
	});

	let draft = $state('');
	let field: HTMLTextAreaElement | undefined = $state();
	let picker: HTMLInputElement | undefined = $state();
	let modelKey = $state<string | null>(null);
	let thinking = $state<ThinkingLevel>('medium');
	let busy = $state(false);
	let liveNote = $state('');

	const uploads = new ComposerUploads({
		announce: ({ kind, name }) => {
			liveNote = kind === 'uploaded' ? m.files_live_uploaded({ name }) : kind === 'failed' ? m.files_live_failed({ name }) : m.files_live_rejected({ name });
		},
		discard: (id) => void fetch(`/attachments/${id}`, { method: 'DELETE', keepalive: true }).catch(() => undefined),
	});

	const sessions = $derived.by(() => {
		const leaving = new Set(header.leaving);
		return (data.sessions ?? [])
			.filter((session) => !leaving.has(session.id))
			.map((session) => {
				const change = changes[session.id];
				if (!change) return session;
				return {
					...session,
					title: change.title ?? session.title,
					pinned: change.pinned ?? session.pinned,
				};
			});
	});

	const list = $derived(
		chatList(sessions, {
			query: query.trim().startsWith('@') ? '' : query,
			filter: 'all',
			projects: data.projects,
			language,
			timeZone: time.timeZone,
			now: time.now,
		}),
	);

	const allRows = $derived(list.groups.flatMap((group) => group.rows));
	const rowById = $derived(new Map<string, Row>(allRows.map((row) => [row.id, row])));
	const latestDesktopChat = $derived(allRows.find((r) => !r.project) ?? allRows[0] ?? null);

	const mergedGroups = $derived.by(() => {
		void storeTick;
		return getMergedGroupChats(data.recents, data.crew.rows);
	});
	const groupById = $derived(new Map<string, GroupChatEntry>(mergedGroups.map((g) => [g.id, g])));
	const groupIdSet = $derived(new Set<string>(mergedGroups.map((g) => g.id)));
	const validChatIds = $derived(
		new Set(
			data.recents
				.filter((item) => item.kind === 'chat' && item.href.startsWith('/chat/'))
				.map((item) => item.href.slice('/chat/'.length)),
		),
	);
	const boundDmIds = $derived.by(() => {
		void storeTick;
		return allBoundDmSessionIds(validChatIds);
	});
	const fallbackNomiDm = $derived(
		data.recents.find((item) => {
			if (item.kind !== 'chat') return false;
			const sid = item.href.slice('/chat/'.length);
			if (boundDmIds.has(sid) || groupIdSet.has(sid)) return false;
			if (item.agents?.length && !item.agents.includes('chitchat')) return false;
			return true;
		}) ?? null,
	);

	const allCrewHubItems = $derived.by<CrewHubItem[]>(() => {
		void storeTick;
		const pinnedKeys = getPinnedAgents();
		const pinnedSet = new Set(pinnedKeys);
		const visibleRows = data.crew.rows.filter((row) => !row.agent || !HIDDEN_CREW.has(row.agent));

		const ordered: (typeof visibleRows)[number][] = [];
		const seen = new Set<string>();
		const pushRow = (row: (typeof visibleRows)[number] | undefined) => {
			if (!row) return;
			const dmKey = row.agent ? row.agent : row.name.toLowerCase();
			if (seen.has(dmKey)) return;
			seen.add(dmKey);
			ordered.push(row);
		};

		for (const cid of CORE_CREW_ORDER) {
			pushRow(visibleRows.find((r) => r.agent === cid));
		}
		for (const row of visibleRows) {
			if (!row.agent) pushRow(row);
		}

		const items: CrewHubItem[] = ordered.map((row) => {
			const isCustom = !row.agent;
			const agentId = row.agent ?? row.look ?? 'koda';
			const dmKey = isCustom ? row.name : agentId;
			const existing =
				findDmRecentWithServer(dmKey, data.recents, data.crew.rows, groupIdSet) ??
				(agentId === 'nomi' && !isCustom ? fallbackNomiDm : null);
			const dmId = existing?.href.startsWith('/chat/') ? existing.href.slice('/chat/'.length) : '';
			const dmRow = dmId ? (rowById.get(dmId) ?? null) : null;
			const href = existing
				? existing.href
				: row.agent
					? `/chat/new?crew=${row.agent}`
					: `/chat/new?agent=${encodeURIComponent(row.name)}`;
			const pinned = pinnedSet.has(dmKey.toLowerCase()) || Boolean(dmRow?.pinned);
			const working = Boolean(row.state || existing?.working || dmRow?.working);
			const preview = dmRow?.line?.trim() || row.role || 'Tap to chat';
			return {
				key: dmKey.toLowerCase(),
				agent: agentId,
				agentType: row.agentType,
				isCustom,
				shape: row.shape,
				tone: row.tone,
				name: row.name,
				role: row.role,
				href,
				dmRow,
				preview,
				time: dmRow?.time ?? existing?.when ?? '',
				pinned,
				working,
			};
		});

		if (items.length === 0) {
			for (const cid of ['nomi', 'koda', 'sora'] as const) {
				const def = CREW.find((c) => c.id === cid);
				items.push({
					key: cid,
					agent: cid,
					isCustom: false,
					name: def?.name ?? cid,
					role: '',
					href: `/chat/new?crew=${cid}`,
					dmRow: null,
					preview: 'Tap to chat',
					time: '',
					pinned: false,
					working: false,
				});
			}
		}

		return [...items.filter((item) => item.pinned), ...items.filter((item) => !item.pinned)];
	});

	const trimmedQuery = $derived(query.trim());
	const isMentionMode = $derived(trimmedQuery.startsWith('@'));
	const mentionTerm = $derived(isMentionMode ? trimmedQuery.slice(1).trim().toLowerCase() : '');
	const mentionJumpItems = $derived(
		isMentionMode
			? allCrewHubItems.filter(
					(item) =>
						!mentionTerm ||
						item.name.toLowerCase().includes(mentionTerm) ||
						item.role.toLowerCase().includes(mentionTerm),
				)
			: [],
	);
	const searchTerm = $derived(isMentionMode ? '' : trimmedQuery.toLowerCase());

	const boundCrewRowIds = $derived(
		new Set(allCrewHubItems.map((item) => item.dmRow?.id).filter((id): id is string => Boolean(id))),
	);

	const mobileGroupRows = $derived.by(() => {
		void storeTick;
		const pinnedGroups = new Set(getPinnedGroups());
		return allRows
			.filter((row) => groupById.has(row.id))
			.filter((row) => (hubFilter === 'active' ? Boolean(row.working) : true))
			.map((row) => ({ row, pinned: row.pinned || pinnedGroups.has(row.id) }))
			.sort((a, b) => Number(b.pinned) - Number(a.pinned))
			.map((entry) => entry.row);
	});

	const mobileProjectRows = $derived(
		allRows
			.filter((row) => !groupById.has(row.id) && Boolean(row.project))
			.filter((row) => (hubFilter === 'active' ? Boolean(row.working) : true)),
	);

	const mobileCrewItems = $derived(
		allCrewHubItems.filter((item) => {
			if (hubFilter === 'active' && !item.working) return false;
			if (!searchTerm) return true;
			return (
				item.name.toLowerCase().includes(searchTerm) ||
				item.role.toLowerCase().includes(searchTerm) ||
				item.preview.toLowerCase().includes(searchTerm) ||
				(item.dmRow ? item.dmRow.title.toLowerCase().includes(searchTerm) : false)
			);
		}),
	);

	const mobileExtraRows = $derived(
		allRows
			.filter((row) => !groupById.has(row.id) && !row.project && !boundCrewRowIds.has(row.id))
			.filter((row) => (hubFilter === 'active' ? Boolean(row.working) : true)),
	);

	const activeCount = $derived(
		allCrewHubItems.filter((i) => i.working).length +
			allRows.filter((r) => (groupById.has(r.id) || Boolean(r.project)) && Boolean(r.working)).length,
	);

	const hasAnyMobileContent = $derived(
		mobileGroupRows.length > 0 ||
			mobileProjectRows.length > 0 ||
			mobileCrewItems.length > 0 ||
			mobileExtraRows.length > 0,
	);

	function groupMembersFor(group: GroupChatEntry): GroupMemberLook[] {
		if (group.memberNames?.length) {
			return group.memberNames.slice(0, 3).map((name, idx) => {
				const match = data.crew.rows.find((r) => r.name.toLowerCase() === name.toLowerCase());
				return {
					agent: match?.agent ?? match?.look ?? group.agents[idx] ?? 'nomi',
					shape: match?.shape,
					tone: match?.tone,
					name: match?.name ?? name,
				};
			});
		}
		return group.agents.slice(0, 3).map((cid) => {
			const match = data.crew.rows.find((r) => r.agent === cid);
			return {
				agent: cid,
				shape: match?.shape,
				tone: match?.tone,
				name: match?.name ?? cid,
			};
		});
	}

	function rowLook(row: Row): { agent: CrewId; shape?: AgentShapeName; tone?: AgentTone } {
		void storeTick;
		const dmKey = getDmAgentForSession(row.id);
		if (dmKey) {
			const match = data.crew.rows.find(
				(r) => r.agent === dmKey || r.name.toLowerCase() === dmKey.toLowerCase(),
			);
			if (match) {
				return { agent: match.agent ?? match.look ?? 'koda', shape: match.shape, tone: match.tone };
			}
		}
		const session = sessions.find((s) => s.id === row.id);
		const lastType = session?.last_message?.agent_type ?? session?.agents?.at(-1);
		if (lastType) {
			const match = data.crew.rows.find((r) => r.agentType?.toLowerCase() === lastType.toLowerCase());
			if (match) {
				return { agent: match.agent ?? match.look ?? 'koda', shape: match.shape, tone: match.tone };
			}
		}
		return { agent: row.agent ?? 'nomi' };
	}

	function rowDisplayTitle(row: Row): string {
		const group = groupById.get(row.id);
		if (group) {
			return group.name;
		}
		return row.title;
	}

	function rowDisplayPreview(row: Row): string {
		const group = groupById.get(row.id);
		const title = rowDisplayTitle(row);
		if (row.line && row.line.trim().toLowerCase() !== title.trim().toLowerCase()) {
			return row.line;
		}
		if (group?.memberNames?.length) {
			return group.memberNames.join(', ');
		}
		return row.line || 'Tap to continue';
	}

	const crew = $derived(mentionOptions(data.crew.rows));
	const models = $derived(modelMenu(data.models, modelKey ?? data.models.current?.key ?? null));
	const modelLabel = $derived(models.flatMap((group) => group.models).find((option) => option.chosen)?.label ?? data.models.current?.label);
	const LEVELS: Record<ThinkingLevel, () => string> = {
		low: m.thinking_low,
		medium: m.thinking_medium,
		high: m.thinking_high,
		max: m.thinking_max,
	};
	const thinkingChoice = $derived({
		label: LEVELS[thinking](),
		value: thinking,
		levels: (Object.keys(LEVELS) as ThinkingLevel[]).map((value) => ({ value, label: LEVELS[value]() })),
	});
	const starterItems = $derived(
		starters(data.crew.rows).map((item) => ({
			label: item.text,
			agent: item.agent,
			prompt: item.text,
		})),
	);

	const blocked = $derived.by<string | true | undefined>(() => {
		const reason = blockedReason(uploads.chips);
		if (!reason) return undefined;
		if (reason.kind === 'uploading') return true;
		if (reason.kind === 'rejected') return m.files_hint_rejected({ name: reason.name });
		if (reason.kind === 'failed') return reason.count === 1 ? m.files_hint_failed_one() : m.files_hint_failed_many({ count: String(reason.count) });
		return undefined;
	});

	$effect(() => {
		if (!phone.current && data.sessions !== null && latestDesktopChat) {
			void goto(`/chat/${latestDesktopChat.id}`, { replaceState: true });
		}
	});

	$effect(() => {
		if (!data.sessions?.some(isWorking)) return;
		const timer = setInterval(() => {
			if (!document.hidden) void refreshInBackground('app:shell');
		}, 20_000);
		return () => clearInterval(timer);
	});

	function fileDetail(chip: Chip): string {
		if (chip.status === 'uploading') {
			const progress = m.files_progress(progressParts(chip.progress ?? 0, chip.size));
			return chip.again ? m.files_again({ progress }) : progress;
		}
		if (chip.status === 'failed') return "Couldn't upload. Tap retry.";
		if (chip.status === 'rejected') return extensionOf(chip.name) ? m.files_rejected({ ext: extensionOf(chip.name) }) : m.files_rejected_plain();
		return `${kindLabel({ name: chip.name, kind: chip.uploaded?.kind ?? '' })} · ${formatBytes(chip.size)}`;
	}

	function pickFiles(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		if (input.files?.length) uploads.add(Array.from(input.files));
		input.value = '';
	}

	async function start(text: string) {
		if (busy) return;
		busy = true;
		const payload = composeMessage(text, uploads.uploaded.map((file) => file.reference));
		const started = await startChat(payload, { model: modelKey, thinking });
		busy = false;
		if (started.kind === 'opened') {
			uploads.clear();
			return void goto(started.href, { replaceState: true });
		}
		draft = text;
		if (started.kind === 'offline') toasts.show({ kind: 'error', title: m.home_start_failed(), detail: m.home_start_offline() });
		else if (started.kind === 'signed_out') header.signedOutDraft = text;
		else toasts.show({ kind: 'error', title: m.home_start_failed() });
	}

	async function retry() {
		retrying = true;
		await invalidate('app:shell');
		retrying = false;
	}

	function patch(id: string, next: (typeof changes)[string]) {
		changes = { ...changes, [id]: { ...changes[id], ...next } };
	}

	async function saveRename(event: SubmitEvent) {
		event.preventDefault();
		const target = renameTarget;
		const next = renameValue.trim();
		if (!target || !next || renaming) return;
		const prevTitle = target.title;
		const prevGroup = groupById.get(target.id);
		renaming = true;
		renameTarget = null;
		patch(target.id, { title: next });
		if (prevGroup) renameGroupChat(target.id, next);
		const res = await callJson(`/chat/${target.id}/api/session`, { method: 'PATCH', body: { title: next } });
		renaming = false;
		if (!res.ok) {
			patch(target.id, { title: prevTitle });
			if (prevGroup) renameGroupChat(target.id, prevGroup.name);
			toasts.show({ kind: 'error', title: m.action_failed() });
			return;
		}
		toasts.show({ kind: 'info', title: 'Chat renamed' });
		void invalidate('app:shell');
	}

	async function togglePin(row: Row) {
		const next = !row.pinned;
		patch(row.id, { pinned: next });
		if (groupById.has(row.id)) {
			togglePinnedGroup(row.id);
			storeTick += 1;
		}
		const res = await callJson(`/chat/${row.id}/api/session`, { method: 'PATCH', body: { pinned: next } });
		if (!res.ok) {
			patch(row.id, { pinned: row.pinned });
			toasts.show({ kind: 'error', title: m.action_failed() });
			return;
		}
		toasts.show({ kind: 'info', title: next ? 'Pinned to top' : 'Unpinned' });
		void invalidate('app:shell');
	}

	async function toggleCrewPin(item: CrewHubItem) {
		const nextPinned = togglePinnedAgent(item.key);
		const nowPinned = nextPinned.includes(item.key);
		storeTick += 1;
		if (item.dmRow) {
			patch(item.dmRow.id, { pinned: nowPinned });
			const res = await callJson(`/chat/${item.dmRow.id}/api/session`, {
				method: 'PATCH',
				body: { pinned: nowPinned },
			});
			if (!res.ok) {
				patch(item.dmRow.id, { pinned: item.dmRow.pinned });
			} else {
				void invalidate('app:shell');
			}
		}
		toasts.show({ kind: 'info', title: nowPinned ? `${item.name} pinned` : `${item.name} unpinned` });
	}

	function openEditCrew(item: CrewHubItem) {
		if (!item.isCustom || !item.agentType) return;
		managedAgent = {
			agentType: item.agentType,
			name: item.name,
			role: item.role,
			look: item.agent,
			shape: item.shape,
			tone: item.tone,
		};
		manageSessionId = item.dmRow?.id ?? null;
		manageOpen = true;
	}

	function onBottomSearchKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && isMentionMode && mentionJumpItems.length > 0) {
			event.preventDefault();
			const first = mentionJumpItems[0];
			query = '';
			void goto(first.href);
		} else if (event.key === 'Escape' && query) {
			query = '';
		}
	}

	function removeChat(row: Row) {
		const key = `delete-chat:${row.id}`;
		header.leaving = [...header.leaving, row.id];
		later.schedule(
			key,
			async () => {
				const res = await callJson(`/chat/${row.id}/api/session`, { method: 'DELETE' });
				if (!res.ok) {
					header.leaving = header.leaving.filter((id) => id !== row.id);
					toasts.show({ kind: 'error', title: m.action_failed() });
				} else {
					forgetAgentDmSession(row.id);
					void invalidate('app:shell');
				}
			},
			5000,
		);
		toasts.show({
			kind: 'info',
			title: m.chat_deleted(),
			action: {
				label: m.action_undo(),
				onclick: () => {
					later.undo(key);
					header.leaving = header.leaving.filter((id) => id !== row.id);
				},
			},
		});
	}
</script>

<svelte:head><title>{m.chats_title()} · {m.app_name()}</title></svelte:head>

<input bind:this={picker} type="file" multiple hidden onchange={pickFiles} />
<span class="sr-only" aria-live="polite">{liveNote}</span>

<ChatWorkspaceShell
	theme={data.theme}
	personName={data.person.name}
	recents={data.recents}
	unread={data.unread}
	usage={data.usage}
	crew={data.crew.rows}
	streaming={busy}
	bind:drawerOpen
>
	{#snippet topbar()}
		{#if !phone.current}
			<ChatTopBar agent="nomi" label="Nomi" working={busy} />
		{/if}
	{/snippet}

	{#if phone.current}
		<div class="ch-mobile">
			<header class="ch-m-head">
				<button
					type="button"
					class="ch-m-glass"
					aria-label="Open navigation menu"
					onclick={() => (drawerOpen = true)}
				>
					<Icon icon={PanelLeftOpen} size={18} />
					{#if data.unread > 0}
						<span class="ch-m-unread-dot" aria-label={m.inbox_waiting({ count: data.unread })}></span>
					{/if}
				</button>
				<h1 class="ch-m-title">Crew</h1>
				<div class="ch-m-actions">
					<button
						type="button"
						class="ch-m-glass"
						aria-label="Create new"
						onclick={() => (createMenuOpen = true)}
					>
						<Icon icon={Plus} size={18} />
					</button>
					<a
						href="/inbox"
						class="ch-m-glass"
						aria-label={data.unread > 0 ? `Inbox (${m.inbox_waiting({ count: data.unread })})` : 'Inbox'}
					>
						<Icon icon={Bell} size={18} />
						{#if data.unread > 0}
							<span class="ch-m-unread-dot" aria-hidden="true"></span>
						{/if}
					</a>
				</div>
			</header>

			<div class="ch-m-scroll" data-nv-scroll>
				<div class="ch-m-filters" role="tablist" aria-label="Filter crew and chats">
					<button
						type="button"
						role="tab"
						aria-selected={hubFilter === 'all'}
						class="ch-m-filter-pill"
						data-active={hubFilter === 'all'}
						onclick={() => (hubFilter = 'all')}
					>
						All
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={hubFilter === 'active'}
						class="ch-m-filter-pill"
						data-active={hubFilter === 'active'}
						onclick={() => (hubFilter = 'active')}
					>
						<span>Active</span>
						{#if activeCount > 0}
							<span class="ch-m-filter-count">{activeCount}</span>
						{/if}
					</button>
				</div>

				{#snippet mobileChatRow(row: Row, kind: 'group' | 'project' | 'extra')}
					{@const group = kind === 'group' ? groupById.get(row.id) : undefined}
					{@const look = kind === 'extra' ? rowLook(row) : null}
					{@const displayTitle = kind === 'project' && row.project ? row.project.name : rowDisplayTitle(row)}
					{@const displayPreview = kind === 'project' ? (row.line || 'App building room') : rowDisplayPreview(row)}
					<a
						href={row.href}
						class="ch-m-row"
						use:longPress={() => (sheet = { kind: 'row', row })}
					>
						<span class="ch-m-row-icon" data-group={group ? 'true' : undefined}>
							{#if group}
								<span class="ch-m-stack" aria-hidden="true">
									{#each groupMembersFor(group) as member, idx (idx)}
										<span class="ch-m-stack-item">
											<Mascot
												agent={member.agent}
												shape={member.shape}
												tone={member.tone}
												size={20}
												live
												mood={row.working ? 'thinking' : 'idle'}
											/>
										</span>
									{/each}
								</span>
							{:else if kind === 'project'}
								<span class="ch-m-cluster" aria-hidden="true">
									<Mascot agent="nomi" size={16} live={false} />
									<Mascot agent="koda" size={16} live={false} />
									<Mascot agent="sora" size={16} live={false} />
									<Mascot agent="iris" size={16} live={false} />
								</span>
							{:else if look}
								<Mascot
									agent={look.agent}
									shape={look.shape}
									tone={look.tone}
									size={32}
									live
									mood={row.working ? 'thinking' : 'idle'}
								/>
							{/if}
							{#if row.working}
								<span class="ch-m-dot" aria-label="Working"></span>
							{/if}
						</span>
						<span class="ch-m-row-body">
							<span class="ch-m-row-top">
								<span class="ch-m-row-title-wrap">
									<span class="ch-m-row-name">{displayTitle}</span>
									{#if row.pinned}
										<span class="ch-m-pin-icon" aria-label="Pinned">
											<Icon icon={Pin} size={12} />
										</span>
									{/if}
								</span>
								{#if row.time}
									<span class="ch-m-row-time">{row.time}</span>
								{/if}
							</span>
							<span class="ch-m-row-preview">{displayPreview}</span>
						</span>
					</a>
				{/snippet}

				{#if data.sessions === null}
					<div class="ch-m-state">
						<StateBanner
							kind="error"
							title="Couldn’t load your crew"
							detail="Check your connection and try again."
							actionLabel={retrying ? 'Retrying…' : m.action_retry()}
							onAction={retry}
						/>
					</div>
				{:else if !hasAnyMobileContent}
					<div class="ch-m-empty">
						<Mascot agent="nomi" size={32} live />
						<p class="ch-m-empty-title">
							{hubFilter === 'active'
								? 'No crew working right now'
								: searchTerm
									? 'No matches found'
									: 'Start chatting with your crew'}
						</p>
						<p class="ch-m-empty-sub">
							{hubFilter === 'active'
								? 'Switch back to All to see your crew and groups.'
								: searchTerm
									? 'Try another search term, or type @ to jump to a crew member.'
									: 'Tap + to add custom crew or start a fresh chat.'}
						</p>
						{#if hubFilter === 'active' || searchTerm}
							<Button
								variant="secondary"
								size="sm"
								onclick={() => {
									hubFilter = 'all';
									query = '';
								}}
							>
								Show all
							</Button>
						{/if}
					</div>
				{:else}
					<div class="ch-m-sections">
						{#if mobileGroupRows.length > 0}
							<section class="ch-m-section" aria-label="Groups">
								<div class="ch-m-sec-bar">
									<h2 class="ch-m-sec-head">Groups</h2>
								</div>
								<div class="ch-m-list" role="list">
									{#each mobileGroupRows as row (row.id)}
										{@render mobileChatRow(row, 'group')}
									{/each}
								</div>
							</section>
						{/if}

						{#if mobileProjectRows.length > 0}
							<section class="ch-m-section" aria-label="Project rooms">
								<div class="ch-m-sec-bar">
									<h2 class="ch-m-sec-head">Project rooms</h2>
								</div>
								<div class="ch-m-list" role="list">
									{#each mobileProjectRows as row (row.id)}
										{@render mobileChatRow(row, 'project')}
									{/each}
								</div>
							</section>
						{/if}

						{#if mobileCrewItems.length > 0}
							<section class="ch-m-section" aria-label="Crew">
								<div class="ch-m-sec-bar">
									<h2 class="ch-m-sec-head">Crew</h2>
									<button
										type="button"
										class="ch-m-sec-action"
										onclick={() => (newAgentOpen = true)}
									>
										<Icon icon={Plus} size={13} />
										<span>New crew</span>
									</button>
								</div>
								<div class="ch-m-list" role="list">
									{#each mobileCrewItems as item (item.key)}
										<a
											href={item.href}
											class="ch-m-row"
											use:longPress={() => (sheet = { kind: 'crew', item })}
										>
											<span class="ch-m-row-icon">
												<Mascot
													agent={item.agent}
													shape={item.shape}
													tone={item.tone}
													size={32}
													live
													mood={item.working ? 'thinking' : 'idle'}
												/>
												{#if item.working}
													<span class="ch-m-dot" aria-label="Working"></span>
												{/if}
											</span>
											<span class="ch-m-row-body">
												<span class="ch-m-row-top">
													<span class="ch-m-row-title-wrap">
														<span class="ch-m-row-name">{item.name}</span>
														{#if item.pinned}
															<span class="ch-m-pin-icon" aria-label="Pinned">
																<Icon icon={Pin} size={12} />
															</span>
														{/if}
													</span>
													{#if item.time}
														<span class="ch-m-row-time">{item.time}</span>
													{/if}
												</span>
												<span class="ch-m-row-preview">{item.preview}</span>
											</span>
										</a>
									{/each}
								</div>
							</section>
						{/if}

						{#if mobileExtraRows.length > 0}
							<section class="ch-m-section" aria-label="Other chats">
								<div class="ch-m-sec-bar">
									<h2 class="ch-m-sec-head">Other chats</h2>
								</div>
								<div class="ch-m-list" role="list">
									{#each mobileExtraRows as row (row.id)}
										{@render mobileChatRow(row, 'extra')}
									{/each}
								</div>
							</section>
						{/if}
					</div>
				{/if}
			</div>

			<div class="ch-m-bottom-dock">
				{#if isMentionMode}
					<div class="ch-m-mention-sheet" role="listbox" aria-label="Start a chat with crew">
						<span class="ch-m-mention-head">Start a chat with</span>
						{#if mentionJumpItems.length === 0}
							<p class="ch-m-mention-empty">No matching crew</p>
						{:else}
							{#each mentionJumpItems as item (item.key)}
								<a
									href={item.href}
									role="option"
									aria-selected="false"
									class="ch-m-mention-item"
									onclick={() => (query = '')}
								>
									<Mascot agent={item.agent} shape={item.shape} tone={item.tone} size={20} live />
									<span class="ch-m-mention-name">{item.name}</span>
									<span class="ch-m-mention-role">{item.role}</span>
								</a>
							{/each}
						{/if}
					</div>
				{/if}
				<label class="ch-m-bottom-pill">
					<Icon icon={Search} size={16} />
					<input
						bind:value={query}
						type="search"
						enterkeyhint="search"
						placeholder="Search or type @ to start a chat"
						aria-label="Search or type @ to start a chat"
						onkeydown={onBottomSearchKeydown}
						class="outline-none"
					/>
					{#if query}
						<button
							type="button"
							class="ch-m-clear"
							aria-label="Clear search"
							onclick={() => (query = '')}
						>
							<Icon icon={X} size={14} />
						</button>
					{/if}
				</label>
			</div>
		</div>

		<Dialog
			open={createMenuOpen}
			title="Start something new"
			size="sm"
			onclose={() => (createMenuOpen = false)}
		>
			<div class="ch-sheet-list">
				<button
					type="button"
					class="ch-sheet-row"
					onclick={() => {
						createMenuOpen = false;
						newAgentOpen = true;
					}}
				>
					<span class="ch-sheet-ic"><Icon icon={Bot} size={18} /></span>
					<span class="ch-sheet-label">New crew</span>
				</button>
				<button
					type="button"
					class="ch-sheet-row"
					onclick={() => {
						createMenuOpen = false;
						void goto('/chat/new');
					}}
				>
					<span class="ch-sheet-ic"><Icon icon={MessageSquarePlus} size={18} /></span>
					<span class="ch-sheet-label">New chat</span>
				</button>
				<button
					type="button"
					class="ch-sheet-row"
					onclick={() => {
						createMenuOpen = false;
						void goto('/projects?new=1');
					}}
				>
					<span class="ch-sheet-ic"><Icon icon={Layers} size={18} /></span>
					<span class="ch-sheet-label">New app</span>
				</button>
			</div>
		</Dialog>

		<Dialog
			open={sheet !== null}
			title={sheet ? (sheet.kind === 'crew' ? sheet.item.name : rowDisplayTitle(sheet.row)) : 'Crew'}
			onclose={() => (sheet = null)}
		>
			{#if sheet && sheet.kind === 'crew'}
				{@const item = sheet.item}
				<div class="ch-sheet-list">
					<button
						type="button"
						class="ch-sheet-row"
						onclick={() => {
							const href = item.href;
							sheet = null;
							void goto(href);
						}}
					>
						<span class="ch-sheet-ic"><Icon icon={MessageSquarePlus} size={18} /></span>
						<span class="ch-sheet-label">Open chat</span>
					</button>
					<button
						type="button"
						class="ch-sheet-row"
						onclick={() => {
							const chosen = item;
							sheet = null;
							void toggleCrewPin(chosen);
						}}
					>
						<span class="ch-sheet-ic"><Icon icon={item.pinned ? PinOff : Pin} size={18} /></span>
						<span class="ch-sheet-label">{item.pinned ? m.chat_unpin_top() : m.chat_pin_top()}</span>
					</button>
					{#if item.isCustom && item.agentType}
						<button
							type="button"
							class="ch-sheet-row"
							onclick={() => {
								const chosen = item;
								sheet = null;
								openEditCrew(chosen);
							}}
						>
							<span class="ch-sheet-ic"><Icon icon={SlidersHorizontal} size={18} /></span>
							<span class="ch-sheet-label">Edit crew</span>
						</button>
					{/if}
					{#if item.dmRow}
						<span class="ch-sheet-divider" role="separator"></span>
						<button
							type="button"
							class="ch-sheet-row ch-sheet-row-danger"
							onclick={() => {
								const targetRow = item.dmRow;
								sheet = null;
								if (targetRow) removeChat(targetRow);
							}}
						>
							<span class="ch-sheet-ic"><Icon icon={Trash2} size={18} /></span>
							<span class="ch-sheet-label">{m.chat_delete()}</span>
						</button>
					{/if}
				</div>
			{:else if sheet && sheet.kind === 'row'}
				{@const row = sheet.row}
				<div class="ch-sheet-list">
					<button
						type="button"
						class="ch-sheet-row"
						onclick={() => {
							const chosen = row;
							sheet = null;
							void togglePin(chosen);
						}}
					>
						<span class="ch-sheet-ic"><Icon icon={row.pinned ? PinOff : Pin} size={18} /></span>
						<span class="ch-sheet-label">{row.pinned ? m.chat_unpin_top() : m.chat_pin_top()}</span>
					</button>
					<button
						type="button"
						class="ch-sheet-row"
						onclick={() => {
							const chosen = row;
							sheet = null;
							renameValue = rowDisplayTitle(chosen);
							renameTarget = chosen;
						}}
					>
						<span class="ch-sheet-ic"><Icon icon={Pencil} size={18} /></span>
						<span class="ch-sheet-label">{m.chat_rename()}</span>
					</button>
					<span class="ch-sheet-divider" role="separator"></span>
					<button
						type="button"
						class="ch-sheet-row ch-sheet-row-danger"
						onclick={() => {
							const chosen = row;
							sheet = null;
							removeChat(chosen);
						}}
					>
						<span class="ch-sheet-ic"><Icon icon={Trash2} size={18} /></span>
						<span class="ch-sheet-label">{m.chat_delete()}</span>
					</button>
				</div>
			{/if}
		</Dialog>

		<Dialog
			open={renameTarget !== null}
			title={m.chat_rename()}
			size="sm"
			onclose={() => (renameTarget = null)}
		>
			<form class="ch-rename-form" onsubmit={saveRename}>
				<label class="ch-rename-label" for="ch-mobile-rename">{m.chat_rename_field()}</label>
				<input
					id="ch-mobile-rename"
					bind:this={renameInput}
					bind:value={renameValue}
					type="text"
					required
					class="ch-rename-input outline-none"
				/>
				<div class="ch-rename-actions">
					<Button variant="secondary" onclick={() => (renameTarget = null)}>
						{m.action_cancel()}
					</Button>
					<Button type="submit" variant="primary" disabled={!renameValue.trim() || renaming}>
						{m.chat_rename_save()}
					</Button>
				</div>
			</form>
		</Dialog>

		<NewAgentDialog bind:open={newAgentOpen} onclose={() => (newAgentOpen = false)} />
		<CustomAgentDialog
			bind:open={manageOpen}
			agent={managedAgent}
			sessionId={manageSessionId}
			onclose={() => {
				manageOpen = false;
				managedAgent = null;
				manageSessionId = null;
			}}
		/>
	{:else if data.sessions === null}
		<div class="ch-desk-state">
			<StateBanner
				kind="error"
				title="Couldn’t load your chats"
				detail="Check your connection and try again."
				actionLabel={retrying ? 'Retrying…' : m.action_retry()}
				onAction={retry}
			/>
		</div>
	{:else}
		<div class="ch-desk-empty">
			<div class="ch-desk-scroll" data-nv-scroll>
				<div class="ch-desk-bottom">
					<div class="ch-welcome-row">
						<span class="ch-welcome-mascot">
							<Mascot agent="nomi" size={32} live mood={busy ? 'thinking' : 'idle'} />
						</span>
						<div class="ch-welcome-card">
							<h1 class="ch-desk-heading">{m.chat_blank_title()}</h1>
							<div class="ch-prompt-box">
								<p class="ch-prompt-title">What should I start on?</p>
								<div class="ch-options">
									{#each starterItems.slice(0, 3) as item, idx (item.prompt)}
										<button type="button" class="ch-opt-row" onclick={() => void start(item.prompt)}>
											<span class="ch-opt-key">{LETTERS[idx]}</span>
											<span class="ch-opt-text">{item.label}</span>
										</button>
									{/each}
									<button type="button" class="ch-opt-row ch-opt-muted" onclick={() => field?.focus()}>
										<span class="ch-opt-key">{LETTERS[Math.min(starterItems.length, 3)] ?? 'D'}</span>
										<span class="ch-opt-text">Something else</span>
									</button>
								</div>
							</div>
						</div>
					</div>
				</div>
			</div>

			<div class="ch-desk-dock">
				<div class="ch-desk-dock-inner">
					{#snippet desktopFiles()}
						{#if uploads.chips.length > 0}
							<div class="ch-chips">
								{#each uploads.chips as chip (chip.key)}
									<FileChip
										name={chip.name}
										status={chip.status}
										detail={fileDetail(chip)}
										progress={chip.progress}
										removeLabel={m.files_remove()}
										retryLabel={m.files_retry()}
										onremove={() => uploads.remove(chip.key)}
										onretry={() => uploads.retry(chip.key)}
									/>
								{/each}
							</div>
						{/if}
					{/snippet}
					<AuraChatComposer
						bind:value={draft}
						bind:field
						{busy}
						pickerAbove
						{crew}
						model={modelLabel}
						{models}
						thinking={thinkingChoice}
						attached={uploads.uploaded.length > 0}
						{blocked}
						files={uploads.chips.length > 0 ? desktopFiles : undefined}
						onattach={() => picker?.click()}
						onsend={(text) => void start(text)}
						onmodel={(key) => (modelKey = key)}
						onthinking={(level) => (thinking = level as ThinkingLevel)}
					/>
				</div>
			</div>
		</div>
	{/if}
</ChatWorkspaceShell>

<style>
	.ch-desk-state {
		max-width: 520px;
		margin: 64px auto;
		padding: 0 20px;
	}

	.ch-desk-empty {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-height: 0;
	}

	.ch-desk-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		padding: 24px 24px 14px;
	}

	.ch-desk-bottom {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.ch-welcome-row {
		display: flex;
		align-items: flex-end;
		gap: 10px;
		max-width: 520px;
	}

	.ch-welcome-mascot {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		margin-bottom: 4px;
	}

	.ch-welcome-card {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: 20px 20px 20px 6px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-sm);
	}

	.ch-desk-heading {
		margin: 0;
		font-size: 15px;
		font-weight: 500;
		line-height: 1.45;
		color: var(--nv-text);
	}

	.ch-prompt-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ch-prompt-title {
		margin: 0 0 2px;
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ch-options {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ch-opt-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 8px;
		border-radius: 10px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		line-height: 1.4;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ch-opt-row:hover {
		background: var(--nv-surface-2);
	}

	.ch-opt-muted {
		color: var(--nv-text-3);
	}

	.ch-opt-muted:hover {
		color: var(--nv-text-2);
	}

	.ch-opt-key {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 600;
		flex-shrink: 0;
	}

	.ch-opt-text {
		min-width: 0;
		flex: 1;
	}

	.ch-desk-dock {
		flex-shrink: 0;
		padding: 0 48px 24px;
	}

	@media (max-width: 1023px) {
		.ch-desk-dock {
			padding: 0 16px 16px;
		}
	}

	.ch-desk-dock-inner {
		width: 100%;
		max-width: 720px;
		margin: 0 auto;
	}

	.ch-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.ch-mobile {
		position: relative;
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.ch-m-head {
		position: absolute;
		top: 0;
		inset-inline: 0;
		z-index: 20;
		display: grid;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		gap: 8px;
		padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 14px;
		background: linear-gradient(
			to bottom,
			var(--nv-bg) 55%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.ch-m-head > * {
		pointer-events: auto;
	}

	.ch-m-head > :first-child {
		justify-self: start;
	}

	.ch-m-title {
		margin: 0;
		justify-self: center;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.ch-m-actions {
		justify-self: end;
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.ch-m-glass {
		position: relative;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 82%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		text-decoration: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		flex-shrink: 0;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.ch-m-glass:active {
		transform: scale(0.94);
	}

	.ch-m-unread-dot {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.ch-m-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior-y: contain;
		display: flex;
		flex-direction: column;
		padding: calc(68px + env(safe-area-inset-top, 0px)) 0 calc(92px + env(safe-area-inset-bottom, 0px));
	}

	.ch-m-filters {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 0 16px 8px;
	}

	.ch-m-filter-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 32px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ch-m-filter-pill[data-active='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: 600;
	}

	.ch-m-filter-count {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 11px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ch-m-sections {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ch-m-section {
		display: flex;
		flex-direction: column;
	}

	.ch-m-sec-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 6px 16px 2px;
	}

	.ch-m-sec-head {
		margin: 0;
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.01em;
		color: var(--nv-text-3);
	}

	.ch-m-sec-action {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-height: 28px;
		padding: 0 8px;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.ch-m-sec-action:active {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ch-m-state {
		padding: 16px;
	}

	.ch-m-empty {
		padding: 48px 24px;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.ch-m-empty-title {
		margin: 4px 0 0;
		font-size: 16px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.ch-m-empty-sub {
		margin: 0 0 6px;
		max-width: 280px;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ch-m-list {
		display: flex;
		flex-direction: column;
		padding: 2px 8px 0;
	}

	.ch-m-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 64px;
		padding: 10px 10px;
		border-radius: 16px;
		text-decoration: none;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.ch-m-row:active {
		background: var(--nv-surface-2);
	}

	.ch-m-row-icon {
		position: relative;
		width: 44px;
		height: 40px;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.ch-m-cluster {
		display: grid;
		grid-template-columns: repeat(2, 16px);
		grid-template-rows: repeat(2, 16px);
		gap: 2px;
		align-items: center;
		justify-items: center;
	}

	.ch-m-stack {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.ch-m-stack-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.ch-m-stack-item + .ch-m-stack-item {
		margin-left: -8px;
	}

	.ch-m-dot {
		position: absolute;
		right: 0;
		bottom: 0;
		width: 9px;
		height: 9px;
		border-radius: 999px;
		background: var(--nv-accent);
		border: 2px solid var(--nv-bg);
	}

	.ch-m-row-body {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}

	.ch-m-row-top {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 8px;
	}

	.ch-m-row-title-wrap {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		min-width: 0;
		flex: 1;
	}

	.ch-m-pin-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ch-m-row-name {
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ch-m-row-time {
		font-size: 12px;
		color: var(--nv-text-3);
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
	}

	.ch-m-row-preview {
		font-size: 13.5px;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ch-m-bottom-dock {
		position: absolute;
		bottom: 0;
		inset-inline: 0;
		z-index: 25;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 16px 14px calc(12px + env(safe-area-inset-bottom, 0px));
		background: linear-gradient(
			to top,
			var(--nv-bg) 62%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.ch-m-bottom-dock > * {
		pointer-events: auto;
	}

	.ch-m-bottom-pill {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 48px;
		padding: 0 14px 0 16px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		color: var(--nv-text-3);
		box-shadow: var(--nv-shadow-md);
		transition: border-color var(--nv-dur-fast) ease;
	}

	.ch-m-bottom-pill:focus-within {
		border-color: var(--nv-accent);
		color: var(--nv-text-2);
	}

	.ch-m-bottom-pill input {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 16px;
	}

	.ch-m-bottom-pill input::placeholder {
		color: var(--nv-text-3);
	}

	.ch-m-bottom-pill input::-webkit-search-cancel-button {
		-webkit-appearance: none;
		appearance: none;
	}

	.ch-m-clear {
		width: 28px;
		height: 28px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		flex-shrink: 0;
	}

	.ch-m-mention-sheet {
		display: flex;
		flex-direction: column;
		gap: 2px;
		max-height: min(260px, 40dvh);
		overflow-y: auto;
		padding: 6px;
		border-radius: 18px;
		border: 1px solid var(--nv-border-strong);
		background: color-mix(in oklab, var(--nv-elevated) 94%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		box-shadow: var(--nv-shadow-float);
	}

	.ch-m-mention-head {
		padding: 6px 10px 4px;
		font-size: 11.5px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.ch-m-mention-empty {
		margin: 0;
		padding: 10px;
		font-size: 13px;
		color: var(--nv-text-3);
		text-align: center;
	}

	.ch-m-mention-item {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 44px;
		padding: 8px 10px;
		border-radius: 12px;
		text-decoration: none;
		color: var(--nv-text);
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease;
	}

	.ch-m-mention-item:active {
		background: var(--nv-surface-2);
	}

	.ch-m-mention-name {
		font-size: 14.5px;
		font-weight: 600;
		color: var(--nv-text);
		flex-shrink: 0;
	}

	.ch-m-mention-role {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	@media (max-width: 359px) {
		.ch-m-glass {
			width: 38px;
			height: 38px;
		}
	}

	.ch-sheet-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ch-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 48px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 0;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ch-sheet-row:active {
		background: var(--nv-surface-2);
		transform: scale(0.99);
	}

	.ch-sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.ch-sheet-label {
		flex: 1;
		min-width: 0;
		font-size: 15px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.ch-sheet-divider {
		height: 1px;
		margin: 6px 4px;
		background: var(--nv-border);
	}

	.ch-sheet-row-danger .ch-sheet-ic,
	.ch-sheet-row-danger .ch-sheet-label {
		color: var(--nv-danger);
	}

	.ch-rename-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ch-rename-label {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ch-rename-input {
		width: 100%;
		height: 44px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 16px;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.ch-rename-input:focus {
		border-color: var(--nv-accent);
	}

	.ch-rename-actions {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
	}

	.ch-rename-actions :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}
</style>
