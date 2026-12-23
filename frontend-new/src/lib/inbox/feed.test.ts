import { describe, expect, it } from 'vitest';
import type { InboxRequests, NotificationItem, WaitingApproval, WaitingInvite, WaitingMove, WaitingPublish } from '$lib/adapters/api';
import { approvalFields, dueLabel, entryCrew, entryDetail, entryTime, entryTitle, fieldLabel, filterCounts, groupUpdates, inboxEntries, inboxFeed, noticesOf, type Filter, type InboxEntry } from './feed';

const now = new Date('2026-10-21T01:14:00Z');
const zone = 'Asia/Jakarta';

const notification = (id: string, extra: Partial<NotificationItem> = {}): NotificationItem => ({
	id,
	kind: 'account',
	title: id,
	body: `${id} body`,
	link: null,
	read: true,
	created_at: '2026-10-21T00:00:00Z',
	...extra,
});

const approval = (extra: Partial<WaitingApproval> = {}): WaitingApproval => ({
	session_id: 'tara-chat',
	message_id: 'ok',
	chat: 'September invoices',
	agent: 'workspace',
	agent_name: 'Tara',
	tool_name: 'gmail.send',
	description: 'Send the invoice to budi@warungkopi.id',
	input: { to: 'budi@warungkopi.id', cc: null, copies: 2, attachments: ['invoice.pdf'] },
	at: '2026-10-21T01:10:00Z',
	...extra,
});
const invite = (extra: Partial<WaitingInvite> = {}): WaitingInvite => ({
	code: 'Xk29',
	org_id: 'w2',
	org_name: 'Warung Kopi',
	inviter: 'Budi',
	role: 'member',
	projects: 3,
	expires_at: '2026-10-27T00:00:00Z',
	created_at: '2026-10-20T23:00:00Z',
	project: null,
	...extra,
});
const move: WaitingMove = {
	id: 'm1',
	project_id: 'p2',
	project_name: 'Prezip',
	from_org_id: 'w3',
	from_org_name: 'Sari’s space',
	to_org_id: 'w1',
	to_org_name: 'Mario’s space',
	requested_by: 'sari',
	requested_by_name: 'Sari',
	status: 'pending',
	created_at: '2026-10-20T02:00:00Z',
	decided_at: null,
};
const publish = (extra: Partial<WaitingPublish> = {}): WaitingPublish => ({
	id: 'q1',
	project_id: 'p1',
	project_name: 'Finflow',
	environment: 'production',
	note: null,
	status: 'pending',
	requested_by: 'tono',
	requested_by_name: 'Tono',
	decided_by_name: null,
	decided_at: null,
	publish_id: null,
	created_at: '2026-10-21T00:30:00Z',
	files: ['a.ts', 'b.ts'],
	...extra,
});
const waiting = (extra: Partial<InboxRequests> = {}): InboxRequests => ({ approvals: [], publish_requests: [], invites: [], transfers: [], count: 0, ...extra });
const everything = waiting({ approvals: [approval()], publish_requests: [publish()], invites: [invite()], transfers: [move], count: 4 });

const notifications = [
	notification('plan', { read: false, created_at: '2026-10-18T03:00:00Z' }),
	notification('deployed', { kind: 'deploy', created_at: '2026-10-21T00:02:00Z', link: '/projects/p1' }),
	notification('promo', { kind: 'promo', created_at: '2026-10-02T03:00:00Z' }),
];

const entries = inboxEntries([...notifications, notifications[0]], everything);
const ids = (entries: InboxEntry[]) => entries.map((entry) => entry.id);
const feedOf = (filter: Filter, from = entries) => inboxFeed(from, filter, now);
const updateIds = (feed: ReturnType<typeof inboxFeed>) => feed.updates.map((update) => update.latest.id);

describe('the inbox’s entries', () => {
	it('puts requests and notifications together, each notification once', () => {
		expect(ids(entries).sort()).toEqual(['Xk29', 'deployed', 'm1', 'ok', 'plan', 'promo', 'q1']);
	});

	it('still lists the rest when the requests couldn’t load', () => {
		expect(ids(inboxEntries(notifications, null))).toEqual(['plan', 'deployed', 'promo']);
	});
});

