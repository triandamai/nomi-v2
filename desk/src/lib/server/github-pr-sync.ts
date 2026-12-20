import { createHmac, timingSafeEqual } from 'node:crypto';
import { boardAutomation } from '$lib/domain/agent-work';
import { extractIssueKeys, isClosingReference } from '$lib/domain/projects';
import { resolveTaskCard } from '$lib/domain/task-match';
import type { IssueStatus } from '$lib/domain/types';
import { createMessage } from './chat-repo';
import { sql } from './db';
import { formatRateLimitMessage, isRateLimitResponse, parseRateLimitReset } from './github';
import { createIssue } from './projects-repo';
import { parseIssueCreate } from './projects-validate';
import { getSettings, log } from './repo';

export type PullRequestSnapshot = {
	number: number;
	title: string;
	body: string;
	htmlUrl: string;
	branch: string;
	base: string;
	author: string;
	state: 'draft' | 'open' | 'merged' | 'closed';
};

export function verifyGitHubWebhookSignature(rawBody: string, signatureHeader: string | null, secret: string): boolean {
	if (!signatureHeader || !secret) return false;
	const expected = 'sha256=' + createHmac('sha256', secret).update(rawBody).digest('hex');
	const a = Buffer.from(signatureHeader);
	const b = Buffer.from(expected);
	if (a.length !== b.length) return false;
	return timingSafeEqual(a, b);
}

export function normalizePrSnapshot(pr: Record<string, any>): PullRequestSnapshot | null {
	const num = Number(pr?.number);
	const htmlUrl = typeof pr?.html_url === 'string' ? pr.html_url : '';
	if (!num || !htmlUrl) return null;
	const merged = Boolean(pr.merged || pr.merged_at);
	const draft = Boolean(pr.draft);
	const rawState = String(pr.state ?? 'open').toLowerCase();
	const state: PullRequestSnapshot['state'] = merged ? 'merged' : rawState === 'closed' ? 'closed' : draft ? 'draft' : 'open';
	return {
		number: num,
		title: String(pr.title ?? ''),
		body: String(pr.body ?? ''),
		htmlUrl,
		branch: String(pr.head?.ref ?? ''),
		base: String(pr.base?.ref ?? ''),
		author: String(pr.user?.login ?? ''),
		state,
	};
}

export function nextStatusForPr(current: IssueStatus, prState: PullRequestSnapshot['state'], closesIssue: boolean): IssueStatus {
	if (prState === 'merged') return 'done';
	if (prState === 'open') {
		if (current === 'idea' || current === 'todo' || current === 'in_progress') return 'review';
	}
	if (prState === 'draft') {
		if (current === 'idea' || current === 'todo') return 'in_progress';
	}
	if (prState === 'closed' && closesIssue) return current;
	return current;
}

