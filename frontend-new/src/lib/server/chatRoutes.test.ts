import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from './testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { chatRequest, startRequest } = await import('./chatRoutes');

function eventWith(answer: Parameters<typeof fakeBackend>[0], cookies: Record<string, string> = {}) {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ fetch: backend.fetch, locals: { accessToken: 'token' }, cookies }) };
}

const request = (method: string, body?: unknown, url = 'http://localhost/chat/s1/api/x') =>
	new Request(url, { method, ...(body !== undefined && { body: JSON.stringify(body), headers: { 'content-type': 'application/json' } }) });

describe('the chat page’s own endpoints', () => {
	it('makes a share link with its settings, changes them, and turns it off', async () => {
		const { backend, event } = eventWith(() => json({ id: 'sh1', token: 't1' }));
		const settings = { scope: 'reply', message_id: 'm1', mask: true, anyone: false, expires_in_days: 30, files_open: false };
		await chatRequest(event, 's1', ['share'], request('POST', settings));
		await chatRequest(event, 's1', ['share', 'sh1'], request('PUT', { ...settings, mask: false, files_open: true, expires_in_days: null }));
		await chatRequest(event, 's1', ['share', 'sh1'], request('DELETE'));
		expect(backend.calls.map((call) => [call.method, call.url, call.body])).toEqual([
			['POST', 'http://api.test/api/sessions/s1/shares', settings],
			['PUT', 'http://api.test/api/sessions/s1/shares/sh1', { ...settings, mask: false, files_open: true, expires_in_days: null }],
			['DELETE', 'http://api.test/api/sessions/s1/shares/sh1', undefined],
		]);
		expect((await chatRequest(event, 's1', ['share'], request('POST', { scope: 'all' }))).status).toBe(400);
		expect((await chatRequest(event, 's1', ['share'], request('POST', { scope: 'chat', expires_in_days: 3 }))).status).toBe(400);
	});

	it('proxies crew-made file preview, remake, and delete calls', async () => {
		const { backend, event } = eventWith((call) => {
			if (call.url.includes('/preview')) return json({ file_id: 'f1', name: 'may.csv', rows: [['a', 'b']], total_rows: 1, truncated: false });
			if (call.url.endsWith('/remake')) return json({ user_message_id: 'm1', turn_job_id: 't1' }, 202);
			return json({ file_id: 'f1', deleted_at: '2026-11-18T10:00:00Z', sources_exist: true });
		});
		const preview = await chatRequest(event, 's1', ['files', 'f1', 'preview'], request('GET', undefined, 'http://localhost/chat/s1/api/files/f1/preview?rows=20'));
		expect(preview.status).toBe(200);
		const remade = await chatRequest(event, 's1', ['files', 'f1', 'remake'], request('POST'));
		expect(remade.status).toBe(202);
		const removed = await chatRequest(event, 's1', ['files', 'f1'], request('DELETE'));
		expect(removed.status).toBe(200);
		expect(backend.calls.map((call) => `${call.method} ${call.url}`)).toEqual([
			'GET http://api.test/api/sessions/s1/files/f1/preview?rows=20',
			'POST http://api.test/api/sessions/s1/files/f1/remake',
			'DELETE http://api.test/api/sessions/s1/files/f1',
		]);
	});

	it('records a decision on an approval, remembered or not', async () => {
		const { backend, event } = eventWith(() => json({}));
		await chatRequest(event, 's1', ['messages', 'm1', 'approval'], request('PUT', { decision: 'approve', remember: true }));
		expect(backend.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/sessions/s1/messages/m1/approval', body: { decision: 'approve', remember: true } });
		expect((await chatRequest(event, 's1', ['messages', 'm1', 'approval'], request('PUT', { decision: 'maybe' }))).status).toBe(400);
	});

	it('reads a crew member’s plans, and ticks a step off', async () => {
		const { backend, event } = eventWith(() => json({ plans: [], build: null }));
		const listed = await chatRequest(event, 's1', ['agent-plans', 'a1'], request('GET'));
		expect(await listed.json()).toEqual({ plans: [], build: null });
		await chatRequest(event, 's1', ['agent-plans', 'a1', 'p1', 'items', '2'], request('PUT', { done: true }));
		expect(backend.calls.map((call) => [call.method, call.url, call.body])).toEqual([
			['GET', 'http://api.test/api/sessions/s1/agent-plans/a1', undefined],
			['PUT', 'http://api.test/api/sessions/s1/agent-plans/a1/p1/items/2', { done: true }],
		]);
		expect((await chatRequest(event, 's1', ['agent-plans', 'a1', 'p1', 'items', 'x'], request('PUT', { done: true }))).status).toBe(400);
	});

	it('runs a proposed plan, or researches only, as the backend’s run route', async () => {
		const { backend, event } = eventWith(() => json({ user_message_id: 'm9', turn_job_id: 't9' }, 202));
		const ran = await chatRequest(event, 's1', ['agent-plans', 'a1', 'run'], request('POST', { mode: 'research' }));
		expect(ran.status).toBe(202);
		expect(await ran.json()).toEqual({ user_message_id: 'm9', turn_job_id: 't9' });
		expect(backend.calls.map((call) => [call.method, call.url, call.body])).toEqual([['POST', 'http://api.test/api/sessions/s1/agent-plans/a1/run', { mode: 'research' }]]);
		expect((await chatRequest(event, 's1', ['agent-plans', 'a1', 'run'], request('POST', { mode: 'later' }))).status).toBe(400);
		expect(backend.calls).toHaveLength(1);
	});

	it('says who of the crew is working in the chat now', async () => {
		const { backend, event } = eventWith(() => json({ agent_session_id: 'a1', agent_type: 'money', current_phase: 'working', current_phase_detail: null }));
		const status = await chatRequest(event, 's1', ['agent-status'], request('GET'));
		expect(await status.json()).toMatchObject({ agent_session_id: 'a1', agent_type: 'money' });
		expect(backend.calls[0]).toMatchObject({ method: 'GET', url: 'http://api.test/api/sessions/s1/agent-status' });
	});

	it('marks a reminder done or snoozes it', async () => {
		const { backend, event } = eventWith(() => json({}));
		await chatRequest(event, 's1', ['reminders', 'r1'], request('POST', { action: 'snooze', minutes: 30 }));
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/reminders/r1', body: { action: 'snooze', minutes: 30 } });
		expect((await chatRequest(event, 's1', ['reminders', 'r1'], request('POST', { action: 'later' }))).status).toBe(400);
	});

	it('forgets a memory the reply saved, for its Undo', async () => {
		const { backend, event } = eventWith(() => new Response(null, { status: 204 }));
		expect((await chatRequest(event, 's1', ['memory', 'f9'], request('DELETE'))).status).toBe(200);
		expect(backend.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/memory/f9' });
	});

	it('sends, and answers what was sent', async () => {
		const { backend, event } = eventWith(() => json({ user_message: { id: 'u' } }, 202));
		const response = await chatRequest(event, 's1', ['messages'], request('POST', { text: 'hi' }));
		expect(response.status).toBe(200);
		expect(await response.json()).toMatchObject({ message: { id: 'u' }, stopped: false });
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/sessions/s1/messages', body: { text: 'hi' } });
	});

	it('says how a message is meant to be built, and when it was taken', async () => {
		const { backend, event } = eventWith(() => json({ user_message: { id: 'u' }, taken: 'next' }, 202));
		const response = await chatRequest(event, 's1', ['messages'], request('POST', { text: 'bigger', mode: 'plan', when: 'after' }));
		expect(await response.json()).toMatchObject({ message: { id: 'u' }, taken: 'next' });
		expect(backend.calls[0].body).toEqual({ text: 'bigger', mode: 'plan', when: 'after' });
		await chatRequest(event, 's1', ['messages'], request('POST', { text: 'bigger', mode: 'fast', when: 'soon' }));
		expect(backend.calls[1].body).toEqual({ text: 'bigger' });
	});

	it('keeps the answers to a card’s questions', async () => {
		const { backend, event } = eventWith(() => json({ id: 'm1' }));
		const answers = [{ question_id: 'q1', values: ['Tunai saja'] }];
		const response = await chatRequest(event, 's1', ['messages', 'm1', 'answers'], request('POST', { answers }));
		expect(await response.json()).toMatchObject({ id: 'm1' });
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/sessions/s1/messages/m1/answers', body: { answers } });
		for (const wrong of [undefined, 'yes', [], [{ question_id: 'q1' }], [{ question_id: 'q1', values: [3] }]]) {
			expect((await chatRequest(event, 's1', ['messages', 'm1', 'answers'], request('POST', { answers: wrong }))).status).toBe(400);
		}
		expect(backend.calls).toHaveLength(1);
	});

	it('changes the plan and starts building it, at the version the person sees', async () => {
		const { backend, event } = eventWith((call) => (call.method === 'POST' ? json({ user_message_id: 'm9', turn_job_id: 't9' }, 202) : json({ id: 'm2' })));
		const parts = { purpose: 'Mencatat pesanan' };
		expect(await (await chatRequest(event, 's1', ['plan'], request('PATCH', { version: 1, title: 'Kasir', parts }))).json()).toMatchObject({ id: 'm2' });
		const built = await chatRequest(event, 's1', ['plan', 'build'], request('POST', { version: 2 }));
		expect(built.status).toBe(202);
		expect(backend.calls.map((call) => [call.method, call.url, call.body])).toEqual([
			['PATCH', 'http://api.test/api/sessions/s1/plan', { version: 1, title: 'Kasir', parts }],
			['POST', 'http://api.test/api/sessions/s1/plan/build', { version: 2 }],
		]);
		expect((await chatRequest(event, 's1', ['plan'], request('PATCH', { title: 'Kasir', parts }))).status).toBe(400);
		expect((await chatRequest(event, 's1', ['plan', 'build'], request('POST', {}))).status).toBe(400);
	});

	it('says a plan somebody else changed first is out of date', async () => {
		const { event } = eventWith(() => new Response('the plan was changed; look at its newest version first', { status: 409 }));
		expect((await chatRequest(event, 's1', ['plan'], request('PATCH', { version: 1, title: 'Kasir', parts: {} }))).status).toBe(409);
		expect((await chatRequest(event, 's1', ['plan', 'build'], request('POST', { version: 1 }))).status).toBe(409);
	});

	it('loads an earlier page before a message', async () => {
		const { backend, event } = eventWith(() => json({ messages: [], has_more: false }));
		const response = await chatRequest(event, 's1', ['messages'], request('GET', undefined, 'http://localhost/chat/s1/api/messages?before=m5'));
		expect(await response.json()).toEqual({ messages: [], hasOlder: false });
		expect(backend.calls[0].url).toContain('before=m5');
	});

	it('routes each message action to its backend call', async () => {
		const { backend, event } = eventWith(() => json({ message_id: 'u', version: 2, total: 2, edited_at: null }));
		await chatRequest(event, 's1', ['messages', 'm1', 'regenerate'], request('POST', { style: 'longer' }));
		await chatRequest(event, 's1', ['messages', 'm1'], request('PATCH', { text: 'edited' }));
		await chatRequest(event, 's1', ['messages', 'm1', 'retry'], request('POST'));
		await chatRequest(event, 's1', ['messages', 'm1', 'feedback'], request('PUT', { rating: 'up' }));
		await chatRequest(event, 's1', ['session'], request('PATCH', { pinned: true }));
		await chatRequest(event, 's1', ['thinking'], request('PUT', { level: 'high' }));
		await chatRequest(event, 's1', ['model'], request('PUT', { key: 'admin:1' }));
		expect(backend.calls.map((call) => `${call.method} ${call.url.replace('http://api.test/api/sessions/s1', '')}`)).toEqual([
			'POST /messages/m1/regenerate',
			'PATCH /messages/m1',
			'POST /messages/m1/retry',
			'PUT /messages/m1/feedback',
			'PATCH ',
			'PUT /thinking',
			'PUT /model',
		]);
	});

	it('says what deleting a reply takes with it, then deletes it (Share & delete, step 4)', async () => {
		const related = { message_ids: ['m1'], transactions: [], reminders: [{ id: 'r1', label: 'Bayar listrik', amount_cents: null, kind: null }], plans: [], tasks: [], files: [] };
		const { backend, event } = eventWith(() => json(related));
		const preview = await chatRequest(event, 's1', ['messages', 'm1', 'delete'], request('GET'));
		expect(await preview.json()).toEqual(related);
		const gone = await chatRequest(event, 's1', ['messages', 'm1'], request('DELETE'));
		expect(gone.status).toBe(200);
		expect(backend.calls.map((call) => `${call.method} ${call.url.replace('http://api.test/api/sessions/s1', '')}`)).toEqual(['GET /messages/m1/delete', 'DELETE /messages/m1']);
	});

	it('refuses what it doesn’t know, or a body that isn’t right', async () => {
		const { backend, event } = eventWith(() => json({}));
		expect((await chatRequest(event, 's1', ['nope'], request('GET'))).status).toBe(404);
		expect((await chatRequest(event, 's1', ['messages', 'm1', 'regenerate'], request('POST', { style: 'louder' }))).status).toBe(400);
		expect((await chatRequest(event, 's1', ['thinking'], request('PUT', { level: 'off' }))).status).toBe(400);
		expect((await chatRequest(event, 's1', ['session'], request('PATCH', { colour: 'red' }))).status).toBe(400);
		expect(backend.calls).toHaveLength(0);
	});

	it('passes the backend’s refusal on, with its words', async () => {
		const { event } = eventWith(() => new Response('the crew is already working in this chat', { status: 409 }));
		const response = await chatRequest(event, 's1', ['messages', 'm1', 'regenerate'], request('POST', { style: 'again' }));
		expect(response.status).toBe(409);
		expect(await response.json()).toEqual({ error: 'the crew is already working in this chat' });
	});

	it('says signed_out (401) when the sign-in can’t be renewed, instead of redirecting a fetch', async () => {
		const { event } = eventWith(() => new Response('', { status: 401 }));
		const response = await chatRequest(event, 's1', ['messages'], request('POST', { text: 'hi' }));
		expect(response.status).toBe(401);
		expect(await response.json()).toEqual({ error: 'signed_out' });
	});

	it('stops only Sora from the Design Studio, not the whole chat', async () => {
		const { event, backend } = eventWith(() => new Response(null, { status: 202 }));
		expect((await chatRequest(event, 's1', ['design', 'stop'], request('POST', {}))).status).toBe(202);
		expect(backend.calls).toHaveLength(1);
		expect(backend.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/sessions/s1/design/stop' });
	});

	it('loads the Design Studio and routes feedback, approval, publish, and refine calls', async () => {
		const { backend, event } = eventWith((call) => {
			if (call.url.endsWith('/design')) return json({ directions: { version: 1, brief_version: 1, directions: [] }, previews: [], feedback: [], approval: null });
			if (call.url.endsWith('/design/feedback')) return json({ id: 'f1', number: 1 }, 201);
			if (call.url.endsWith('/design/approval')) return json({ version: 2, note: null, created_at: '2026-11-18T10:00:00Z' }, 201);
			if (call.url.endsWith('/design/select-and-build'))
				return json({ approval: { version: 2, note: 'Selected Design 1', created_at: '2026-11-18T10:00:00Z' }, handoff_version: 1, direction_id: 'editorial', delegated_to: 'coding', project_id: 'p1' }, 201);
			if (call.url.endsWith('/design/swap-palette'))
				return json({ version: 3, palette_id: 'obsidian-craft', palette_name: 'Obsidian Craft', updated_tokens: 4 }, 201);
			if (call.url.endsWith('/design/edit')) return json({ version: 4 }, 201);
			if (call.url.endsWith('/design/publish')) return json({ version: 2, published_url: 'https://preview.example/v2', publish_error: null });
			return json({ user_message: { id: 'u1' } }, 202);
		});
		const loaded = await chatRequest(event, 's1', ['design'], request('GET'));
		expect(loaded.status).toBe(200);
		expect(await loaded.json()).toEqual({ directions: { version: 1, brief_version: 1, directions: [] }, previews: [], feedback: [], approval: null, app_exists: false });

		const fb = await chatRequest(event, 's1', ['design', 'feedback'], request('POST', { version: 2, level: 'section', page: 'index.html', element_id: 'hero', body: 'Shorter' }));
		expect(fb.status).toBe(201);

		const approved = await chatRequest(event, 's1', ['design', 'approval'], request('POST', { version: 2 }));
		expect(approved.status).toBe(201);

		const built = await chatRequest(
			event,
			's1',
			['design', 'select-and-build'],
			request('POST', { version: 2, direction_id: 'editorial', screen_id: 'design-1' }),
		);
		expect(built.status).toBe(201);

		const swapped = await chatRequest(
			event,
			's1',
			['design', 'swap-palette'],
			request('POST', { version: 2, palette_id: 'obsidian-craft', screen_id: 'design-2' }),
		);
		expect(swapped.status).toBe(201);

		const edits = [{ screen: 'home', part: 'title', text: 'Kopi Dago' }];
		const edited = await chatRequest(event, 's1', ['design', 'edit'], request('POST', { version: 3, edits }));
		expect([edited.status, await edited.json()]).toEqual([201, { version: 4 }]);
		expect((await chatRequest(event, 's1', ['design', 'edit'], request('POST', { version: 3 }))).status).toBe(400);

		const published = await chatRequest(event, 's1', ['design', 'publish'], request('POST', { version: 2 }));
		expect(published.status).toBe(200);

		const refined = await chatRequest(event, 's1', ['design', 'refine'], request('POST', { text: '@Sora Please act on #1' }));
		expect(refined.status).toBe(202);

		expect(backend.calls.map((c) => `${c.method} ${c.url.replace('http://api.test/api/sessions/s1', '')}`)).toEqual([
			'GET /design',
			'POST /design/feedback',
			'POST /design/approval',
			'POST /design/select-and-build',
			'POST /design/swap-palette',
			'POST /design/edit',
			'POST /design/publish',
			'POST /messages',
		]);
	});
});

describe('exporting a version of what Sora made', () => {
	it('passes the rendered file through with its name, and asks for the format given', async () => {
		const { backend, event } = eventWith(
			() =>
				new Response(new Uint8Array([37, 80, 68, 70]), {
					headers: { 'content-type': 'application/pdf', 'content-disposition': 'attachment; filename="pitch-deck-v4.pdf"' },
				}),
		);
		const response = await chatRequest(event, 's1', ['design', 'versions', '4', 'export'], request('GET', undefined, 'http://localhost/chat/s1/api/design/versions/4/export?format=pdf'));
		expect(response.status).toBe(200);
		expect(response.headers.get('content-type')).toBe('application/pdf');
		expect(response.headers.get('content-disposition')).toBe('attachment; filename="pitch-deck-v4.pdf"');
		expect(new Uint8Array(await response.arrayBuffer())).toEqual(new Uint8Array([37, 80, 68, 70]));
		expect(backend.calls.map((call) => `${call.method} ${call.url}`)).toEqual(['GET http://api.test/api/sessions/s1/design/versions/4/export?format=pdf']);

		const pngRes = await chatRequest(event, 's1', ['design', 'versions', '4', 'export'], request('GET', undefined, 'http://localhost/chat/s1/api/design/versions/4/export?format=png&target=home&theme=dark'));
		expect(pngRes.status).toBe(200);
		expect(backend.calls[1].url).toBe('http://api.test/api/sessions/s1/design/versions/4/export?format=png&target=home&theme=dark');
	});

	it('refuses a format or version it doesn’t know without asking the backend', async () => {
		const { backend, event } = eventWith(() => json({}));
		const at = (version: string, format: string) => chatRequest(event, 's1', ['design', 'versions', version, 'export'], request('GET', undefined, `http://localhost/x?format=${format}`));
		expect((await at('4', 'docx')).status).toBe(400);
		expect((await at('four', 'pdf')).status).toBe(400);
		expect(backend.calls).toEqual([]);
	});

	it('says why the backend couldn’t make it', async () => {
		const { event } = eventWith(() => new Response('chromium is not available', { status: 503 }));
		const response = await chatRequest(event, 's1', ['design', 'versions', '4', 'export'], request('GET', undefined, 'http://localhost/x?format=pptx'));
		expect(response.status).toBe(503);
		expect(await response.json()).toEqual({ error: 'chromium is not available' });
	});
});

describe('starting a chat', () => {
	it('creates it with its first message and says where it is', async () => {
		const { event } = eventWith((call) => (call.url.endsWith('/api/sessions') ? json({ session_id: 'new' }, 201) : json({ user_message: {} }, 202)));
		const response = await startRequest(event, request('POST', { text: 'hi' }, 'http://localhost/chat'));
		expect(await response.json()).toEqual({ sessionId: 'new', sent: true });
	});

	it('refuses an empty message', async () => {
		const { event } = eventWith(() => json({}));
		expect((await startRequest(event, request('POST', { text: ' ' }, 'http://localhost/chat'))).status).toBe(400);
	});
});
