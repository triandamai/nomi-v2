import { boardAutomation, prNumberFromUrl } from '$lib/domain/agent-work';
import { suggestGitBranch } from '$lib/domain/projects';
import { resolveTaskCard, type MatchCandidate, type MatchCard } from '$lib/domain/task-match';
import type { PendingQuery, Row as PgRow } from 'postgres';
import type { Issue, IssueStatus, User } from '$lib/domain/types';
import { sql } from './db';
import { nextStatusForPr } from './github-pr-sync';
import { createIssue, createIssueComment, updateIssue } from './projects-repo';
import { parseIssueCreate } from './projects-validate';
import { getSettings } from './repo';

export type AgentCaller = { user: User; agentName: string; origin: string };

export class AgentTaskError extends Error {
	constructor(
		public status: number,
		message: string,
	) {
		super(message);
	}
}

export type TaskSummary = {
	id: number;
	key: string;
	title: string;
	status: IssueStatus;
	project: string;
	assignee: string | null;
	branch: string;
	agent: { name: string; state: string; note: string; updatedAt: string | null } | null;
	pr: { number: number; state: string; url: string } | null;
	url: string;
};

export type AgentEvent = {
	id: number;
	issueId: number;
	memberId: number | null;
	memberName: string | null;
	agentName: string;
	event: 'started' | 'updated' | 'pr_linked' | 'completed' | 'blocked' | 'auto_created';
	summary: string;
	branch: string;
	prUrl: string;
	createdAt: string;
};

export type StartResult =
	| (TaskSummary & { matched: 'key' | 'branch' | 'title' | 'already_working' | 'created' })
	| { needsChoice: true; message: string; candidates: (Pick<TaskSummary, 'key' | 'title' | 'status' | 'assignee' | 'url'> & { score: number })[] };

type Row = Record<string, any>;
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : v ? String(v) : null);

const VISIBLE = (user: User) => sql()`
	(NOT p.is_private OR ${user.role === 'admin'} OR p.lead_id = ${user.memberId}
	 OR EXISTS (SELECT 1 FROM project_members pm WHERE pm.project_id = p.id AND pm.member_id = ${user.memberId}))`;

const issueUrl = (origin: string, projectKey: string, key: string) => `${origin}/projects/${projectKey}?issue=${key}`;

function summarize(r: Row, origin: string): TaskSummary {
	return {
		id: r.id,
		key: r.key,
		title: r.title,
		status: r.status,
		project: r.project_key,
		assignee: r.assignee_name ?? null,
		branch: r.github_branch ?? '',
		agent: r.agent_state ? { name: r.agent_name, state: r.agent_state, note: r.agent_note, updatedAt: ts(r.agent_updated_at) } : null,
		pr: r.github_pr_number ? { number: Number(r.github_pr_number), state: r.github_pr_state, url: r.github_pr_url } : null,
		url: issueUrl(origin, r.project_key, r.key),
	};
}

type Fragment = PendingQuery<PgRow[]>;

async function visibleRows(user: User, where: Fragment, limit = 400): Promise<Row[]> {
	return sql()`
		SELECT i.*, p.key AS project_key, m.name AS assignee_name
		FROM issues i
		JOIN projects p ON p.id = i.project_id
		LEFT JOIN members m ON m.id = i.assignee_id
		WHERE NOT i.archived AND NOT p.archived AND ${VISIBLE(user)} AND ${where}
		ORDER BY i.updated_at DESC
		LIMIT ${limit}`;
}

async function cardByKey(caller: AgentCaller, key: string): Promise<Row> {
	const [r] = await visibleRows(caller.user, sql()`i.key = ${key.trim().toUpperCase()}`, 1);
	if (!r) throw new AgentTaskError(404, `No card ${key.trim().toUpperCase()} on the board you can see. Call nomi_find_tasks to look it up.`);
	return r;
}

export async function recordAgentEvent(e: {
	issueId: number;
	memberId: number | null;
	agentName: string;
	event: AgentEvent['event'];
	summary?: string;
	branch?: string;
	prUrl?: string;
}) {
	await sql()`
		INSERT INTO issue_agent_events (issue_id, member_id, agent_name, event, summary, branch, pr_url)
		VALUES (${e.issueId}, ${e.memberId}, ${e.agentName.slice(0, 60)}, ${e.event}, ${(e.summary ?? '').slice(0, 300)}, ${e.branch ?? ''}, ${e.prUrl ?? ''})`;
}

