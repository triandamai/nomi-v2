import { browser } from '$app/environment';
import { crewOf, type Recent } from '$lib/adapters/shell';
import { CREW, type CrewId } from '$lib/ds/agents/crew';

const DM_STORAGE_KEY = 'nomi:agent-dm:v1';
const GROUP_STORAGE_KEY = 'nomi:agent-groups:v1';
const PINNED_AGENTS_KEY = 'nomi:pinned-agents:v1';
const PINNED_GROUPS_KEY = 'nomi:pinned-groups:v1';

type DmMap = Record<string, string>;

export const GROUPS_CHANGED_EVENT = 'nomi:groups-changed';

export type GroupChatEntry = {
	id: string;
	agents: CrewId[];
	name: string;
	memberNames?: string[];
};

export function formatGroupName(names: string[]): string {
	const clean = names.map((n) => n.trim()).filter(Boolean);
	if (clean.length <= 1) return clean[0] ?? 'Group';
	if (clean.length === 2) return `${clean[0]} & ${clean[1]}`;
	if (clean.length === 3) return `${clean[0]}, ${clean[1]} & ${clean[2]}`;
	return `${clean[0]}, ${clean[1]} +${clean.length - 2}`;
}

function readDmMap(): DmMap {
	if (!browser) return {};
	try {
		const raw = localStorage.getItem(DM_STORAGE_KEY);
		if (!raw) return {};
		const parsed = JSON.parse(raw) as unknown;
		if (!parsed || typeof parsed !== 'object') return {};
		const clean: DmMap = {};
		for (const [k, v] of Object.entries(parsed as Record<string, unknown>)) {
			if (typeof v === 'string' && v) clean[k.toLowerCase()] = v;
		}
		return clean;
	} catch {
		return {};
	}
}

function writeDmMap(map: DmMap) {
	if (!browser) return;
	try {
		localStorage.setItem(DM_STORAGE_KEY, JSON.stringify(map));
	} catch {
		// Ignore storage quota errors in private browsing.
	}
}

function readGroups(): GroupChatEntry[] {
	if (!browser) return [];
	try {
		const raw = localStorage.getItem(GROUP_STORAGE_KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw) as unknown;
		if (!Array.isArray(parsed)) return [];
		const seen = new Set<string>();
		const result: GroupChatEntry[] = [];
		for (const item of parsed) {
			if (
				!item ||
				typeof item !== 'object' ||
				typeof (item as GroupChatEntry).id !== 'string' ||
				!(item as GroupChatEntry).id ||
				!Array.isArray((item as GroupChatEntry).agents) ||
				typeof (item as GroupChatEntry).name !== 'string'
			) {
				continue;
			}
			const entry = item as GroupChatEntry;
			if (seen.has(entry.id)) continue;
			seen.add(entry.id);
			result.push(entry);
		}
		return result;
	} catch {
		return [];
	}
}

function writeGroups(groups: GroupChatEntry[]) {
	if (!browser) return;
	try {
		localStorage.setItem(GROUP_STORAGE_KEY, JSON.stringify(groups));
		window.dispatchEvent(new Event(GROUPS_CHANGED_EVENT));
	} catch {
		// Ignore storage quota errors in private browsing.
	}
}

export function rememberAgentDm(agentKey: string, sessionId: string) {
	if (!agentKey.trim() || !sessionId.trim()) return;
	const map = readDmMap();
	map[agentKey.trim().toLowerCase()] = sessionId.trim();
	writeDmMap(map);
}

export function unbindAgentDmSession(sessionId: string) {
	if (!sessionId.trim()) return;
	const map = readDmMap();
	let changed = false;
	for (const [key, value] of Object.entries(map)) {
		if (value === sessionId) {
			delete map[key];
			changed = true;
		}
	}
	if (changed) writeDmMap(map);
}