describe('a notice about an open request', () => {
	const invited = notification('invited', { read: false, link: '/invite/Xk29' });
	const moving = notification('moving', { read: false, kind: 'project', link: '/projects', created_at: '2026-10-20T02:00:02Z' });
	const asked = notification('asked', { read: false, kind: 'deploy', link: '/projects/p1/app?sheet=deploy', created_at: '2026-10-21T00:30:01Z' });
	const failed = notification('failed', { read: false, kind: 'deploy', link: '/projects/p1/app?sheet=deploy', created_at: '2026-10-21T01:00:00Z' });
	const all = [invited, moving, asked, failed];

	it('is left out, because the request already says it', () => {
		const listed = inboxEntries(all, everything).filter((entry) => entry.kind === 'notification');
		expect(ids(listed)).toEqual(['failed']);
	});

	it('comes back as an update once the request is gone', () => {
		expect(ids(inboxEntries(all, waiting()))).toEqual(['invited', 'moving', 'asked', 'failed']);
	});

	it('is found from its request, to be marked read with the answer', () => {
		const requests = inboxEntries([], everything);
		const notices = Object.fromEntries(requests.map((entry) => [entry.id, noticesOf(entry, all)]));
		expect(notices).toEqual({ ok: [], q1: ['asked'], Xk29: ['invited'], m1: ['moving'] });
	});

	it('isn’t counted as unread', () => {
		expect(filterCounts(inboxEntries(all, everything), { all: 12, unread: 9 }, all, everything)).toEqual({ all: 13, needs: 4, unread: 6 });
	});
});

describe('the inbox’s feed', () => {
	it('shows what needs you, updates and the earlier ones (All)', () => {
		const feed = feedOf('all');
		expect(ids(feed.needs)).toEqual(['ok', 'q1', 'Xk29', 'm1']);
		expect(updateIds(feed)).toEqual(['deployed', 'plan']);
		expect(ids(feed.earlier)).toEqual(['promo']);
	});

	it('shows only what waits for an answer (Needs you)', () => {
		const feed = feedOf('needs');
		expect(ids(feed.needs)).toEqual(['ok', 'q1', 'Xk29', 'm1']);
		expect([feed.updates, feed.earlier]).toEqual([[], []]);
	});

	it('shows only updates not opened yet, however old (Unread)', () => {
		const feed = feedOf('unread');
		expect(updateIds(feed)).toEqual(['plan']);
		expect([feed.needs, feed.earlier]).toEqual([[], []]);
	});

	it('keeps an old unread update out of Earlier', () => {
		const old = notification('ancient', { read: false, created_at: '2026-01-02T00:00:00Z' });
		const feed = feedOf('all', inboxEntries([old], null));
		expect([updateIds(feed), feed.earlier]).toEqual([['ancient'], []]);
	});

	it('never treats an unread update as a request', () => {
		expect(filterCounts(entries, { all: 5, unread: 1 }, notifications, everything)).toEqual({ all: 9, needs: 4, unread: 1 });
	});
});

describe('repeated updates', () => {
	const failure = (id: string, created_at: string, extra: Partial<NotificationItem> = {}) =>
		notification(id, { kind: 'deploy', title: 'Finflow couldn’t be published', link: '/projects/p1/app?sheet=deploy', created_at, ...extra });
	const updates = inboxEntries(
		[
			failure('f1', '2026-10-19T00:00:00Z'),
			notification('other', { created_at: '2026-10-20T00:00:00Z' }),
			failure('f2', '2026-10-21T00:00:00Z'),
			failure('f3', '2026-10-20T12:00:00Z', { read: false }),
			failure('elsewhere', '2026-10-18T00:00:00Z', { link: '/projects/p9/app?sheet=deploy' }),
		],
		null,
	).filter((entry) => entry.kind === 'notification');

	it('become one row led by the newest, unread while any of them is', () => {
		expect(groupUpdates(updates).map((group) => [group.latest.id, ids(group.repeats), group.unread])).toEqual([
			['f2', ['f3', 'f1'], ['f3']],
			['other', [], []],
			['elsewhere', [], []],
		]);
	});
});