async function stampAgent(issueId: number, agentName: string, state: Issue['agentState'], note?: string) {
	await sql()`
		UPDATE issues SET
			agent_name = CASE WHEN ${state} = '' THEN agent_name ELSE ${agentName.slice(0, 60)} END,
			agent_state = ${state},
			agent_note = COALESCE(${note === undefined ? null : note.slice(0, 200)}, agent_note),
			agent_updated_at = now(),
			updated_at = now()
		WHERE id = ${issueId}`;
}

export async function findTasks(
	caller: AgentCaller,
	opts: { query?: string; projectKey?: string; status?: IssueStatus; mineOnly?: boolean; limit?: number },
): Promise<TaskSummary[]> {
	const db = sql();
	const q = opts.query?.trim();
	const conds = [
		opts.status ? db`i.status = ${opts.status}` : db`i.status <> 'done'`,
		opts.projectKey ? db`p.key = ${opts.projectKey.trim().toUpperCase()}` : db`TRUE`,
		opts.mineOnly ? db`i.assignee_id = ${caller.user.memberId}` : db`TRUE`,
		q ? db`(i.title ILIKE ${'%' + q + '%'} OR i.key = ${q.toUpperCase()} OR i.description ILIKE ${'%' + q + '%'})` : db`TRUE`,
	];
	const where = conds.reduce((a, c) => db`${a} AND ${c}`);
	const rows = await visibleRows(caller.user, where, Math.min(Math.max(opts.limit ?? 20, 1), 50));
	const order: Record<string, number> = { idea: 1, todo: 0, in_progress: 2, review: 3, blocked: 4, done: 5 };
	return rows.sort((a, b) => order[a.status] - order[b.status]).map((r) => summarize(r, caller.origin));
}

async function projectForNewCard(caller: AgentCaller, projectKey?: string): Promise<{ id: number; key: string }> {
	const key = (projectKey?.trim() || boardAutomation(await getSettings()).defaultProjectKey).toUpperCase();
	const [p] = await sql()`SELECT p.id, p.key FROM projects p WHERE p.key = ${key} AND NOT p.archived AND ${VISIBLE(caller.user)}`;
	if (!p) throw new AgentTaskError(404, `No project ${key} you can add cards to. Pass projectKey (for example KAN or GTM).`);
	return { id: p.id, key: p.key };
}

export async function startTask(
	caller: AgentCaller,
	input: { title: string; description?: string; projectKey?: string; issueKey?: string; branch?: string; createNew?: boolean; note?: string },
): Promise<StartResult> {
	const title = input.title?.trim() ?? '';
	if (!title && !input.issueKey) throw new AgentTaskError(400, 'Give the task a short title, or the issueKey of the card to pick up.');
	const memberId = caller.user.memberId;

	let projectId: number | null = null;
	if (input.projectKey) projectId = (await projectForNewCard(caller, input.projectKey)).id;

	const rows = await visibleRows(caller.user, sql()`TRUE`, 5000);
	const byId = new Map(rows.map((r) => [r.id as number, r]));
	const cards: MatchCard[] = rows.map((r) => ({ id: r.id, key: r.key, title: r.title, status: r.status, type: r.type, assigneeId: r.assignee_id ?? null, projectId: r.project_id }));
	const res = resolveTaskCard({ cards, callerMemberId: memberId, title, issueKey: input.issueKey, branch: input.branch, projectId, createNew: input.createNew });

	if (res.kind === 'missing') throw new AgentTaskError(404, `No card ${res.key} on the board you can see. Call nomi_find_tasks to look it up.`);
	if (res.kind === 'choose') {
		return {
			needsChoice: true,
			message: 'These open cards look like the same work. Call nomi_start_task again with the right issueKey, or with createNew: true if this is new work. Nothing was created.',
			candidates: res.candidates.map((c: MatchCandidate) => {
				const r = byId.get(c.id)!;
				return { key: c.key, title: c.title, status: c.status, assignee: r.assignee_name ?? null, url: issueUrl(caller.origin, r.project_key, c.key), score: c.score };
			}),
		};
	}

	if (res.kind === 'claim') {
		const r = byId.get(res.card.id)!;
		const already = r.assignee_id === memberId && r.agent_state === 'working' && r.status === 'in_progress';
		const branch = r.github_branch || input.branch?.trim() || suggestGitBranch(r.key, r.title, r.type);
		if (!already) {
			await updateIssue(
				r.id,
				{
					status: 'in_progress',
					...(r.assignee_id == null && memberId != null ? { assigneeId: memberId } : {}),
					...(r.github_branch ? {} : { githubBranch: branch }),
				},
				memberId,
			);
		}
		await stampAgent(r.id, caller.agentName, 'working', input.note);
		if (!already) {
			const how = res.reason === 'title' ? 'Picked up — matched by title' : res.reason === 'branch' ? 'Picked up — key in branch' : 'Picked up';
			await recordAgentEvent({ issueId: r.id, memberId, agentName: caller.agentName, event: 'started', summary: how, branch });
		}
		const [fresh] = await visibleRows(caller.user, sql()`i.id = ${r.id}`, 1);
		return { ...summarize(fresh, caller.origin), matched: already ? 'already_working' : res.reason };
	}

	const project = await projectForNewCard(caller, input.projectKey);
	const parsed = parseIssueCreate({
		projectId: project.id,
		title: title.slice(0, 260),
		description: input.description ?? '',
		status: 'in_progress',
		assigneeId: memberId,
		parentId: null,
		sprintId: null,
		startDate: null,
		dueDate: null,
		githubBranch: input.branch?.trim() ?? '',
	});
	if (!parsed.ok) throw new AgentTaskError(422, Object.values(parsed.errors).join(' '));
	const created = await createIssue(parsed.data, memberId);
	const branch = created.githubBranch || suggestGitBranch(created.key, created.title, created.type);
	if (!created.githubBranch) await sql()`UPDATE issues SET github_branch = ${branch} WHERE id = ${created.id}`;
	await stampAgent(created.id, caller.agentName, 'working', input.note);
	await recordAgentEvent({ issueId: created.id, memberId, agentName: caller.agentName, event: 'started', summary: 'Created this card', branch });
	const [fresh] = await visibleRows(caller.user, sql()`i.id = ${created.id}`, 1);
	return { ...summarize(fresh, caller.origin), matched: 'created' };
}