export function rememberGroupChat(
	sessionId: string,
	agents: CrewId[],
	name: string,
	memberNames?: string[],
	bump = false,
) {
	if (!sessionId.trim() || agents.length < 2) return;
	const list = agents.slice(0, 6);
	const cleanNames = memberNames?.map((n) => n.trim()).filter(Boolean);
	const groups = readGroups();
	const entry: GroupChatEntry = {
		id: sessionId,
		agents: list,
		name,
		...(cleanNames && cleanNames.length >= 2 ? { memberNames: cleanNames } : {}),
	};
	const existingIndex = groups.findIndex((g) => g.id === sessionId);
	if (existingIndex >= 0 && !bump) {
		const prev = groups[existingIndex];
		const unchanged =
			prev.name === entry.name &&
			prev.agents.length === entry.agents.length &&
			prev.agents.every((a, i) => a === entry.agents[i]) &&
			(prev.memberNames?.join('|') ?? '') === (entry.memberNames?.join('|') ?? '');
		if (unchanged) return;
		groups[existingIndex] = entry;
		writeGroups(groups);
	} else if (!bump) {
		const next = groups.length >= 50 ? [...groups.slice(0, 49), entry] : [...groups, entry];
		writeGroups(next);
	} else {
		const filtered = groups.filter((g) => g.id !== sessionId);
		filtered.unshift(entry);
		writeGroups(filtered.slice(0, 50));
	}
	unbindAgentDmSession(sessionId);
}

export function getGroupChats(validSessionIds?: Set<string>): GroupChatEntry[] {
	const groups = readGroups();
	if (!validSessionIds) return groups;
	return groups.filter((g) => validSessionIds.has(g.id));
}

export function getGroupChat(sessionId: string): GroupChatEntry | null {
	return readGroups().find((g) => g.id === sessionId) ?? null;
}

export function allGroupSessionIds(validSessionIds?: Set<string>): Set<string> {
	return new Set(getGroupChats(validSessionIds).map((g) => g.id));
}

export function renameGroupChat(sessionId: string, nextName: string) {
	const clean = nextName.trim();
	if (!sessionId.trim() || !clean) return;
	const groups = readGroups();
	const idx = groups.findIndex((g) => g.id === sessionId);
	if (idx < 0) return;
	groups[idx] = { ...groups[idx], name: clean };
	writeGroups(groups);
}

export function getPinnedGroups(): string[] {
	if (!browser) return [];
	try {
		const raw = localStorage.getItem(PINNED_GROUPS_KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw) as unknown;
		return Array.isArray(parsed) ? parsed.filter((v): v is string => typeof v === 'string' && v.length > 0) : [];
	} catch {
		return [];
	}
}

export function togglePinnedGroup(sessionId: string): string[] {
	const key = sessionId.trim();
	if (!key) return getPinnedGroups();
	const current = getPinnedGroups();
	const next = current.includes(key) ? current.filter((k) => k !== key) : [key, ...current];
	if (browser) {
		try {
			localStorage.setItem(PINNED_GROUPS_KEY, JSON.stringify(next));
		} catch {
			// Ignore storage quota errors in private browsing.
		}
	}
	return next;
}

export function forgetAgentDmSession(sessionId: string) {
	if (!sessionId.trim()) return;
	unbindAgentDmSession(sessionId);
	const groups = readGroups();
	const next = groups.filter((g) => g.id !== sessionId);
	if (next.length !== groups.length) writeGroups(next);
	const pinned = getPinnedGroups();
	if (pinned.includes(sessionId) && browser) {
		try {
			localStorage.setItem(PINNED_GROUPS_KEY, JSON.stringify(pinned.filter((id) => id !== sessionId)));
		} catch {
			// Ignore storage quota errors in private browsing.
		}
	}
}

export function getAgentDmSessionId(agentKey: string, validSessionIds?: Set<string>): string | null {
	const id = readDmMap()[agentKey.trim().toLowerCase()] ?? null;
	if (!id) return null;
	if (validSessionIds && !validSessionIds.has(id)) return null;
	return id;
}

export function getDmAgentForSession(sessionId: string): string | null {
	const map = readDmMap();
	for (const [key, value] of Object.entries(map)) {
		if (value === sessionId) return key;
	}
	return null;
}