describe('an entry, as a row says it', () => {
	const find = (id: string, from = entries) => from.find((entry) => entry.id === id)!;
	const only = (requests: Partial<InboxRequests>) => inboxEntries([], waiting(requests))[0];

	it('is from the crew member it belongs to', () => {
		expect(['ok', 'plan', 'deployed'].map((id) => entryCrew(find(id)))).toEqual(['tara', 'nomi', 'koda']);
	});

	it('says who asks for what', () => {
		expect(['ok', 'q1', 'Xk29', 'm1'].map((id) => entryTitle(find(id)))).toEqual([
			'Tara needs your OK',
			'Tono asked to publish Finflow',
			'Budi invited you to Warung Kopi',
			'Sari wants to move Prezip to Mario’s space',
		]);
		expect(entryTitle(only({ invites: [invite({ project: { id: 'p5', name: 'Kasir' } })] }))).toBe('Budi invited you to Kasir');
		expect(entryTitle(only({ approvals: [approval({ agent_name: null, agent: 'money' })] }))).toBe('Dana needs your OK');
		expect(entryTitle(find('plan'))).toBe('plan');
	});

	it('says what happens after a yes', () => {
		expect(['ok', 'q1', 'Xk29', 'm1'].map((id) => entryDetail(find(id), 'en'))).toEqual([
			'Send the invoice to budi@warungkopi.id',
			'2 changed files go live',
			'You’ll join as a member',
			'It leaves Sari’s space. Everyone in Mario’s space can work on it.',
		]);
		expect(entryDetail(only({ invites: [invite({ project: { id: 'p5', name: 'Kasir' }, role: 'admin' })] }), 'en')).toBe('You’ll join Warung Kopi as an admin');
		expect(entryDetail(only({ publish_requests: [publish({ files: ['a.ts'] })] }), 'en')).toBe('1 changed file goes live');
		expect(entryDetail(only({ publish_requests: [publish({ files: [], note: 'New menu prices' })] }), 'en')).toBe('New menu prices');
		expect(entryDetail(only({ publish_requests: [publish({ files: [] })] }), 'en')).toBe('What’s in the preview goes live');
		expect(entryDetail(only({ approvals: [approval({ description: null })] }), 'en')).toBe('Use Gmail');
	});

	it('says what an update is about', () => {
		expect(entryDetail(find('plan'), 'en')).toBe('plan body');
	});

	it('leaves the hosting log of a failed publish in the project', () => {
		const failed = inboxEntries([notification('f', { kind: 'deploy', body: 'npm ERR! code ELIFECYCLE\nnpm ERR! errno 1' })], null)[0];
		expect(entryDetail(failed, 'en')).toBe('');
	});

	it('shows its clock time today, and its date before', () => {
		expect(entryTime(find('deployed'), now, zone, 'en')).toBe('07:02');
		expect(entryTime(find('q1'), now, zone, 'en')).toBe('07:30');
		expect(entryTime(find('plan'), now, zone, 'en')).toBe('18 Oct');
	});

	it('says when something ahead is due, by day and time', () => {
		const due = (at: string, language = 'en') => dueLabel({ at }, now, zone, language);
		expect(['2026-10-21T09:00:00Z', '2026-10-22T02:00:00Z', '2026-10-25T03:00:00Z', '2026-12-01T03:00:00Z'].map((at) => due(at))).toEqual(['Today 16:00', 'Tomorrow 09:00', 'Sun 25 Oct 10:00', 'Tue 1 Dec 10:00']);
		expect(due('2026-10-22T02:00:00Z', 'id')).toBe('Besok 09:00');
	});

	it('lists what an approval would use, leaving out what’s empty', () => {
		const entry = find('ok');
		expect(entry.kind === 'approval' && approvalFields(entry.input)).toEqual([
			{ key: 'to', value: 'budi@warungkopi.id' },
			{ key: 'copies', value: '2' },
			{ key: 'attachments', value: '["invoice.pdf"]' },
		]);
		expect(['to', 'reply_to'].map(fieldLabel)).toEqual(['To', 'Reply to']);
		expect(approvalFields(null)).toEqual([]);
		expect(approvalFields('plain')).toEqual([]);
	});

	it('reads like an email: who it goes to, the subject, then the text', () => {
		expect(approvalFields({ body: 'Selamat siang', subject: 'Invoice', to: 'bu.sri@example.com' }).map((field) => field.key)).toEqual(['to', 'subject', 'body']);
	});
});
