import { describe, expect, it } from 'vitest';
import type { SessionSummary } from '$lib/adapters/api';
import { chatList } from './chatList';

const now = new Date('2026-10-21T08:00:00Z');
const session = (id: string, at: string, extra: Partial<SessionSummary> = {}): SessionSummary => ({
	id,
	title: id,
	last_message: { content: `said in ${id}`, created_at: at, agent_type: null },
	updated_at: at,
	project_id: null,
	pinned: false,
	in_project_id: null,
	...extra,
});
const options = { now, timeZone: 'UTC', language: 'en', query: '', filter: 'all' as const, projects: [] };
const ids = (result: ReturnType<typeof chatList>) => result.groups.map((group) => [group.key, group.rows.map((row) => row.id)]);

describe('chatList', () => {
	it('puts the chats the crew works in first, then pinned, today, the week before and earlier', () => {
		const result = chatList(
			[
				session('busy', '2026-10-21T07:59:00Z', { agent_active: true, working_agent: 'design', working_since: '2026-10-21T07:59:18Z' }),
				session('today', '2026-10-21T07:00:00Z'),
				session('pin', '2026-10-15T07:00:00Z', { pinned: true, pinned_at: '2026-10-20T08:00:00Z' }),
				session('week', '2026-10-18T07:00:00Z'),
				session('old', '2026-10-01T06:00:00Z'),
			],
			options,
		);
		expect(ids(result)).toEqual([
			['working', ['busy']],
			['pinned', ['pin']],
			['today', ['today']],
			['week', ['week']],
			['earlier', ['old']],
		]);
		expect(result.groups.map((group) => group.label)).toEqual(['Working now', 'Pinned', 'Today', 'Previous 7 days', 'Earlier']);
	});

	it('says who is working and for how long, in place of the line, with the time as now', () => {
		const [row] = chatList([session('deck', '2026-10-21T07:59:00Z', { agent_active: true, working_agent: 'design', working_since: '2026-10-21T07:59:18Z' })], options).groups[0].rows;
		expect(row).toMatchObject({ agent: 'sora', working: 'Sora is working · 00:42', time: 'now' });
	});

	it('names the crew when the one working is not a built-in member, and leaves the time out when it is not known', () => {
		const [row] = chatList([session('x', '2026-10-21T07:59:00Z', { agent_active: true, working_agent: '1f0e-custom' })], options).groups[0].rows;
		expect(row.working).toBe('The crew is working');
		expect(row.agent).toBeUndefined();
	});

	it('wears the mascot of who answered last and names them before the line', () => {
		const [row] = chatList(
			[session('budget', '2026-10-21T07:00:00Z', { last_message: { content: '🧠 Rp 2,1 jt on food\nthis month.', created_at: '2026-10-21T07:00:00Z', agent_type: 'money' } })],
			options,
		).groups[0].rows;
		expect(row).toMatchObject({ agent: 'dana', line: 'Dana: Rp 2,1 jt on food this month.', time: '07:00', href: '/chat/budget' });
	});

	it('keeps a person’s own last message as it is, wearing the crew member who answered before', () => {
		const [row] = chatList([session('mine', '2026-10-21T07:00:00Z', { agents: ['planning'] })], options).groups[0].rows;
		expect(row).toMatchObject({ agent: 'rena', line: 'said in mine' });
		const [first] = chatList([session('first', '2026-10-21T07:00:00Z', { title: null })], options).groups[0].rows;
		expect(first).toMatchObject({ agent: 'nomi', title: 'New chat' });
	});

	it('tags a chat in a project with its name and kind, and lists a project’s own chat once it has messages', () => {
		const projects = [
			{ id: 'p1', name: 'Es Kopi Cekek', kind: 'presentation' as const },
			{ id: 'p2', name: 'warung-bu-sri', kind: 'web' as const },
		];
		const result = chatList(
			[
				session('own', '2026-10-21T07:00:00Z', { project_id: 'p1' }),
				session('empty-own', '2026-10-21T06:00:00Z', { project_id: 'p2', last_message: null }),
				session('moved', '2026-10-21T05:00:00Z', { in_project_id: 'p2' }),
				session('elsewhere', '2026-10-21T04:00:00Z', { in_project_id: 'p9' }),
			],
			{ ...options, projects },
		);
		const rows = result.groups.flatMap((group) => group.rows);
		expect(rows.map((row) => row.id)).toEqual(['own', 'moved', 'elsewhere']);
		expect(rows[0]).toMatchObject({ href: '/projects/p1', own: true, project: { name: 'Es Kopi Cekek', kind: 'presentation', href: '/projects/p1' } });
		expect(rows[1]).toMatchObject({ href: '/chat/moved', own: false, project: { name: 'warung-bu-sri', kind: 'web', href: '/projects/p2' } });
		expect(rows[2].project).toBeUndefined();
		expect(result.counts).toEqual({ all: 3, working: 0, project: 3, pinned: 0 });
	});

	it('filters to working, in a project or pinned, counting each over what the search finds', () => {
		const sessions = [
			session('kopi deck', '2026-10-21T07:00:00Z', { agent_active: true, working_agent: 'design' }),
			session('kopi caption', '2026-10-21T06:00:00Z', { pinned: true, pinned_at: '2026-10-21T06:30:00Z' }),
			session('kopi menu', '2026-10-21T05:00:00Z', { in_project_id: 'p2' }),
			session('rent', '2026-10-21T04:00:00Z'),
		];
		const found = chatList(sessions, { ...options, query: 'kopi' });
		expect(found.counts).toEqual({ all: 3, working: 1, project: 1, pinned: 1 });
		expect(chatList(sessions, { ...options, filter: 'working' }).groups.flatMap((group) => group.rows.map((row) => row.id))).toEqual(['kopi deck']);
		expect(chatList(sessions, { ...options, filter: 'project' }).groups.flatMap((group) => group.rows.map((row) => row.id))).toEqual(['kopi menu']);
		expect(chatList(sessions, { ...options, filter: 'pinned' }).groups.flatMap((group) => group.rows.map((row) => row.id))).toEqual(['kopi caption']);
	});

	it('takes a crew member that answered and waits as not working, and falls back to agent_active where the backend names no one', () => {
		const idle = chatList([session('idle', '2026-10-21T07:00:00Z', { agent_active: true, working_agent: null })], options);
		expect(idle.groups[0].key).toBe('today');
		expect(idle.counts.working).toBe(0);
		const older = chatList([session('older', '2026-10-21T07:00:00Z', { agent_active: true })], options);
		expect(older.groups[0].rows[0]).toMatchObject({ working: 'The crew is working', time: 'now' });
	});

	it('leaves out the chats being deleted', () => {
		const result = chatList([session('a', '2026-10-21T07:00:00Z'), session('b', '2026-10-21T06:00:00Z')], { ...options, gone: new Set(['a']) });
		expect(ids(result)).toEqual([['today', ['b']]]);
		expect(result.counts.all).toBe(1);
	});
});