const AGENT_STATE_FOR: Partial<Record<IssueStatus, Issue['agentState']>> = { in_progress: 'working', review: 'review', blocked: 'blocked', done: '' };

export async function updateTask(
	caller: AgentCaller,
	input: { issueKey: string; status?: 'in_progress' | 'review' | 'blocked' | 'done'; note?: string; comment?: string },
): Promise<TaskSummary> {
	const r = await cardByKey(caller, input.issueKey);
	const memberId = caller.user.memberId;
	if (input.status && input.status !== r.status) await updateIssue(r.id, { status: input.status }, memberId);
	const state = input.status ? AGENT_STATE_FOR[input.status]! : (r.agent_state as Issue['agentState']) || 'working';
	await stampAgent(r.id, caller.agentName, state, input.note);
	if (input.comment?.trim()) await createIssueComment(r.id, input.comment.trim().slice(0, 10000), memberId);
	const event = input.status === 'blocked' ? 'blocked' : input.status === 'done' ? 'completed' : 'updated';
	await recordAgentEvent({ issueId: r.id, memberId, agentName: caller.agentName, event, summary: input.note ?? input.comment ?? (input.status ? `Moved to ${input.status.replace('_', ' ')}` : '') });
	const [fresh] = await visibleRows(caller.user, sql()`i.id = ${r.id}`, 1);
	return summarize(fresh, caller.origin);
}

async function teammate(caller: AgentCaller, who: string): Promise<{ id: number; name: string }> {
	const q = who.trim().toLowerCase();
	if (!q) throw new AgentTaskError(400, 'assignee is required: a teammate’s name or email, or "me".');
	const members: { id: number; name: string; email: string | null }[] = await sql()`SELECT id, name, email FROM members WHERE active ORDER BY name`;
	if (q === 'me') {
		const self = members.find((m) => m.id === caller.user.memberId);
		if (!self) throw new AgentTaskError(403, 'This account has no team member profile to assign to.');
		return self;
	}
	const exact = members.filter((m) => m.name.toLowerCase() === q || m.email?.toLowerCase() === q);
	const hits = exact.length ? exact : members.filter((m) => m.name.toLowerCase().startsWith(q));
	if (hits.length === 1) return hits[0];
	if (hits.length > 1) throw new AgentTaskError(409, `"${who.trim()}" could be ${hits.map((m) => m.name).join(' or ')}. Use the full name or email.`);
	throw new AgentTaskError(404, `No active teammate "${who.trim()}". Teammates: ${members.map((m) => m.name).join(', ')}.`);
}

