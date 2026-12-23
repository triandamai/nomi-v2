import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const inbox = await import('./inbox');

const page = (ids: string[], extra: Record<string, unknown> = {}) => ({
	items: ids.map((id) => ({ id, kind: 'account', title: id, body: '', link: null, read: false, created_at: '2026-10-21T00:00:00Z' })),
	unread: 3,
	page: 1,
	pages: 2,
	page_size: 20,
	total: 25,
	counts: { all: 25, unread: 3, read: 22, promo: 0 },
	...extra,
});
const requests = { approvals: [], publish_requests: [], invites: [], transfers: [], count: 0 };

function eventWith(answer: Parameters<typeof fakeBackend>[0]) {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' } }) };
}

describe('the inbox on the server', () => {
	it('loads what’s unread, the pages shown so far and what waits for an answer', async () => {
		const { backend, event } = eventWith((call) => {
			if (call.url.includes('filter=unread')) return json(page(['u1', 'u2']));
			if (call.url.includes('page=2')) return json(page(['p2'], { page: 2 }));
			if (call.url.includes('/api/notifications?page=1')) return json(page(['u1', 'p1']));
			return json(requests);
		});
		const data = await inbox.loadInbox(event, 2);
		expect(backend.calls.map((call) => call.url.replace('http://api.test', '')).sort()).toEqual([
			'/api/inbox/requests',
			'/api/notifications?filter=unread',
			'/api/notifications?page=1',
			'/api/notifications?page=2',
		]);
		expect(data).toMatchObject({ counts: { all: 25, unread: 3 }, pages: 2, shown: 2, requests });
		expect(data?.notifications.map((item) => item.id)).toEqual(['u1', 'u2', 'u1', 'p1', 'p2']);
	});

	it('loads the rest when only the requests fail', async () => {
		const { event } = eventWith((call) => (call.url.endsWith('/api/inbox/requests') ? new Response('', { status: 500 }) : json(page([]))));
		expect(await inbox.loadInbox(event)).toMatchObject({ requests: null, shown: 1 });
	});

	it('says it couldn’t load when the notifications fail', async () => {
		const down = eventWith((call) => (call.url.includes('filter=unread') ? new Response('', { status: 500 }) : json(page([]))));
		expect(await inbox.loadInbox(down.event)).toBeNull();
		const unreachable = eventWith(() => 'unreachable');
		expect(await inbox.loadInbox(unreachable.event)).toBeNull();
	});

	it('marks one notification read, or all of them', async () => {
		const { backend, event } = eventWith(() => new Response(null, { status: 204 }));
		expect(await inbox.markRead(event, 'n 1')).toEqual({ ok: true, data: undefined });
		expect(await inbox.markAllRead(event)).toEqual({ ok: true, data: undefined });
		expect(backend.calls.map((call) => [call.method, call.url])).toEqual([
			['POST', 'http://api.test/api/notifications/n%201/read'],
			['POST', 'http://api.test/api/notifications/read-all'],
		]);
	});

	it('saves which emails the person gets', async () => {
		const { backend, event } = eventWith(() => json({ email_account: false, email_promos: true }));
		expect(await inbox.savePreferences(event, { email_account: false, email_promos: true })).toEqual({ ok: true, data: { email_account: false, email_promos: true } });
		expect(backend.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/notifications/preferences', body: { email_account: false, email_promos: true } });
	});

	it('sends each kind of answer to the route that takes it', async () => {
		const { backend, event } = eventWith((call) => (call.url.endsWith('/accept') ? json({ org_id: 'w2', project_session_id: 's9' }) : new Response(null, { status: 204 })));
		await inbox.decideApproval(event, 's 1', 'm1', 'approve');
		await inbox.decideApproval(event, 's1', 'm1', 'deny');
		await inbox.undoDeny(event, 's1', 'm1');
		expect(await inbox.answerInvite(event, 'X/k', 'accept')).toEqual({ ok: true, data: { org_id: 'w2', project_session_id: 's9' } });
		await inbox.answerInvite(event, 'Xk29', 'decline');
		await inbox.answerMove(event, 'm1', 'approve');
		await inbox.answerMove(event, 'm1', 'decline');
		await inbox.answerPublish(event, 'p1', 'q1', 'approve');
		expect(backend.calls.map((call) => [call.method, call.url.replace('http://api.test/api', ''), call.body])).toEqual([
			['PUT', '/sessions/s%201/messages/m1/approval', { decision: 'approve', remember: false }],
			['PUT', '/sessions/s1/messages/m1/approval', { decision: 'deny', remember: false }],
			['POST', '/sessions/s1/messages/m1/approval/undo', undefined],
			['POST', '/invites/X%2Fk/accept', undefined],
			['POST', '/invites/Xk29/decline', undefined],
			['POST', '/transfer-requests/m1/approve', undefined],
			['POST', '/transfer-requests/m1/decline', undefined],
			['POST', '/projects/p1/deploy/requests/q1', { action: 'approve' }],
		]);
	});
});
