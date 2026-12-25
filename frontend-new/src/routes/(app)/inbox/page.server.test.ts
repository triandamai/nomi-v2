import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const notifications = {
	items: [{ id: 'n1', kind: 'account', title: 'Plan changed', body: '', link: null, read: false, created_at: '2026-10-21T00:00:00Z' }],
	unread: 1,
	page: 1,
	pages: 1,
	page_size: 20,
	total: 1,
	counts: { all: 1, unread: 1, read: 0, promo: 0 },
};
const requests = { approvals: [], publish_requests: [], invites: [], transfers: [], count: 1 };

function backend(answer?: Parameters<typeof fakeBackend>[0]) {
	return fakeBackend(
		answer ??
			((call) => {
				if (call.url.endsWith('/api/inbox/requests')) return json(requests);
				return json(notifications);
			}),
	);
}

const run = (name: keyof typeof actions, form: Record<string, string>, answer: Parameters<typeof fakeBackend>[0] = () => new Response(null, { status: 204 })) => {
	const api = fakeBackend(answer);
	const event = fakeEvent({ url: 'http://localhost/inbox', form, fetch: api.fetch, locals: { accessToken: 'token' } });
	return { api, result: actions[name](event as never) };
};

const paths = (api: ReturnType<typeof fakeBackend>) => api.calls.map((call) => call.url.replace('http://api.test', ''));

describe('the Inbox page', () => {
	it('draws itself on the v4 shell with everything it lists', async () => {
		const api = backend();
		const data = (await load(fakeEvent({ url: 'http://localhost/inbox', fetch: api.fetch, locals: { accessToken: 'token' } }) as never)) as { v4: boolean; now: string; inbox: unknown };
		expect(data).toMatchObject({ v4: true, inbox: { shown: 1, counts: { all: 1, unread: 1 }, requests } });
		expect(Number.isNaN(Date.parse(data.now))).toBe(false);
	});

	it('shows more pages of notifications when asked, up to ten', async () => {
		const api = backend();
		await load(fakeEvent({ url: 'http://localhost/inbox?shown=40', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(api.calls.filter((call) => /notifications\?page=/.test(call.url))).toHaveLength(10);
	});

	it('stays on the page when the backend can’t give the inbox, so it can be tried again', async () => {
		const api = backend(() => 'unreachable');
		const data = await load(fakeEvent({ url: 'http://localhost/inbox', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ v4: true, inbox: null });
	});
});

describe('the Inbox’s actions', () => {
	it('marks a notification read, or all of them', async () => {
		const one = run('read', { id: 'n1' });
		expect(await one.result).toEqual({ read: 'n1' });
		expect(one.api.calls[0].url).toBe('http://api.test/api/notifications/n1/read');
		const repeated = run('read', { id: 'n1,n2' });
		expect(await repeated.result).toEqual({ read: 'n1,n2' });
		expect(paths(repeated.api)).toEqual(['/api/notifications/n1/read', '/api/notifications/n2/read']);
		const all = run('readAll', {});
		expect(await all.result).toEqual({ readAll: true });
		expect(all.api.calls[0].url).toBe('http://api.test/api/notifications/read-all');
	});

	it('passes on why the backend said no', async () => {
		const { result } = run('read', { id: 'gone' }, () => new Response('notification not found', { status: 404 }));
		expect(await result).toMatchObject({ status: 404, data: { message: 'notification not found' } });
	});

	it('saves both email settings', async () => {
		const { api, result } = run('preferences', { email_account: 'false', email_promos: 'true' }, () => json({ email_account: false, email_promos: true }));
		expect(await result).toEqual({ preferences: { email_account: false, email_promos: true } });
		expect(api.calls[0].body).toEqual({ email_account: false, email_promos: true });
	});
});

describe('answering a request from the Inbox', () => {
	it('approves, declines or takes back a decline', async () => {
		const answers = ['approve', 'deny', 'undo'].map((answer) => run('approval', { id: 'm1', session: 's1', do: answer }));
		expect(await Promise.all(answers.map((one) => one.result))).toEqual([{ answered: 'approve' }, { answered: 'deny' }, { answered: 'undo' }]);
		expect(answers.map((one) => paths(one.api))).toEqual([['/api/sessions/s1/messages/m1/approval'], ['/api/sessions/s1/messages/m1/approval'], ['/api/sessions/s1/messages/m1/approval/undo']]);
	});

	it('joins and marks the invite’s notice read', async () => {
		const { api, result } = run('invite', { id: 'Xk29', do: 'accept', notices: 'n1' }, (call) => (call.url.endsWith('/accept') ? json({ org_id: 'w2' }) : new Response(null, { status: 204 })));
		expect(await result).toEqual({ answered: 'accept' });
		expect(paths(api)).toEqual(['/api/invites/Xk29/accept', '/api/notifications/n1/read']);
	});

	it('declines an invite, a move or a request to publish', async () => {
		const invite = run('invite', { id: 'Xk29', do: 'decline' });
		const move = run('move', { id: 'm1', do: 'decline' });
		const publish = run('publish', { id: 'q1', project: 'p1', do: 'decline' });
		expect(await Promise.all([invite.result, move.result, publish.result])).toEqual([{ answered: 'decline' }, { answered: 'decline' }, { answered: 'decline' }]);
		expect([invite, move, publish].map((one) => paths(one.api))).toEqual([['/api/invites/Xk29/decline'], ['/api/transfer-requests/m1/decline'], ['/api/projects/p1/deploy/requests/q1']]);
		expect(publish.api.calls[0].body).toEqual({ action: 'decline' });
	});

	it('says plainly when someone else answered first or it ran out, and leaves its notice alone', async () => {
		for (const status of [404, 409, 410]) {
			const { api, result } = run('move', { id: 'm1', do: 'approve', notices: 'n1' }, () => new Response('the request was already decided', { status }));
			expect(await result).toMatchObject({ status, data: { message: 'This request is no longer open.' } });
			expect(api.calls).toHaveLength(1);
		}
	});

	it('doesn’t show what the server said when it broke', async () => {
		const { result } = run('approval', { id: 'm1', session: 's1', do: 'approve' }, () => new Response('failed to queue approval decision', { status: 500 }));
		expect(await result).toMatchObject({ status: 500, data: { message: 'That didn’t go through. Try again.' } });
	});

	it('sends nothing for an answer it doesn’t know', async () => {
		const odd = [run('approval', { id: 'm1', session: 's1', do: 'maybe' }), run('invite', { id: 'x', do: 'approve' }), run('move', { id: 'x', do: 'accept' }), run('publish', { id: 'x', project: 'p', do: 'cancel' })];
		for (const one of odd) {
			expect(await one.result).toMatchObject({ status: 400 });
			expect(one.api.calls).toEqual([]);
		}
	});
});