export async function assignTask(caller: AgentCaller, input: { issueKey: string; assignee: string; status?: IssueStatus; note?: string }): Promise<TaskSummary> {
	const r = await cardByKey(caller, input.issueKey);
	const member = await teammate(caller, input.assignee);
	const memberId = caller.user.memberId;
	const status = input.status && input.status !== r.status ? input.status : undefined;
	await updateIssue(r.id, { assigneeId: member.id, ...(status ? { status } : {}) }, memberId);
	const handedOff = member.id !== memberId;
	const idle = input.status === 'todo' || input.status === 'idea';
	const state = handedOff || idle ? '' : input.status ? (AGENT_STATE_FOR[input.status] ?? '') : (r.agent_state as Issue['agentState']);
	const summary = input.note?.trim() || `Assigned to ${member.name}${status ? `, moved to ${status.replace('_', ' ')}` : ''}`;
	await stampAgent(r.id, caller.agentName, state, summary);
	await recordAgentEvent({ issueId: r.id, memberId, agentName: caller.agentName, event: 'updated', summary });
	const [fresh] = await visibleRows(caller.user, sql()`i.id = ${r.id}`, 1);
	return summarize(fresh, caller.origin);
}

export async function linkPr(
	caller: AgentCaller,
	input: { issueKey: string; prUrl: string; prNumber?: number; branch?: string; prState?: 'draft' | 'open' | 'merged'; prTitle?: string },
): Promise<TaskSummary> {
	if (!/^https:\/\/github\.com\/[^/]+\/[^/]+\/pull\/\d+/.test(input.prUrl ?? '')) {
		throw new AgentTaskError(400, 'prUrl must be a GitHub pull request URL, like https://github.com/owner/repo/pull/123.');
	}
	const r = await cardByKey(caller, input.issueKey);
	const number = input.prNumber ?? prNumberFromUrl(input.prUrl)!;
	const state = input.prState ?? 'open';
	const next = nextStatusForPr(r.status, state, true);
	const memberId = caller.user.memberId;
	await sql()`
		UPDATE issues SET
			github_pr_url = ${input.prUrl},
			github_pr_number = ${number},
			github_pr_state = ${state},
			github_pr_title = COALESCE(${input.prTitle?.slice(0, 220) ?? null}, github_pr_title),
			github_branch = COALESCE(${input.branch?.trim() || null}, github_branch),
			updated_at = now()
		WHERE id = ${r.id}`;
	if (next !== r.status) await updateIssue(r.id, { status: next }, memberId);
	await stampAgent(r.id, caller.agentName, state === 'merged' ? '' : state === 'draft' ? 'working' : 'review');
	await recordAgentEvent({ issueId: r.id, memberId, agentName: caller.agentName, event: 'pr_linked', summary: `PR #${number} (${state})`, branch: input.branch ?? r.github_branch, prUrl: input.prUrl });
	const [fresh] = await visibleRows(caller.user, sql()`i.id = ${r.id}`, 1);
	return summarize(fresh, caller.origin);
}

export async function completeTask(caller: AgentCaller, input: { issueKey: string; summary?: string }): Promise<TaskSummary> {
	const r = await cardByKey(caller, input.issueKey);
	const memberId = caller.user.memberId;
	if (r.status !== 'done') await updateIssue(r.id, { status: 'done' }, memberId);
	await stampAgent(r.id, caller.agentName, '', input.summary ?? '');
	if (input.summary?.trim()) await createIssueComment(r.id, input.summary.trim().slice(0, 10000), memberId);
	await recordAgentEvent({ issueId: r.id, memberId, agentName: caller.agentName, event: 'completed', summary: input.summary ?? 'Done' });
	const [fresh] = await visibleRows(caller.user, sql()`i.id = ${r.id}`, 1);
	return summarize(fresh, caller.origin);
}

export async function activeBoard(caller: AgentCaller): Promise<TaskSummary[]> {
	const rows = await visibleRows(
		caller.user,
		sql()`(i.status IN ('in_progress', 'review') OR (i.agent_state <> '' AND i.agent_updated_at > now() - interval '2 hours'))`,
		100,
	);
	return rows.map((r) => summarize(r, caller.origin));
}

export async function listAgentEvents(issueId: number, limit = 30): Promise<AgentEvent[]> {
	const rows = await sql()`
		SELECT e.*, m.name AS member_name FROM issue_agent_events e
		LEFT JOIN members m ON m.id = e.member_id
		WHERE e.issue_id = ${issueId}
		ORDER BY e.created_at DESC, e.id DESC
		LIMIT ${limit}`;
	return rows.map((r) => ({
		id: Number(r.id),
		issueId: r.issue_id,
		memberId: r.member_id ?? null,
		memberName: r.member_name ?? null,
		agentName: r.agent_name,
		event: r.event,
		summary: r.summary,
		branch: r.branch,
		prUrl: r.pr_url,
		createdAt: ts(r.created_at)!,
	}));
}
