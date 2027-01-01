import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import type { User } from '$lib/domain/types';
import { agentBearer, createAgentToken, isAgentApiPath, listAgentTokens, revokeAgentToken, userForAgentToken } from './agent-auth';
import { listAgentEvents, type AgentCaller } from './agent-tasks';
import { closeDb, ensureReady, sql } from './db';
import { memberForGitHubLogin, normalizePrSnapshot, syncPullRequestToIssues, trackUntrackedPr } from './github-pr-sync';
import { handleMcpMessage } from './mcp';
import { createIssue, createProject } from './projects-repo';
import { parseIssueCreate, parseProjectCreate } from './projects-validate';
import { updateSettings } from './repo';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;

describe.skipIf(!DB_URL)('agent board tracking (tokens, MCP, PR sync)', () => {
	let prevUrl: string | undefined;
	let marioId = 0;
	let trianId = 0;
	let caller: AgentCaller;
	let rpcId = 0;

	const rpc = async (method: string, params?: Record<string, unknown>) => {
		const r = await handleMcpMessage({ jsonrpc: '2.0', id: ++rpcId, method, params }, caller);
		return r!;
	};
	const tool = async (name: string, args: Record<string, unknown>) => {
		const r = (await rpc('tools/call', { name, arguments: args })).result as { isError?: boolean; structuredContent?: any; content: { text: string }[] };
		return r;
	};
	const card = async (key: string) => (await sql()`SELECT i.*, m.name AS assignee_name FROM issues i LEFT JOIN members m ON m.id = i.assignee_id WHERE i.key = ${key}`)[0];
	const count = async () => (await sql()`SELECT count(*)::int AS n FROM issues`)[0].n as number;

	async function addCard(projectId: number, title: string, extra: Record<string, unknown> = {}) {
		const parsed = parseIssueCreate({ projectId, title, status: 'todo', assigneeId: null, parentId: null, sprintId: null, startDate: null, dueDate: null, ...extra });
		if (!parsed.ok) throw new Error(JSON.stringify(parsed.errors));
		return createIssue(parsed.data, null);
	}

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		prevUrl = process.env.DATABASE_URL;
		process.env.DATABASE_URL = DB_URL;
		await closeDb();
		await ensureReady();

		const db = sql();
		const members = await db`SELECT id, name FROM members ORDER BY id`;
		marioId = members.find((m) => m.name === 'Mario')?.id;
		trianId = members.find((m) => m.name === 'Trian')?.id;
		const [u] = await db`
			INSERT INTO users (email, name, password_hash, role, member_id)
			VALUES ('mario-agent-test@nomi.build', 'Mario', 'hash', 'member', ${marioId})
			RETURNING *`;
		const user: User = { id: u.id, email: u.email, name: 'Mario', role: 'member', memberId: marioId, mustReset: false, isFounder: true, canEditWiki: true };
		caller = { user, agentName: 'Claude Code', origin: 'https://portal.nomi.build' };

		const p = parseProjectCreate({ key: 'AGT', name: 'Agent tracking test', teamId: null, leadId: null, startDate: null, dueDate: null });
		if (!p.ok) throw new Error(JSON.stringify(p.errors));
		const proj = await createProject(p.data, marioId);
		await addCard(proj.id, 'Checkout retry button for failed payments');
		await addCard(proj.id, 'Invoice PDF export', { status: 'idea', assigneeId: trianId });
		await addCard(proj.id, 'Wiki sidebar search', { assigneeId: trianId });
		await addCard(proj.id, 'Push banner copy');
		await addCard(proj.id, 'Push banner layout');
		await addCard(proj.id, 'Release notes RSS feed');
	});

	afterAll(async () => {
		await closeDb();
		process.env.DATABASE_URL = prevUrl;
	});

	it('issues, resolves, lists and revokes personal agent tokens', async () => {
		const { token, raw } = await createAgentToken(caller.user.id, marioId, 'Claude Code · MacBook');
		expect(raw.startsWith('npt_')).toBe(true);
		expect(token.tokenPrefix).toBe(raw.slice(0, 10));
		expect(JSON.stringify(await listAgentTokens(caller.user.id))).not.toContain(raw);

		const hit = await userForAgentToken(raw);
		expect(hit?.user.memberId).toBe(marioId);
		expect(hit?.tokenName).toBe('Claude Code · MacBook');

		const req = new Request('https://portal.nomi.build/api/mcp', { headers: { authorization: `Bearer ${raw}` } });
		expect(agentBearer(req)).toBe(raw);
		expect(agentBearer(new Request('https://x/api/mcp', { headers: { authorization: 'Bearer some-brain-token-1234567890' } }))).toBeNull();
		expect(isAgentApiPath('/api/mcp')).toBe(true);
		expect(isAgentApiPath('/api/agent-tasks/start')).toBe(true);
		expect(isAgentApiPath('/api/issues')).toBe(false);

		expect(await revokeAgentToken(token.id, caller.user.id + 999)).toBe(false);
		expect(await revokeAgentToken(token.id, caller.user.id)).toBe(true);
		expect(await userForAgentToken(raw)).toBeNull();
		expect(await listAgentTokens(caller.user.id)).toHaveLength(0);
	});

	it('speaks MCP: initialize, notifications, tools/list, unknown methods', async () => {
		const init = await rpc('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code', version: '2' } });
		expect(init.result).toMatchObject({ protocolVersion: '2025-03-26', serverInfo: { name: 'nomi-portal' }, capabilities: { tools: {}, resources: {} } });
		expect((await rpc('initialize', { protocolVersion: '1999-01-01' })).result).toMatchObject({ protocolVersion: '2025-06-18' });
		expect(await handleMcpMessage({ jsonrpc: '2.0', method: 'notifications/initialized' }, caller)).toBeNull();
		const tools = ((await rpc('tools/list')).result as { tools: { name: string }[] }).tools.map((t) => t.name);
		expect(tools).toEqual([
			'nomi_find_tasks',
			'nomi_start_task',
			'nomi_update_task',
			'nomi_assign_task',
			'nomi_link_pr',
			'nomi_complete_task',
			'nomi_read_context',
			'nomi_post_chat',
			'sora_search_moodboard',
			'sora_get_reference_extract',
		]);
		expect((await rpc('nope/never')).error?.code).toBe(-32601);
		expect((await rpc('ping')).result).toEqual({});
	});

	it('picks up the existing card from a clear title match instead of creating one', async () => {
		const before = await count();
		const r = await tool('nomi_start_task', { title: 'Add retry when checkout payments fail', projectKey: 'AGT' });
		expect(r.isError).toBeUndefined();
		expect(r.structuredContent).toMatchObject({ key: 'AGT-1', matched: 'title', status: 'in_progress', assignee: 'Mario', agent: { name: 'Claude Code', state: 'working' } });
		expect(r.structuredContent.branch).toBe('feat/agt-1-checkout-retry-button-for-failed-payments');
		expect(await count()).toBe(before);

		const again = await tool('nomi_start_task', { title: 'Add retry when checkout payments fail', projectKey: 'AGT' });
		expect(again.structuredContent).toMatchObject({ key: 'AGT-1', matched: 'already_working' });
	});

	it('asks instead of taking someone else’s card or guessing between twins, and creates nothing', async () => {
		const before = await count();
		const theirs = await tool('nomi_start_task', { title: 'Invoice PDF export', projectKey: 'AGT' });
		expect(theirs.structuredContent).toMatchObject({ needsChoice: true });
		expect(theirs.structuredContent.candidates.map((c: { key: string }) => c.key)).toEqual(['AGT-2']);

		const twins = await tool('nomi_start_task', { title: 'push banner', projectKey: 'AGT' });
		expect(twins.structuredContent.candidates.map((c: { key: string }) => c.key).sort()).toEqual(['AGT-4', 'AGT-5']);
		expect(await count()).toBe(before);
		expect((await card('AGT-2')).status).toBe('idea');
	});

	it('picks up the card named in the branch, keeping its assignee', async () => {
		const r = await tool('nomi_start_task', { title: 'Search polish', branch: 'feat/agt-3-search' });
		expect(r.structuredContent).toMatchObject({ key: 'AGT-3', matched: 'branch', status: 'in_progress', assignee: 'Trian' });
		expect((await card('AGT-3')).github_branch).toBe('feat/agt-3-search');
	});

	it('creates a card only for new work, and says so', async () => {
		const fresh = await tool('nomi_start_task', { title: 'Dark mode for the release calendar', projectKey: 'AGT', agentName: 'Antigravity' });
		expect(fresh.structuredContent).toMatchObject({ key: 'AGT-7', matched: 'created', status: 'in_progress', assignee: 'Mario', agent: { name: 'Antigravity' } });
		const forced = await tool('nomi_start_task', { title: 'Push banner copy', projectKey: 'AGT', createNew: true });
		expect(forced.structuredContent).toMatchObject({ key: 'AGT-8', matched: 'created' });
		const missing = await tool('nomi_start_task', { title: 'x', issueKey: 'AGT-999' });
		expect(missing.isError).toBe(true);
		expect(missing.content[0].text).toContain('AGT-999');
	});

	it('updates, links the PR, and the merge webhook finds the card by URL', async () => {
		const blocked = await tool('nomi_update_task', { issueKey: 'AGT-1', status: 'blocked', note: 'Waiting on Midtrans sandbox keys', comment: 'Blocked on sandbox keys.' });
		expect(blocked.structuredContent).toMatchObject({ status: 'blocked', agent: { state: 'blocked', note: 'Waiting on Midtrans sandbox keys' } });
		expect((await sql()`SELECT count(*)::int AS n FROM issue_comments WHERE issue_id = ${(await card('AGT-1')).id}`)[0].n).toBe(1);

		await tool('nomi_update_task', { issueKey: 'AGT-1', status: 'in_progress' });
		const linked = await tool('nomi_link_pr', { issueKey: 'AGT-1', prUrl: 'https://github.com/triandamai/nomi-v2/pull/612' });
		expect(linked.structuredContent).toMatchObject({ status: 'review', pr: { number: 612, state: 'open' }, agent: { state: 'review' } });

		const snap = normalizePrSnapshot({ number: 612, title: 'feat(checkout): retry payments', body: 'No key here', html_url: 'https://github.com/triandamai/nomi-v2/pull/612', head: { ref: 'feat/retry' }, base: { ref: 'staging/0.1.40' }, user: { login: 'marioprasetyo' }, merged: true, state: 'closed' })!;
		const merged = await syncPullRequestToIssues(snap);
		expect(merged.matchedKeys).toEqual(['AGT-1']);
		const done = await card('AGT-1');
		expect(done.status).toBe('done');
		expect(done.agent_state).toBe('');
		expect(done.agent_name).toBe('Claude Code');

		const events = (await listAgentEvents(done.id)).map((e) => e.event);
		expect(events).toEqual(['completed', 'pr_linked', 'updated', 'blocked', 'started']);

		const [post] = await sql()`SELECT m.body, m.bot_name FROM chat_messages m JOIN chat_channels c ON c.id = m.channel_id WHERE c.slug = 'ship-log' ORDER BY m.id DESC LIMIT 1`;
		expect(post).toMatchObject({ bot_name: 'Nomi' });
		expect(post.body).toContain('#612');
		expect(post.body).toContain('AGT-1');
	});

	it('links an untracked PR to the card it clearly matches, creates one only for new work, never twice', async () => {
		expect(memberForGitHubLogin('marioprasetyo', [{ id: 1, name: 'Mario' }, { id: 2, name: 'Trian' }])).toBe(1);
		expect(memberForGitHubLogin('octocat', [{ id: 1, name: 'Mario' }])).toBeNull();

		const pr = (n: number, title: string, base = 'staging/0.1.40') =>
			normalizePrSnapshot({ number: n, title, body: '', html_url: `https://github.com/triandamai/nomi-v2/pull/${n}`, head: { ref: `feat/x-${n}` }, base: { ref: base }, user: { login: 'marioprasetyo' }, state: 'open' })!;

		expect(await trackUntrackedPr(pr(700, 'feat(releases): release notes RSS feed'))).toEqual({ action: 'linked', key: 'AGT-6' });
		expect((await card('AGT-6')).status).toBe('review');

		const before = await count();
		const created = await trackUntrackedPr(pr(701, 'feat(stats): weekly signup funnel chart'));
		expect(created.action).toBe('created');
		expect(created.key).toMatch(/^KAN-/);
		const c = await card(created.key!);
		expect(c).toMatchObject({ status: 'review', github_pr_number: 701, assignee_name: 'Mario' });
		expect(await count()).toBe(before + 1);
		expect((await syncPullRequestToIssues(pr(701, 'feat(stats): weekly signup funnel chart'))).matchedKeys).toEqual([created.key]);

		expect(await trackUntrackedPr(pr(702, 'feat: push banner', 'staging/0.1.40'))).toMatchObject({ action: 'ambiguous' });
		expect(await trackUntrackedPr(pr(703, 'chore: bump deps', 'main'))).toEqual({ action: 'skipped' });
		await updateSettings({ boardAutomation: { autoCreateUntrackedPr: false, defaultProjectKey: 'KAN', postShipLogOnMerge: true } });
		expect(await trackUntrackedPr(pr(704, 'feat(stats): a brand new thing'))).toEqual({ action: 'skipped' });
		expect(await count()).toBe(before + 1);
	});

	it('serves the active board and team context as resources and tools', async () => {
		const list = (await rpc('resources/list')).result as { resources: { uri: string }[] };
		expect(list.resources.map((r) => r.uri)).toEqual(['nomi://brain/llms-full.txt', 'nomi://board/active']);
		const board = (await rpc('resources/read', { uri: 'nomi://board/active' })).result as { contents: { text: string }[] };
		const keys = JSON.parse(board.contents[0].text).tasks.map((t: { key: string }) => t.key);
		expect(keys).toEqual(expect.arrayContaining(['AGT-3', 'AGT-7']));
		const wiki = await tool('nomi_read_context', { source: 'wiki' });
		expect(wiki.structuredContent.pages.length).toBeGreaterThan(0);
		const { createLearnPage } = await import('./learn-repo');
		const lesson = await createLearnPage({ parentId: null, title: 'Landing page prompt', icon: 'prompt', body: 'Tulis judul.', sourceUrl: null }, caller.user.id);
		const learnList = await tool('nomi_read_context', { source: 'learn' });
		expect(learnList.structuredContent.pages).toEqual([{ slug: `landing-page-prompt-${lesson.id}`, title: 'Landing page prompt', parentId: null }]);
		const opened = await tool('nomi_read_context', { source: 'learn', slug: learnList.structuredContent.pages[0].slug });
		expect(opened.structuredContent.body).toBe('Tulis judul.');
		expect((await tool('nomi_read_context', { source: 'learn', slug: 'nothing-here' })).isError).toBe(true);
		const found = await tool('nomi_find_tasks', { query: 'push banner', projectKey: 'AGT' });
		expect(found.structuredContent.tasks.map((t: { key: string }) => t.key).sort()).toEqual(['AGT-4', 'AGT-5', 'AGT-8']);
		const posted = await tool('nomi_post_chat', { channel: '#ship-log', body: 'AGT-7 dark mode is on staging.' });
		expect(posted.structuredContent).toMatchObject({ posted: true, channel: 'ship-log' });
	});

	it('hands a card to a teammate by name or email, back to To Do, and never guesses who', async () => {
		const handed = await tool('nomi_assign_task', { issueKey: 'agt-8', assignee: 'brama', status: 'todo' });
		expect(handed.structuredContent).toMatchObject({ key: 'AGT-8', assignee: 'Brama', status: 'todo', agent: null });
		const [event] = await listAgentEvents((await card('AGT-8')).id);
		expect(event).toMatchObject({ event: 'updated', summary: 'Assigned to Brama, moved to todo' });

		await sql()`UPDATE members SET email = 'alfi@nomi.build' WHERE name = 'Alfi'`;
		const before = (await card('AGT-6')).status;
		const byEmail = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'Alfi@Nomi.build' });
		expect(byEmail.structuredContent).toMatchObject({ assignee: 'Alfi', status: before });
		const byPrefix = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'Her' });
		expect(byPrefix.structuredContent).toMatchObject({ assignee: 'Herry' });
		const mine = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'me' });
		expect(mine.structuredContent).toMatchObject({ assignee: 'Mario' });

		const twins = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'a' });
		expect(twins.isError).toBe(true);
		expect(twins.content[0].text).toContain('Alfi');
		expect(twins.content[0].text).toContain('Azdi');
		const nobody = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'Zaki' });
		expect(nobody.isError).toBe(true);
		expect(nobody.content[0].text).toContain('Brama');
		const badStatus = await tool('nomi_assign_task', { issueKey: 'AGT-6', assignee: 'Brama', status: 'later' });
		expect(badStatus.isError).toBe(true);
		expect((await card('AGT-6')).assignee_name).toBe('Mario');
	});
});
