import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load } = await import('./+page.server');

const run = async (answer: Response, accessToken?: string, beta: 'open' | 'closed' = 'open') => {
	const api = fakeBackend((call) =>
		call.url.endsWith('/api/waitlist/status') ? json({ open: true, closed_message: '', launch_date: '2027-02-07', beta }) : answer,
	);
	const result = await load(fakeEvent({ params: { token: 'tok' }, fetch: api.fetch, locals: { accessToken } }) as never);
	return { api, result };
};

describe('a shared link', () => {
	it('opens read-only with its messages rendered, as the person sharing chose', async () => {
		const { api, result } = await run(
			json({ title: 'Belanja •••', scope: 'chat', masked: true, expires_at: '2026-11-18T00:00:00Z', messages: [{ sender: 'user', agent_display_name: null, content: 'Berapa?', created_at: '2026-11-11T05:00:00Z' }, { sender: 'assistant', agent_display_name: 'Dana', content: 'Rp **•••**', created_at: '2026-11-11T05:00:02Z' }] }),
		);
		expect(api.calls[0].url).toBe('http://api.test/api/shared/tok');
		expect(result).toMatchObject({ state: 'open', chat: { title: 'Belanja •••', masked: true, expiresAt: '2026-11-18T00:00:00Z' } });
		expect((result as { chat: { messages: { html: string }[] } }).chat.messages[1].html).toContain('<strong>•••</strong>');
	});

	it('sends code as text, which this page shows in one colour', async () => {
		const { result } = await run(json({ title: null, scope: 'chat', masked: false, expires_at: null, messages: [{ sender: 'assistant', agent_display_name: 'Koda', content: '```ts\nconst x = 1;\n```', created_at: '2026-11-11T05:00:02Z' }] }));
		expect((result as { chat: { messages: { html: string }[] } }).chat.messages[0].html).toContain('<pre data-lang="ts" class="shiki-fallback"><code>const x = 1;</code></pre>');
	});

	it('lists the files a message went with by name only, private, with no way to open them (G16)', async () => {
		const tag = '<attachment id="5b0c" name="bca-sep-2026.pdf" kind="pdf" mime="application/pdf" size="4404019"/>';
		const { result } = await run(
			json({ title: null, scope: 'reply', masked: true, expires_at: null, shared_by: 'M. P.', messages: [{ sender: 'user', agent_display_name: null, content: `What did I spend?\n\n${tag}`, created_at: '2026-11-11T05:00:00Z' }, { sender: 'assistant', agent_display_name: 'Maya', content: 'Rent was Rp •••.', created_at: '2026-11-11T05:00:02Z' }] }),
		);
		const chat = (result as { chat: { sharedBy: string; files: boolean; messages: { html: string; files: { name: string; type: string }[] }[] } }).chat;
		expect(chat.sharedBy).toBe('M. P.');
		expect(chat.files).toBe(true);
		expect(chat.messages[0].files).toEqual([{ name: 'bca-sep-2026.pdf', type: 'PDF' }]);
		expect(chat.messages[0].html).not.toContain('attachment');
		expect(JSON.stringify(result)).not.toContain('5b0c');
	});

	it('exposes open file links and owner controls only when files_open or own is set', async () => {
		const { result } = await run(
			json({
				title: 'Monthly sheet',
				scope: 'chat',
				masked: false,
				expires_at: null,
				shared_by: 'Mario',
				files_open: true,
				own: true,
				share_id: '11111111-1111-1111-1111-111111111111',
				session_id: '22222222-2222-2222-2222-222222222222',
				views: 4,
				files: [
					{
						message_index: 1,
						name: 'budget.csv',
						kind: 'spreadsheet',
						size: 2048,
						pages: null,
						made_by_crew: true,
						url: '/api/shared/tok/files/33333333-3333-3333-3333-333333333333',
					},
				],
				messages: [
					{ sender: 'user', agent_display_name: null, content: 'Make a CSV', created_at: '2026-11-11T05:00:00Z' },
					{ sender: 'assistant', agent_display_name: 'Maya', content: 'Here is your CSV.', created_at: '2026-11-11T05:00:02Z' },
				],
			}),
			'access-token',
		);
		expect(result).toMatchObject({
			state: 'open',
			token: 'tok',
			chat: {
				filesOpen: true,
				owner: {
					shareId: '11111111-1111-1111-1111-111111111111',
					sessionId: '22222222-2222-2222-2222-222222222222',
					views: 4,
				},
			},
		});
		const chat = (result as { chat: { messages: { files: { name: string; href?: string; madeByCrew?: boolean }[] }[] } }).chat;
		expect(chat.messages[1].files[0]).toMatchObject({
			name: 'budget.csv',
			madeByCrew: true,
			href: '/shared/tok/files/33333333-3333-3333-3333-333333333333',
		});
	});

	it('says a link that isn’t there (expired, turned off or never made) isn’t available', async () => {
		expect((await run(new Response('link not found', { status: 404 }))).result).toEqual({ state: 'gone', waitlistActive: false });
	});

	it('asks someone signed out to sign in when the link is for signed-in people only', async () => {
		expect((await run(new Response('sign in to open this link', { status: 401 }))).result).toEqual({ state: 'signin', waitlistActive: false });
	});

	it('reports waitlistActive when waitlist mode is active', async () => {
		expect((await run(new Response('link not found', { status: 404 }), undefined, 'closed')).result).toEqual({ state: 'gone', waitlistActive: true });
	});
});