export async function syncPullRequestToIssues(pr: PullRequestSnapshot): Promise<{ matchedKeys: string[]; updatedCount: number }> {
	const keys = extractIssueKeys(`${pr.branch} ${pr.title} ${pr.body}`);
	const db = sql();
	const rows = await db`
		SELECT i.id, i.key, i.title, i.status, i.assignee_id, i.github_pr_number, i.github_pr_state, i.agent_name, i.agent_state, p.key AS project_key
		FROM issues i
		JOIN projects p ON p.id = i.project_id
		WHERE (i.key = ANY(${keys}) OR i.github_pr_url = ${pr.htmlUrl}) AND NOT i.archived`;
	if (!rows.length) return { matchedKeys: [], updatedCount: 0 };

	let updatedCount = 0;
	const matchedKeys: string[] = [];
	const newlyDone: string[] = [];

	for (const r of rows) {
		const key = r.key as string;
		matchedKeys.push(key);
		const closes = isClosingReference(`${pr.title} ${pr.body}`, key) || pr.branch.toLowerCase().includes(key.toLowerCase());
		const nextStatus = nextStatusForPr(r.status as IssueStatus, pr.state, closes);
		const statusChanged = nextStatus !== r.status;
		const prChanged = r.github_pr_number !== pr.number || r.github_pr_state !== pr.state;
		if (!statusChanged && !prChanged) continue;
		const agentState = pr.state === 'merged' ? '' : pr.state === 'open' && r.agent_state === 'working' ? 'review' : r.agent_state;

		await db`
			UPDATE issues
			SET
				github_branch = ${pr.branch || ''},
				github_pr_url = ${pr.htmlUrl},
				github_pr_number = ${pr.number},
				github_pr_state = ${pr.state},
				github_pr_title = ${pr.title.slice(0, 220)},
				status = ${nextStatus},
				completed_at = CASE WHEN ${nextStatus} = 'done' THEN COALESCE(completed_at, now()) ELSE completed_at END,
				agent_state = ${agentState},
				agent_updated_at = CASE WHEN ${agentState} <> ${r.agent_state} THEN now() ELSE agent_updated_at END,
				updated_at = now()
			WHERE id = ${r.id}`;

		updatedCount++;
		if (statusChanged && nextStatus === 'done') newlyDone.push(key);
		const href = `/projects/${r.project_key}?issue=${key}`;
		const summary =
			pr.state === 'merged'
				? `PR #${pr.number} merged → ${key} marked Done`
				: `Linked GitHub PR #${pr.number} (${pr.state}) to ${key}`;
		await log(null, summary, href);
		if (r.agent_name && (pr.state === 'merged' || prChanged)) {
			await db`
				INSERT INTO issue_agent_events (issue_id, member_id, agent_name, event, summary, branch, pr_url)
				VALUES (${r.id}, ${r.assignee_id}, ${r.agent_name}, ${pr.state === 'merged' ? 'completed' : 'pr_linked'},
					${pr.state === 'merged' ? `PR #${pr.number} merged` : `PR #${pr.number} (${pr.state})`}, ${pr.branch}, ${pr.htmlUrl})`;
		}

		if (r.assignee_id && (pr.state === 'merged' || statusChanged)) {
			await db`
				INSERT INTO notifications (recipient_id, actor_id, kind, issue_id, title, body, href)
				VALUES (${r.assignee_id}, NULL, 'status', ${r.id}, ${summary}, ${pr.title.slice(0, 300)}, ${href})`;
		}
	}

	if (newlyDone.length && pr.state === 'merged') await postShipLog(pr, newlyDone);
	return { matchedKeys, updatedCount };
}

async function postShipLog(pr: PullRequestSnapshot, keys: string[]) {
	if (!boardAutomation(await getSettings()).postShipLogOnMerge) return;
	const [ch] = await sql()`SELECT id FROM chat_channels WHERE slug = 'ship-log' AND archived_at IS NULL`;
	if (!ch) return;
	await createMessage(ch.id, null, {
		body: `Merged [#${pr.number} ${pr.title}](${pr.htmlUrl}) → ${keys.join(', ')} Done`,
		botName: 'Nomi',
	});
}

export function memberForGitHubLogin(login: string, members: { id: number; name: string }[]): number | null {
	const l = login.toLowerCase();
	if (!l) return null;
	const hits = members.filter((m) => {
		const first = m.name.trim().split(/\s+/)[0]?.toLowerCase() ?? '';
		return first.length >= 3 && l.includes(first);
	});
	return hits.length === 1 ? hits[0].id : null;
}

export type UntrackedOutcome = { action: 'skipped' | 'linked' | 'created' | 'ambiguous'; key?: string; candidates?: string[] };

