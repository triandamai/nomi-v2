import { createHmac, timingSafeEqual } from 'node:crypto';
import { extractIssueKeys, isClosingReference } from '$lib/domain/projects';
import type { IssueStatus } from '$lib/domain/types';
import { sql } from './db';
import { log } from './repo';

export type PullRequestSnapshot = {
	number: number;
	title: string;
	body: string;
	htmlUrl: string;
	branch: string;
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
	if (!keys.length) return { matchedKeys: [], updatedCount: 0 };

	const db = sql();
	const rows = await db`
		SELECT i.id, i.key, i.title, i.status, i.assignee_id, i.github_pr_number, i.github_pr_state, p.key AS project_key
		FROM issues i
		JOIN projects p ON p.id = i.project_id
		WHERE i.key = ANY(${keys}) AND NOT i.archived`;

	let updatedCount = 0;
	const matchedKeys: string[] = [];

	for (const r of rows) {
		const key = r.key as string;
		matchedKeys.push(key);
		const closes = isClosingReference(`${pr.title} ${pr.body}`, key) || pr.branch.toLowerCase().includes(key.toLowerCase());
		const nextStatus = nextStatusForPr(r.status as IssueStatus, pr.state, closes);
		const statusChanged = nextStatus !== r.status;
		const prChanged = r.github_pr_number !== pr.number || r.github_pr_state !== pr.state;
		if (!statusChanged && !prChanged) continue;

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
				updated_at = now()
			WHERE id = ${r.id}`;

		updatedCount++;
		const href = `/projects/${r.project_key}?issue=${key}`;
		const summary =
			pr.state === 'merged'
				? `PR #${pr.number} merged → ${key} marked Done`
				: `Linked GitHub PR #${pr.number} (${pr.state}) to ${key}`;
		await log(null, summary, href);

		if (r.assignee_id && (pr.state === 'merged' || statusChanged)) {
			await db`
				INSERT INTO notifications (recipient_id, actor_id, kind, issue_id, title, body, href)
				VALUES (${r.assignee_id}, NULL, 'status', ${r.id}, ${summary}, ${pr.title.slice(0, 300)}, ${href})`;
		}
	}

	return { matchedKeys, updatedCount };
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