export function allBoundDmSessionIds(validSessionIds?: Set<string>): Set<string> {
	const map = readDmMap();
	const ids = new Set<string>();
	for (const id of Object.values(map)) {
		if (!validSessionIds || validSessionIds.has(id)) ids.add(id);
	}
	return ids;
}

export function findDmRecent(agentKey: string, recents: Recent[]): Recent | null {
	const valid = new Set(
		recents
			.filter((r) => r.kind === 'chat' && r.href.startsWith('/chat/'))
			.map((r) => r.href.slice('/chat/'.length)),
	);
	const boundId = getAgentDmSessionId(agentKey, valid);
	if (!boundId) return null;
	return recents.find((r) => r.href === `/chat/${boundId}`) ?? null;
}

const HIDDEN_AGENT_TYPES = new Set(['personality', 'supervisor']);

export type CrewLookupRow = {
	agent?: CrewId;
	look?: CrewId;
	agentType?: string;
	name: string;
};

function resolveAgentType(
	agentType: string,
	crew: CrewLookupRow[],
): { crewId: CrewId; dmKey: string; name: string } | null {
	const raw = agentType.trim();
	if (!raw || HIDDEN_AGENT_TYPES.has(raw.toLowerCase())) return null;
	const lower = raw.toLowerCase();
	const byType = crew.find((row) => row.agentType?.toLowerCase() === lower);
	if (byType) {
		const crewId = byType.agent ?? byType.look ?? 'koda';
		const dmKey = byType.agent ? byType.agent : byType.name.toLowerCase();
		return { crewId, dmKey, name: byType.name };
	}
	const builtIn = crewOf(lower);
	if (builtIn && !HIDDEN_AGENT_TYPES.has(builtIn)) {
		const row = crew.find((c) => c.agent === builtIn);
		const def = CREW.find((c) => c.id === builtIn);
		return { crewId: builtIn, dmKey: builtIn, name: row?.name ?? def?.name ?? builtIn };
	}
	const byName = crew.find((row) => row.name.toLowerCase() === lower);
	if (byName) {
		const crewId = byName.agent ?? byName.look ?? 'koda';
		const dmKey = byName.agent ? byName.agent : byName.name.toLowerCase();
		return { crewId, dmKey, name: byName.name };
	}
	return null;
}

export function getMergedGroupChats(recents: Recent[], crew: CrewLookupRow[]): GroupChatEntry[] {
	const valid = new Set(
		recents
			.filter((r) => r.kind === 'chat' && r.href.startsWith('/chat/'))
			.map((r) => r.href.slice('/chat/'.length)),
	);
	const localById = new Map(getGroupChats(valid).map((g) => [g.id, g]));
	const seenIds = new Set<string>();
	const boundDms = allBoundDmSessionIds(valid);
	const merged: GroupChatEntry[] = [];

	for (const item of recents) {
		if (item.kind !== 'chat' || !item.href.startsWith('/chat/')) continue;
		const id = item.href.slice('/chat/'.length);
		if (seenIds.has(id)) continue;
		const localEntry = localById.get(id);
		if (localEntry) {
			seenIds.add(id);
			merged.push(localEntry);
			continue;
		}
		if (boundDms.has(id) || !item.agents?.length) continue;
		const resolved: { crewId: CrewId; dmKey: string; name: string }[] = [];
		const seenKeys = new Set<string>();
		for (const agentType of item.agents) {
			const match = resolveAgentType(agentType, crew);
			if (!match || seenKeys.has(match.dmKey)) continue;
			seenKeys.add(match.dmKey);
			resolved.push(match);
		}
		if (resolved.length < 2) continue;
		seenIds.add(id);
		const memberNames = resolved.map((r) => r.name);
		merged.push({
			id,
			agents: resolved.map((r) => r.crewId),
			name: formatGroupName(memberNames),
			memberNames,
		});
	}

	return merged;
}

