import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const chat = await import('./chat');

const message = (id: string, extra: Record<string, unknown> = {}) => ({
	id,
	sender: 'assistant',
	content: `**${id}**`,
	content_blocks: null,
	created_at: '2026-10-21T07:00:00Z',
	my_feedback: null,
	agent_display_name: 'Nomi',
	memory_count: 0,
	...extra,
});

function eventWith(answer: Parameters<typeof fakeBackend>[0]) {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' } }) };
}

describe('the chat on the server', () => {
	it('loads a page of messages, newest first page, with their markdown rendered', async () => {
		const { backend, event } = eventWith(() => json({ messages: [message('a')], has_more: true }));
		const page = await chat.messagePage(event, 's1', 'm9');
		expect(backend.calls[0].url).toBe('http://api.test/api/sessions/s1/messages?limit=50&before=m9');
		expect(page).toMatchObject({ status: 200, hasOlder: true });
		expect(page.messages?.[0].content_html).toContain('<strong>a</strong>');
	});

	it('leaves the colours of code to the browser, on a page, a live message and an earlier take', async () => {
		const code = message('a', { content: '```ts\nconst x = 1;\n```' });
		const { event } = eventWith((call) => json(call.url.includes('/versions') ? { versions: [{ replies: [code] }] } : call.url.includes('/messages?') ? { messages: [code] } : code));
		const page = await chat.messagePage(event, 's1');
		const one = await chat.message(event, 's1', 'a');
		const takes = await chat.messageVersions(event, 's1', 'a');
		const plain = '<pre data-lang="ts" class="shiki-fallback"><code>const x = 1;</code></pre>';
		expect([page.messages?.[0].content_html, one.ok && one.data.content_html, takes.ok && takes.data[0].replies[0].content_html].map((html) => html && html.trim())).toEqual([plain, plain, plain]);
	});

	it('says a chat that is gone is gone', async () => {
		const { event } = eventWith(() => new Response('session not found', { status: 404 }));
		expect(await chat.messagePage(event, 's1')).toEqual({ status: 404, messages: null, hasOlder: false });
	});

	it('finds the chat in the list for its title and pin (there is no single-chat endpoint)', async () => {
		const { event } = eventWith(() => json({ sessions: [{ id: 's1', title: 'Rent', pinned: true, in_project_id: null, project_id: null, last_message: null, updated_at: '' }] }));
		expect(await chat.findSession(event, 's1')).toMatchObject({ title: 'Rent', pinned: true });
		expect(await chat.findSession(event, 'nope')).toBeNull();
	});

	it('sends a message, and tells a stop from a turn', async () => {
		const { backend, event } = eventWith(() => json({ user_message: message('u', { sender: 'user' }), supervisor_reply: message('s') }));
		const sent = await chat.sendMessage(event, 's1', 'stop');
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/sessions/s1/messages', method: 'POST', body: { text: 'stop' } });
		expect(sent).toMatchObject({ ok: true, data: { stopped: true } });
	});

	it('hands back what the backend said when a call fails', async () => {
		const { event } = eventWith(() => new Response('message is too long', { status: 413 }));
		expect(await chat.sendMessage(event, 's1', 'x')).toEqual({ ok: false, status: 413, message: 'message is too long' });
		const { event: down } = eventWith(() => 'unreachable');
		expect(await chat.sendMessage(down, 's1', 'x')).toEqual({ ok: false, status: 503, message: '' });
	});

	it('refuses an empty message without calling the backend', async () => {
		const { backend, event } = eventWith(() => json({}));
		expect(await chat.sendMessage(event, 's1', '   ')).toMatchObject({ ok: false, status: 400 });
		expect(backend.calls).toHaveLength(0);
	});

	it('starts a chat with its first message, on the model picked for it', async () => {
		const { backend, event } = eventWith((call) => (call.url.endsWith('/api/sessions') ? json({ session_id: 'new' }, 201) : json({ user_message: message('u'), model: {} })));
		const started = await chat.startChat(event, { text: 'hi', model: 'admin:1', thinking: 'high' });
		expect(started).toEqual({ ok: true, data: { sessionId: 'new', sent: true } });
		expect(backend.calls.map((call) => `${call.method} ${call.url.replace('http://api.test', '')}`)).toEqual([
			'POST /api/sessions',
			'PUT /api/sessions/new/model',
			'PUT /api/sessions/new/thinking',
			'POST /api/sessions/new/messages',
		]);
	});

	it('still opens a new chat whose first message did not go', async () => {
		const { event } = eventWith((call) => (call.url.endsWith('/api/sessions') ? json({ session_id: 'new' }, 201) : new Response('', { status: 500 })));
		expect(await chat.startChat(event, { text: 'hi' })).toEqual({ ok: true, data: { sessionId: 'new', sent: false } });
	});

	it('renames, pins and moves a chat in one call shape', async () => {
		const { backend, event } = eventWith(() => json({ title: 'Rent', pinned: true, in_project_id: 'p1' }));
		expect(await chat.updateSession(event, 's1', { title: '  Rent ' })).toMatchObject({ ok: true, data: { title: 'Rent' } });
		await chat.updateSession(event, 's1', { pinned: true });
		await chat.updateSession(event, 's1', { in_project_id: null });
		expect(backend.calls.map((call) => call.body)).toEqual([{ title: 'Rent' }, { pinned: true }, { in_project_id: null }]);
		expect(await chat.updateSession(event, 's1', { title: ' ' })).toMatchObject({ ok: false, status: 400 });
	});

	it('rates a reply, with reasons and a note for a dislike, or takes the rating back', async () => {
		const { backend, event } = eventWith(() => new Response(null, { status: 204 }));
		await chat.setFeedback(event, 's1', 'm1', { rating: 'down', reasons: ['inaccurate'], note: ' off ', includeChat: true });
		await chat.setFeedback(event, 's1', 'm1', { rating: null });
		expect(backend.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/sessions/s1/messages/m1/feedback', body: { rating: 'down', reasons: ['inaccurate'], note: 'off', include_chat: true } });
		expect(backend.calls[1]).toMatchObject({ method: 'DELETE' });
	});

	it('runs the latest turn again: regenerated in a style, or edited', async () => {
		const done = { message_id: 'u1', version: 2, total: 2, edited_at: null };
		const { backend, event } = eventWith(() => json(done, 202));
		expect(await chat.regenerate(event, 's1', 'm1', 'shorter')).toEqual({ ok: true, data: done });
		await chat.editMessage(event, 's1', 'u1', 'new text');
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/sessions/s1/messages/m1/regenerate', body: { style: 'shorter' } });
		expect(backend.calls[1]).toMatchObject({ method: 'PATCH', url: 'http://api.test/api/sessions/s1/messages/u1', body: { text: 'new text' } });
	});

	it('renders the replies of earlier versions', async () => {
		const { event } = eventWith(() => json({ message_id: 'u1', total: 2, versions: [{ version: 1, text: 'old', created_at: '', replies: [{ content: '*x*', agent_display_name: 'Nomi', created_at: '' }] }] }));
		const versions = await chat.messageVersions(event, 's1', 'u1');
		expect(versions.ok && versions.data[0].replies[0].content_html).toContain('<em>x</em>');
	});

	it('lists the projects a chat can move into, with their workspace (the chat stays private)', async () => {
		const { event } = eventWith((call) =>
			call.url.endsWith('/api/projects') ? json({ org_id: 'o2', projects: [{ id: 'p1', name: 'budget-keluarga' }] }) : json({ orgs: [{ id: 'o2', name: 'Keluarga', members: 3 }] }),
		);
		expect(await chat.moveTargets(event)).toEqual([{ id: 'p1', name: 'budget-keluarga', workspace: 'Keluarga' }]);
	});

	it('reads the Chats page: the chats, and the projects they can sit in with their kind and workspace, at once', async () => {
		const sessions = [{ id: 's1', title: 'Rent', pinned: false, in_project_id: null, project_id: null, last_message: null, updated_at: '' }];
		const { backend, event } = eventWith((call) =>
			call.url.endsWith('/api/sessions')
				? json({ sessions })
				: call.url.endsWith('/api/projects')
					? json({ org_id: 'o2', projects: [{ id: 'p1', name: 'Es Kopi Cekek', kind: 'presentation' }, { id: 'p2', name: 'warung-bu-sri' }] })
					: json({ orgs: [{ id: 'o2', name: 'Keluarga', members: 3 }] }),
		);
		expect(await chat.chatsPage(event)).toEqual({
			sessions,
			status: 200,
			projects: [
				{ id: 'p1', name: 'Es Kopi Cekek', kind: 'presentation', workspace: 'Keluarga' },
				{ id: 'p2', name: 'warung-bu-sri', kind: 'web', workspace: 'Keluarga' },
			],
		});
		expect(backend.calls.map((call) => call.url).sort()).toEqual(['http://api.test/api/orgs', 'http://api.test/api/projects', 'http://api.test/api/sessions']);
	});

	it('tells the Chats page what status its list failed with, keeping the projects out of it', async () => {
		const { event } = eventWith((call) => (call.url.endsWith('/api/sessions') ? new Response('', { status: 502 }) : new Response('', { status: 500 })));
		expect(await chat.chatsPage(event)).toEqual({ sessions: null, status: 502, projects: [] });
	});

	it("reads what Home's Today strip sums up, and has nothing to show when it can't", async () => {
		const summary = { since: '', timezone: 'Asia/Jakarta', while_you_were_out: [], today: [], plans: [], while_you_were_out_total: 0, today_total: 0, plans_total: 0 };
		const { backend, event } = eventWith(() => json(summary));
		expect(await chat.homeSummary(event)).toEqual(summary);
		expect(backend.calls[0].url).toBe('http://api.test/api/home');
		expect(await chat.homeSummary(eventWith(() => new Response('', { status: 500 })).event)).toBeNull();
	});

	it('offers only the models the plan includes, and still names the one in use', async () => {
		const model = (key: string, locked: boolean) => ({ key, label: key, model_id: key, free: false, enabled: true, locked });
		const group = (id: string, models: ReturnType<typeof model>[]) => ({ id, source: 'nomi', provider_id: id, has_logo: false, label: id, connection_id: null, error: null, models });
		const { event } = eventWith(() =>
			json({ groups: [group('a', [model('admin:1', true), model('admin:2', false), model('admin:3', true)]), group('b', [model('admin:4', true)])], current: { key: 'admin:3' } }),
		);
		const options = await chat.modelOptions(event);
		expect(options.groups.map((one) => one.models.map((option) => option.key))).toEqual([['admin:2', 'admin:3']]);
	});

	it('lets a sign-in that ran out through as the redirect it is', async () => {
		const { event } = eventWith(() => new Response('', { status: 401 }));
		expect(await thrown(() => chat.sendMessage(event, 's1', 'x'))).toMatchObject({ status: 303, location: '/sign-in' });
	});
	it('reads a teammate’s message on its own with its author, in one call', async () => {
		const { backend, event } = eventWith(() => json(message('u1', { sender: 'user', author_name: 'Sari Wulandari' })));
		const result = await chat.message(event, 's1', 'u1');
		expect(result.ok && result.data.author_name).toBe('Sari Wulandari');
		expect(backend.calls.map((call) => call.url.replace('http://api.test', ''))).toEqual(['/api/sessions/s1/messages/u1']);
	});
});
