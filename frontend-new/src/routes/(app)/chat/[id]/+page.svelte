<script lang="ts">
	import { browser } from '$app/environment';
	import { m } from '$lib/paraglide/messages';
	import { crewIdOf } from '$lib/adapters/chat';
	import { CREW, type CrewId } from '$lib/ds/agents/crew';
	import { chatHeader, type ChatAction } from '$lib/chat/header.svelte';
	import { GROUPS_CHANGED_EVENT, formatGroupName, getDmAgentForSession, getGroupChat, rememberGroupChat } from '$lib/chat/dmThreads';
	import ChatView from '$lib/chat/ChatView.svelte';
	import ChatTopBar from '../../ChatTopBar.svelte';
	import ChatWorkspaceShell from '../../ChatWorkspaceShell.svelte';
	import CustomAgentDialog, { type ManagedAgent } from '../../CustomAgentDialog.svelte';
	import SupportSubChatsView from './SupportSubChatsView.svelte';

	const VALID_CREW = new Set<string>(CREW.map((c) => c.id));

	let { data } = $props();

	const header = chatHeader();
	const id = $derived(data.chat.id);
	const title = $derived(header.shown(id, 'title', data.chat.title));
	const pinned = $derived(header.shown(id, 'pinned', data.chat.pinned));
	const linkedProject = $derived(header.sessionId === id ? header.project : null);
	const filedProject = $derived(
		data.chat.inProjectId ? data.projects.find((p) => p.id === data.chat.inProjectId) ?? null : null,
	);
	const activeApp = $derived(
		linkedProject
			? { name: linkedProject.name, href: linkedProject.href }
			: filedProject
				? { name: filedProject.name, href: `/projects/${filedProject.id}` }
				: null,
	);
	const working = $derived(Boolean(header.crew.working));

	let groupTick = $state(0);
	$effect(() => {
		if (!browser) return;
		const onGroupsChanged = () => {
			groupTick += 1;
		};
		window.addEventListener(GROUPS_CHANGED_EVENT, onGroupsChanged);
		return () => window.removeEventListener(GROUPS_CHANGED_EVENT, onGroupsChanged);
	});

	const groupEntry = $derived.by(() => {
		void groupTick;
		return getGroupChat(id);
	});
	const dmKey = $derived(groupEntry ? null : getDmAgentForSession(id));
	const dmCrewId = $derived<CrewId | null>(dmKey && VALID_CREW.has(dmKey) ? (dmKey as CrewId) : null);
	const dmCustomMember = $derived(
		dmKey && !dmCrewId ? data.crew.rows.find((row) => row.name.toLowerCase() === dmKey.toLowerCase()) : undefined,
	);
	let manageOpen = $state(false);
	const managedAgent = $derived<ManagedAgent | null>(
		dmCustomMember?.isOwn && dmCustomMember.agentType
			? {
					agentType: dmCustomMember.agentType,
					name: dmCustomMember.name,
					role: dmCustomMember.role,
					look: dmCustomMember.look ?? 'koda',
					shape: dmCustomMember.shape,
					tone: dmCustomMember.tone,
				}
			: null,
	);

	function mascotOf(name: string | null | undefined): CrewId {
		if (!name) return 'nomi';
		const lower = name.trim().toLowerCase();
		const match = data.crew.rows.find((row) => row.name.toLowerCase() === lower);
		if (match?.agent) return match.agent;
		if (match?.look) return match.look;
		return crewIdOf(name);
	}

	const participants = $derived.by<CrewId[]>(() => {
		if (groupEntry) {
			return groupEntry.agents;
		}
		if (dmCustomMember) {
			return [dmCustomMember.look ?? 'koda'];
		}
		const list: CrewId[] = [];
		const add = (name: string | null | undefined) => {
			if (!name) return;
			const cid = mascotOf(name);
			if (!list.includes(cid)) list.push(cid);
		};
		if (dmCrewId && !list.includes(dmCrewId)) list.push(dmCrewId);
		for (const msg of data.messages) {
			if (msg.sender !== 'user') add(msg.agent_display_name);
		}
		for (const name of header.crew.replied) add(name);
		if (header.crew.working) add(header.crew.working);
		if (list.length === 0) list.push('nomi');
		return list;
	});

	const primaryAgent = $derived<CrewId>(
		dmCrewId ?? (dmCustomMember ? (dmCustomMember.look ?? 'koda') : header.crew.working ? mascotOf(header.crew.working) : (participants.at(-1) ?? 'nomi')),
	);

	const crewName = (cid: CrewId) =>
		data.crew.rows.find((row) => row.agent === cid)?.name ?? CREW.find((c) => c.id === cid)?.name ?? 'Nomi';

	const HIDDEN_ADDABLE = new Set<string>(['personality', 'supervisor']);

	const groupMembers = $derived.by(() => {
		const names = groupEntry?.memberNames;
		if (groupEntry && names?.length) {
			return names.map((name, idx) => {
				const row = data.crew.rows.find((r) => r.name.toLowerCase() === name.toLowerCase());
				return {
					agent: row?.agent ?? row?.look ?? groupEntry.agents[idx] ?? 'nomi',
					shape: row?.shape,
					tone: row?.tone,
					name: row?.name ?? name,
					role: row?.role,
				};
			});
		}
		return participants.map((cid) => {
			const row = data.crew.rows.find((r) => r.agent === cid);
			return {
				agent: cid,
				shape: row?.shape,
				tone: row?.tone,
				name: row?.name ?? crewName(cid),
				role: row?.role,
			};
		});
	});

	const addableCrew = $derived.by(() => {
		const present = new Set(groupMembers.map((member) => member.name.toLowerCase()));
		return data.crew.rows
			.filter((row) => (!row.agent || !HIDDEN_ADDABLE.has(row.agent)) && !present.has(row.name.toLowerCase()))
			.map((row) => ({
				agent: row.agent ?? row.look ?? 'koda',
				shape: row.shape,
				tone: row.tone,
				name: row.name,
				role: row.role,
			}));
	});

	const agentLabel = $derived.by(() => {
		if (groupEntry) return groupEntry.name;
		if (dmCustomMember) return dmCustomMember.name;
		if (dmKey && !dmCrewId) return dmKey;
		if (participants.length > 1) {
			const names = participants.slice(0, 2).map(crewName);
			return participants.length > 2 ? `${names.join(', ')} +${participants.length - 2}` : names.join(' & ');
		}
		return crewName(primaryAgent);
	});

	const activeDmAgent = $derived(
		participants.length <= 1 && !groupEntry
			? { id: primaryAgent, name: agentLabel, custom: Boolean(dmCustomMember) }
			: null,
	);

	$effect(() => {
		if (!groupEntry && participants.length > 1) {
			const names = participants.map(crewName);
			rememberGroupChat(id, participants, formatGroupName(names), names, false);
		}
	});

	let editValue = $state('');

	$effect(() => {
		if (header.renaming) {
			editValue = title;
		}
	});

	function commitRename(nextRaw: string) {
		const next = nextRaw.trim();
		header.renaming = false;
		if (next && next !== title) {
			header.handlers?.rename(next);
		}
	}

	function onAction(action: ChatAction) {
		header.handlers?.pick(action);
	}
