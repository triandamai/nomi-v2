import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import {
	allBoundDmSessionIds,
	findDmRecent,
	findDmRecentWithServer,
	forgetAgentDmSession,
	formatGroupName,
	getAgentDmSessionId,
	getGroupChat,
	getGroupChats,
	getMergedGroupChats,
	getPinnedGroups,
	mentionedAgents,
	mentionedOtherAgent,
	rememberAgentDm,
	rememberGroupChat,
	renameGroupChat,
	togglePinnedGroup,
} from './dmThreads';

const store = new Map<string, string>();
const storage = {
	getItem: (k: string) => store.get(k) ?? null,
	setItem: (k: string, v: string) => void store.set(k, v),
	removeItem: (k: string) => void store.delete(k),
	clear: () => store.clear(),
};

describe('dmThreads', () => {
	beforeEach(() => {
		store.clear();
		Object.defineProperty(globalThis, 'localStorage', { value: storage, configurable: true });
	});

	it('remembers and resolves a persistent 1-on-1 DM per agent', () => {
		rememberAgentDm('dana', 'sess-dana-1');
		expect(getAgentDmSessionId('Dana')).toBe('sess-dana-1');
		expect(getAgentDmSessionId('dana', new Set(['sess-dana-1']))).toBe('sess-dana-1');
		expect(getAgentDmSessionId('dana', new Set(['other']))).toBeNull();
	});

	it('matches the bound recent and forgets it when deleted', () => {
		rememberAgentDm('Invoice Chaser', 'sess-ic-1');
		const recents = [
			{ href: '/chat/sess-ic-1', kind: 'chat' as const, title: 'Chase Bu Sri', when: 'now' },
			{ href: '/chat/sess-other', kind: 'chat' as const, title: 'Other', when: '2m' },
		];
		expect(findDmRecent('invoice chaser', recents)?.href).toBe('/chat/sess-ic-1');
		expect(allBoundDmSessionIds(new Set(['sess-ic-1', 'sess-other']))).toEqual(new Set(['sess-ic-1']));

		forgetAgentDmSession('sess-ic-1');
		expect(getAgentDmSessionId('invoice chaser')).toBeNull();
		expect(findDmRecent('invoice chaser', recents)).toBeNull();
	});

	it('creates a dedicated group chat when mentioning another agent from a 1:1 DM', () => {
		const crew = [
			{ agent: 'dana' as const, name: 'Dana' },
			{ agent: 'raga' as const, name: 'Raga' },
		];
		expect(mentionedOtherAgent('@Dana check budget', 'Dana', crew)).toBeNull();
		expect(mentionedOtherAgent('@Raga help with gym budget', 'Dana', crew)).toEqual({ agent: 'raga', name: 'Raga' });

		rememberAgentDm('dana', 'sess-group-1');
		rememberGroupChat('sess-group-1', ['dana', 'raga'], 'Dana & Raga');
		expect(getAgentDmSessionId('dana')).toBeNull();
		expect(getGroupChat('sess-group-1')).toEqual({ id: 'sess-group-1', agents: ['dana', 'raga'], name: 'Dana & Raga' });
		expect(getGroupChats(new Set(['sess-group-1']))).toHaveLength(1);
	});

	it('detects multi-word custom agent @mentions and allows same-look group chats', () => {
		const crew = [
			{ agent: 'nomi' as const, name: 'Nomi' },
			{ agent: 'nomi' as const, name: 'Master Oda' },
			{ agent: 'dana' as const, name: 'Dana' },
		];
		expect(mentionedOtherAgent('@Master Oda outline chapter 1', 'Nomi', crew)).toEqual({
			agent: 'nomi',
			name: 'Master Oda',
		});
		expect(mentionedOtherAgent('@Master Oda keep going', 'Master Oda', crew)).toBeNull();

		rememberGroupChat('sess-oda-group', ['nomi', 'nomi'], 'Nomi & Master Oda');
		expect(getGroupChat('sess-oda-group')).toEqual({
			id: 'sess-oda-group',
			agents: ['nomi', 'nomi'],
			name: 'Nomi & Master Oda',
		});
	});

	it('parses multiple mentioned agents in order and preserves group order on in-place update', () => {
		const crew = [
			{ agent: 'dana' as const, name: 'Dana' },
			{ agent: 'koda' as const, name: 'Koda' },
			{ agent: 'sora' as const, name: 'Sora' },
			{ agent: 'kala' as const, name: 'Kala' },
		];
		const found = mentionedAgents('@Sora @Dana @Koda build launch plan', crew);
		expect(found.map((a) => a.name)).toEqual(['Sora', 'Dana', 'Koda']);
		expect(formatGroupName(['Sora', 'Dana', 'Koda'])).toBe('Sora, Dana & Koda');
		expect(formatGroupName(['Sora', 'Dana', 'Koda', 'Kala'])).toBe('Sora, Dana +2');

		rememberGroupChat('g1', ['dana', 'koda'], 'Dana & Koda', ['Dana', 'Koda'], true);
		rememberGroupChat('g2', ['sora', 'kala'], 'Sora & Kala', ['Sora', 'Kala'], true);
		expect(getGroupChats().map((g) => g.id)).toEqual(['g2', 'g1']);

		// Expanding g1 in-place keeps g2 intact and does not reshuffle sidebar order.
		rememberGroupChat('g1', ['dana', 'koda', 'sora'], 'Dana, Koda & Sora', ['Dana', 'Koda', 'Sora'], false);
		expect(getGroupChats().map((g) => [g.id, g.name])).toEqual([
			['g2', 'Sora & Kala'],
			['g1', 'Dana, Koda & Sora'],
		]);

		renameGroupChat('g1', 'Launch Squad');
		expect(getGroupChat('g1')?.name).toBe('Launch Squad');
		expect(togglePinnedGroup('g1')).toEqual(['g1']);
		expect(getPinnedGroups()).toEqual(['g1']);
		forgetAgentDmSession('g1');
		expect(getGroupChat('g1')).toBeNull();
		expect(getPinnedGroups()).toEqual([]);
	});

	it('hydrates groups and 1:1 DMs from server recent.agents when localStorage is empty', () => {
		const crew = [
			{ agent: 'nomi' as const, name: 'Nomi', agentType: 'chitchat' },
			{ agent: 'dana' as const, name: 'Dana', agentType: 'money' },
			{ agent: 'koda' as const, name: 'Koda', agentType: 'coding' },
			{ look: 'sora' as const, name: 'Master Oda', agentType: 'custom_master_oda' },
		];
		const recents = [
			{ href: '/chat/s-group', kind: 'chat' as const, title: 'Launch', when: 'now', agents: ['money', 'coding'] },
			{ href: '/chat/s-oda', kind: 'chat' as const, title: 'Arc 1', when: '2m', agents: ['custom_master_oda'] },
			{ href: '/chat/s-dana', kind: 'chat' as const, title: 'Spend', when: '5m', agents: ['money'] },
		];
		const groups = getMergedGroupChats(recents, crew);
		expect(groups).toEqual([
			{ id: 's-group', agents: ['dana', 'koda'], name: 'Dana & Koda', memberNames: ['Dana', 'Koda'] },
		]);
		const groupIds = new Set(groups.map((g) => g.id));
		expect(findDmRecentWithServer('Master Oda', recents, crew, groupIds)?.href).toBe('/chat/s-oda');
		expect(findDmRecentWithServer('dana', recents, crew, groupIds)?.href).toBe('/chat/s-dana');
	});

	it('deduplicates duplicate group session IDs stored in localStorage so keyed each blocks never crash', () => {
		localStorage.setItem(
			'nomi:agent-groups:v1',
			JSON.stringify([
				{ id: 'dup-1', agents: ['dana', 'koda'], name: 'First' },
				{ id: 'dup-1', agents: ['dana', 'koda'], name: 'Second' },
				{ id: 'g-2', agents: ['sora', 'kala'], name: 'Other' },
			]),
		);
		expect(getGroupChats().map((g) => [g.id, g.name])).toEqual([
			['dup-1', 'First'],
			['g-2', 'Other'],
		]);
		const recents = [
			{ href: '/chat/dup-1', kind: 'chat' as const, title: 'Chat', when: 'now', agents: ['money', 'coding'] },
			{ href: '/chat/g-2', kind: 'chat' as const, title: 'Other', when: 'now', agents: ['design', 'reminders'] },
		];
		expect(getMergedGroupChats(recents, []).map((g) => g.id)).toEqual(['dup-1', 'g-2']);
	});

	it('keeps server activity order in getMergedGroupChats when clicking an older group chat', () => {
		const crew = [
			{ agent: 'nomi' as const, name: 'Nomi', agentType: 'chitchat' },
			{ agent: 'maya' as const, name: 'Maya', agentType: 'files' },
			{ agent: 'sora' as const, name: 'Sora', agentType: 'design' },
			{ agent: 'rena' as const, name: 'Rena', agentType: 'planning' },
			{ agent: 'koda' as const, name: 'Koda', agentType: 'coding' },
		];
		const recents = [
			{ href: '/chat/g-newest', kind: 'chat' as const, title: 'Build app', when: '29m', agents: ['design', 'planning', 'coding'] },
			{ href: '/chat/g-second', kind: 'chat' as const, title: 'Second chat', when: '27 Nov', agents: ['chitchat', 'files', 'coding'] },
			{ href: '/chat/g-old', kind: 'chat' as const, title: 'Old chat', when: '23 Nov', agents: ['chitchat', 'files'] },
		];

		expect(getMergedGroupChats(recents, crew).map((g) => g.id)).toEqual(['g-newest', 'g-second', 'g-old']);

		rememberGroupChat('g-second', ['nomi', 'maya', 'koda'], 'Nomi, Maya & Koda', ['Nomi', 'Maya', 'Koda'], false);
		expect(getMergedGroupChats(recents, crew).map((g) => g.id)).toEqual(['g-newest', 'g-second', 'g-old']);

		rememberGroupChat('g-old', ['nomi', 'maya'], 'Custom Old Name', ['Nomi', 'Maya'], false);
		expect(getMergedGroupChats(recents, crew).map((g) => [g.id, g.name])).toEqual([
			['g-newest', 'Sora, Rena & Koda'],
			['g-second', 'Nomi, Maya & Koda'],
			['g-old', 'Custom Old Name'],
		]);
		expect(getGroupChats().map((g) => g.id)).toEqual(['g-second', 'g-old']);

		const afterNewMessage = [recents[2], recents[0], recents[1]];
		expect(getMergedGroupChats(afterNewMessage, crew).map((g) => g.id)).toEqual(['g-old', 'g-newest', 'g-second']);
	});
});