export async function trackUntrackedPr(pr: PullRequestSnapshot): Promise<UntrackedOutcome> {
	const auto = boardAutomation(await getSettings());
	if (!auto.autoCreateUntrackedPr) return { action: 'skipped' };
	if (!/^(staging|release)\//.test(pr.base) || pr.state === 'closed') return { action: 'skipped' };

	const db = sql();
	const members = (await db`SELECT id, name FROM members WHERE active`).map((m) => ({ id: m.id as number, name: m.name as string }));
	const authorId = memberForGitHubLogin(pr.author, members);
	const cards = (await db`SELECT i.id, i.key, i.title, i.status, i.type, i.assignee_id, i.project_id FROM issues i JOIN projects p ON p.id = i.project_id WHERE NOT i.archived AND NOT p.archived`).map((r) => ({
		id: r.id as number,
		key: r.key as string,
		title: r.title as string,
		status: r.status as IssueStatus,
		type: r.type,
		assigneeId: (r.assignee_id as number | null) ?? null,
		projectId: r.project_id as number,
	}));
	const res = resolveTaskCard({ cards, callerMemberId: authorId, title: pr.title, branch: pr.branch });

	if (res.kind === 'choose') {
		const candidates = res.candidates.map((c) => c.key);
		await log(null, `PR #${pr.number} "${pr.title.slice(0, 80)}" could be ${candidates.join(' or ')} — put the key in the PR to link it`, pr.htmlUrl);
		return { action: 'ambiguous', candidates };
	}

	if (res.kind === 'claim') {
		await db`UPDATE issues SET github_pr_url = ${pr.htmlUrl}, github_pr_number = NULL WHERE id = ${res.card.id}`;
		await syncPullRequestToIssues(pr);
		await db`
			INSERT INTO issue_agent_events (issue_id, member_id, agent_name, event, summary, branch, pr_url)
			VALUES (${res.card.id}, ${authorId}, 'GitHub', 'pr_linked', ${`PR #${pr.number} matched by title`}, ${pr.branch}, ${pr.htmlUrl})`;
		return { action: 'linked', key: res.card.key };
	}

	const [proj] = await db`SELECT id FROM projects WHERE key = ${auto.defaultProjectKey} AND NOT archived`;
	if (!proj) return { action: 'skipped' };
	const parsed = parseIssueCreate({
		projectId: proj.id,
		title: pr.title.slice(0, 260) || `PR #${pr.number}`,
		description: `Created from ${pr.htmlUrl}, which named no card.`,
		status: 'in_progress',
		assigneeId: authorId,
		parentId: null,
		sprintId: null,
		startDate: null,
		dueDate: null,
		githubBranch: pr.branch,
	});
	if (!parsed.ok) return { action: 'skipped' };
	const created = await createIssue(parsed.data, null);
	await db`UPDATE issues SET github_pr_url = ${pr.htmlUrl} WHERE id = ${created.id}`;
	await db`
		INSERT INTO issue_agent_events (issue_id, member_id, agent_name, event, summary, branch, pr_url)
		VALUES (${created.id}, ${authorId}, 'GitHub', 'auto_created', ${`Created from PR #${pr.number}, which named no card`}, ${pr.branch}, ${pr.htmlUrl})`;
	await syncPullRequestToIssues(pr);
	return { action: 'created', key: created.key };
}

export async function syncRecentGitHubPrs(): Promise<{ scanned: number; matched: number; updated: number; repo: string }> {
	const token = process.env.DESK_GITHUB_TOKEN?.trim();
	const repo = process.env.DESK_GITHUB_REPO?.trim() || 'triandamai/nomi-v2';
	if (!token) {
		throw new Error('DESK_GITHUB_TOKEN is not configured on this server.');
	}
	const res = await fetch(`https://api.github.com/repos/${repo}/pulls?state=all&sort=updated&direction=desc&per_page=50`, {
		headers: {
			authorization: `Bearer ${token}`,
			accept: 'application/vnd.github+json',
			'x-github-api-version': '2022-11-28',
			'user-agent': 'nomi-portal',
		},
	});
	if (!res.ok) {
		const err = (await res.json().catch(() => ({}))) as { message?: string };
		if (isRateLimitResponse(res, err.message)) {
			throw new Error(formatRateLimitMessage(parseRateLimitReset(res)));
		}
		throw new Error(err.message || `GitHub API returned ${res.status}`);
	}
	const list = (await res.json()) as Record<string, any>[];
	let matched = 0;
	let updated = 0;
	for (const raw of list) {
		const snap = normalizePrSnapshot(raw);
		if (!snap) continue;
		const r = await syncPullRequestToIssues(snap);
		matched += r.matchedKeys.length;
		updated += r.updatedCount;
	}
	return { scanned: list.length, matched, updated, repo };
}