</script>

<svelte:head><title>{title} · {m.app_name()}</title></svelte:head>

<ChatWorkspaceShell
	theme={data.theme}
	personName={data.person.name}
	recents={data.recents}
	unread={data.unread}
	usage={data.usage}
	crew={data.crew.rows}
	streaming={working}
	showBottomBar={false}
>
	{#snippet topbar()}
		{#if data.chat.chatType !== 'support_parent'}
			<div class="chat-desktop-bar">
				<ChatTopBar
					agent={primaryAgent}
					shape={dmCustomMember?.shape}
					tone={dmCustomMember?.tone}
					label={agentLabel}
					srTitle={title}
					{participants}
					{groupMembers}
					{addableCrew}
					{crewName}
					{working}
					parentBack={data.chat.parentSessionId ? { href: `/chat/${data.chat.parentSessionId}`, label: data.chat.parentTitle ?? 'Back' } : null}
					{activeApp}
					canLinkApp={data.projects.length > 0}
					canShare
					{pinned}
					hasProjects={data.projects.length > 0}
					renaming={header.renaming}
					bind:renameValue={editValue}
					customAgent={Boolean(managedAgent)}
					onManageAgent={managedAgent ? () => (manageOpen = true) : undefined}
					onAddCrew={(name) => header.handlers?.mention?.(name)}
					{onAction}
					onRenameCommit={commitRename}
					onRenameCancel={() => (header.renaming = false)}
				/>
			</div>
		{/if}
	{/snippet}

	{#if data.chat.chatType === 'support_parent'}
		<SupportSubChatsView title={data.chat.title} sessions={data.subSessions} />
	{:else}
		{#key id}
			<ChatView
				{data}
				dmAgent={activeDmAgent}
				groupTitle={groupEntry ? groupEntry.name : agentLabel}
				{groupMembers}
				{addableCrew}
				onManageCrew={managedAgent ? () => (manageOpen = true) : undefined}
				placeholder="Ask {agentLabel}…"
			/>
		{/key}
	{/if}
	<CustomAgentDialog bind:open={manageOpen} agent={managedAgent} sessionId={id} onclose={() => (manageOpen = false)} />
</ChatWorkspaceShell>

<style>
	@media (max-width: 767px) {
		.chat-desktop-bar {
			display: none;
		}
	}
</style>