export function findDmRecentWithServer(
	agentKey: string,
	recents: Recent[],
	crew: CrewLookupRow[],
	groupIds: Set<string>,
): Recent | null {
	const local = findDmRecent(agentKey, recents);
	if (local) return local;
	const targetKey = agentKey.trim().toLowerCase();
	if (!targetKey) return null;
	const valid = new Set(
		recents
			.filter((r) => r.kind === 'chat' && r.href.startsWith('/chat/'))
			.map((r) => r.href.slice('/chat/'.length)),
	);
	const boundDms = allBoundDmSessionIds(valid);

	for (const item of recents) {
		if (item.kind !== 'chat' || !item.href.startsWith('/chat/') || !item.agents?.length) continue;
		const id = item.href.slice('/chat/'.length);
		if (groupIds.has(id) || boundDms.has(id)) continue;
		const resolved: { crewId: CrewId; dmKey: string; name: string }[] = [];
		const seenKeys = new Set<string>();
		for (const agentType of item.agents) {
			const match = resolveAgentType(agentType, crew);
			if (!match || seenKeys.has(match.dmKey)) continue;
			seenKeys.add(match.dmKey);
			resolved.push(match);
		}
		if (resolved.length === 1 && resolved[0].dmKey === targetKey) {
			return item;
		}
	}
	return null;
}

export function getPinnedAgents(): string[] {
	if (!browser) return [];
	try {
		const raw = localStorage.getItem(PINNED_AGENTS_KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw) as unknown;
		return Array.isArray(parsed) ? parsed.filter((v): v is string => typeof v === 'string' && v.length > 0) : [];
	} catch {
		return [];
	}
}

export function togglePinnedAgent(agentKey: string): string[] {
	const key = agentKey.trim().toLowerCase();
	if (!key) return getPinnedAgents();
	const current = getPinnedAgents();
	const next = current.includes(key) ? current.filter((k) => k !== key) : [key, ...current];
	if (browser) {
		try {
			localStorage.setItem(PINNED_AGENTS_KEY, JSON.stringify(next));
		} catch {
			// Ignore storage quota errors in private browsing.
		}
	}
	return next;
}

export function forgetAgentDmKey(agentKey: string) {
	const key = agentKey.trim().toLowerCase();
	if (!key) return;
	const map = readDmMap();
	if (key in map) {
		delete map[key];
		writeDmMap(map);
	}
}

export function mentionedAgents(
	text: string,
	crew: { agent: CrewId; name: string }[],
): { agent: CrewId; name: string }[] {
	const lowerText = text.toLowerCase();
	const byLength = [...crew].sort((a, b) => b.name.length - a.name.length);
	const found: { index: number; item: { agent: CrewId; name: string } }[] = [];
	const seen = new Set<string>();

	for (const candidate of byLength) {
		const candidateName = candidate.name.trim().toLowerCase();
		if (!candidateName || seen.has(candidateName)) continue;
		const escapedName = candidateName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
		const pattern = new RegExp(`(?:^|\\s)@${escapedName}(?=$|[\\s,.;:!?])`, 'i');
		let match = pattern.exec(lowerText);
		if (!match && !candidateName.includes(' ')) {
			const escapedId = candidate.agent.toLowerCase().replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
			const idPattern = new RegExp(`(?:^|\\s)@${escapedId}(?=$|[\\s,.;:!?])`, 'i');
			match = idPattern.exec(lowerText);
		}
		if (match) {
			seen.add(candidateName);
			found.push({ index: match.index, item: candidate });
		}
	}

	return found.sort((a, b) => a.index - b.index).map((entry) => entry.item);
}

export function mentionedOtherAgent(
	text: string,
	currentAgentName: string,
	crew: { agent: CrewId; name: string }[],
): { agent: CrewId; name: string } | null {
	const currentLower = currentAgentName.trim().toLowerCase();
	return (
		mentionedAgents(text, crew).find(
			(candidate) => candidate.name.trim().toLowerCase() !== currentLower,
		) ?? null
	);
}
