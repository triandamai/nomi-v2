import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';
import { createHmac } from 'node:crypto';
import { syncPullRequestToIssues, verifyGitHubWebhookSignature } from './github-pr-sync';
import { decryptToken, encryptToken } from './google-drive';
import {
	bulkUpdateIssues,
	createIssue,
	createIssueComment,
	createProject,
	createProjectFile,
	createSprint,
	createTeam,
	deleteProjectFile,
	importJiraCsvToProject,
	loadProjectsWorkspace,
	markAllNotificationsRead,
	toggleCommentReaction,
	updateIssue,
	updateTeam,
} from './projects-repo';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;

describe.skipIf(!DB_URL)('projects & drive Postgres integration', () => {
	let prevUrl: string | undefined;
	let marioId = 0;
	let trianId = 0;
	let userId = 0;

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
		const [existingUser] = await db`SELECT id FROM users WHERE member_id = ${marioId}`;
		if (existingUser) {
			userId = existingUser.id;
		} else {
			const [u] = await db`
				INSERT INTO users (email, name, password_hash, role, member_id)
				VALUES ('mario-pm-test@nomi.build', 'Mario', 'hash', 'admin', ${marioId})
				ON CONFLICT (email) DO UPDATE SET name = EXCLUDED.name
				RETURNING id`;
			userId = u.id;
		}
	});

	afterAll(async () => {
		await closeDb();
		process.env.DATABASE_URL = prevUrl;
	});

	it('seeds KAN (51 issues with hierarchy) and GTM idempotently', async () => {
		const pm = await loadProjectsWorkspace(userId, marioId, true);
		const kan = pm.projects.find((p) => p.key === 'KAN');
		const gtm = pm.projects.find((p) => p.key === 'GTM');
		expect(kan?.name).toBe('Nomi Build');
		expect(gtm?.name).toBe('Launch Plan');

		const kanIssues = pm.issues.filter((i) => i.projectId === kan!.id);
		expect(kanIssues).toHaveLength(51);
		const kan11 = kanIssues.find((i) => i.key === 'KAN-11');
		const kan39 = kanIssues.find((i) => i.key === 'KAN-39');
		const kan4 = kanIssues.find((i) => i.key === 'KAN-4');
		expect(kan11?.parentId).toBe(kan4?.id);
		expect(kan39?.parentId).toBe(kan11?.id);
	});

	it('allocates sequential keys, fires @mention notifications, toggles reactions, and manages Drive links', async () => {
		const pm0 = await loadProjectsWorkspace(userId, marioId, true);
		const kan = pm0.projects.find((p) => p.key === 'KAN')!;

		const sprint = await createSprint(kan.id, {
			name: 'Sprint 1 · Waitlist',
			goal: 'Ship waitlist landing page',
			status: 'active',
			startDate: '2026-12-07',
			endDate: '2026-12-21',
		});

		const created = await createIssue(
			{
				projectId: kan.id,
				type: 'task',
				parentId: null,
				sprintId: sprint.id,
				title: 'Verify waitlist email delivery',
				description: 'Ensure welcome email reaches inbox.',
				status: 'todo',
				priority: 'high',
				assigneeId: trianId,
				startDate: '2026-12-08',
				dueDate: '2026-12-12',
				estimate: '1d',
				recur: '',
				labels: ['SWE'],
				githubBranch: 'feat/waitlist',
				githubPrUrl: '',
				wikiSlug: '',
				releaseTag: '',
			},
			marioId,
		);
		expect(created.key).toBe('KAN-60');

		const comment = await createIssueComment(created.id, 'Hey @Trian can we double check SPF records?', marioId);
		const reacted = await toggleCommentReaction(comment.id, '👍', marioId);
		expect(reacted?.reactions['👍']).toEqual([marioId]);

		const trianPm = await loadProjectsWorkspace(userId, trianId, false);
		expect(trianPm.notifications.some((n) => n.issueId === created.id && n.kind === 'mention')).toBe(true);
		await markAllNotificationsRead(trianId);

		const file = await createProjectFile({
			projectId: kan.id,
			issueId: created.id,
			title: 'Waitlist Copy Deck',
			url: 'https://docs.google.com/presentation/d/1AbCdEfGhIjKlMnOpQrSt/edit',
			addedBy: marioId,
		});
		expect(file.fileKind).toBe('gslide');
		expect(file.driveFileId).toBe('1AbCdEfGhIjKlMnOpQrSt');
		await deleteProjectFile(file.id);

		await updateIssue(created.id, { status: 'done' }, marioId);
		const bulkCount = await bulkUpdateIssues({ ids: [created.id], priority: 'urgent' }, marioId);
		expect(bulkCount).toBe(1);
	});

	it('creates a new project, imports Jira CSV without duplicates, and encrypts OAuth tokens', async () => {
		const mob = await createProject(
			{
				key: 'MOB',
				name: 'Mobile App',
				description: 'Android & iOS companion',
				icon: 'smartphone',
				color: 'blue',
				status: 'planning',
				teamId: null,
				leadId: marioId,
				startDate: null,
				dueDate: '2027-02-01',
				isPrivate: false,
			},
			marioId,
		);
		const csv = `Summary,Issue key,Issue Type,Status,Project key,Priority,Parent key
Mobile Onboarding,MOB-1,Epic,Idea,MOB,High,
Build Login Screen,MOB-2,Task,To Do,MOB,Medium,MOB-1`;
		const first = await importJiraCsvToProject(mob.id, csv, marioId);
		expect(first).toEqual({ imported: 2, skipped: 0 });
		const second = await importJiraCsvToProject(mob.id, csv, marioId);
		expect(second).toEqual({ imported: 0, skipped: 2 });

		const enc = encryptToken('ya29.test-refresh-token');
		expect(enc).not.toContain('ya29');
		expect(decryptToken(enc)).toBe('ya29.test-refresh-token');
	});

	it('seeds & manages Teams and auto-syncs GitHub PRs to matching KAN issues', async () => {
		const pm0 = await loadProjectsWorkspace(userId, marioId, true);
		expect(pm0.teams.map((t) => t.slug)).toEqual(expect.arrayContaining(['design', 'engineering', 'marketing', 'product']));

		const growth = await createTeam({ name: 'Growth', slug: 'growth', description: 'Growth experiments', icon: 'sparkles', memberIds: [marioId] }, marioId);
		const updatedGrowth = await updateTeam(growth.id, { memberIds: [marioId, trianId] });
		expect(updatedGrowth?.memberIds).toEqual(expect.arrayContaining([marioId, trianId]));

		const body = JSON.stringify({ action: 'opened' });
		const sig = 'sha256=' + createHmac('sha256', 'top-secret').update(body).digest('hex');
		expect(verifyGitHubWebhookSignature(body, sig, 'top-secret')).toBe(true);
		expect(verifyGitHubWebhookSignature(body, 'sha256=bad', 'top-secret')).toBe(false);

		const openSync = await syncPullRequestToIssues({
			number: 481,
			title: 'feat(sora): prune skill library [KAN-44]',
			body: 'Closes KAN-44',
			htmlUrl: 'https://github.com/triandamai/nomi-v2/pull/481',
			branch: 'feat/kan-44-prune-skills',
			base: 'staging/0.1.40',
			author: 'marioprasetyo',
			state: 'open',
		});
		expect(openSync.matchedKeys).toContain('KAN-44');
		expect(openSync.updatedCount).toBe(1);

		const afterOpen = (await loadProjectsWorkspace(userId, marioId, true)).issues.find((i) => i.key === 'KAN-44')!;
		expect(afterOpen.githubPrNumber).toBe(481);
		expect(afterOpen.githubPrState).toBe('open');
		expect(afterOpen.status).toBe('review');

		await syncPullRequestToIssues({
			number: 481,
			title: 'feat(sora): prune skill library [KAN-44]',
			body: 'Closes KAN-44',
			htmlUrl: 'https://github.com/triandamai/nomi-v2/pull/481',
			branch: 'feat/kan-44-prune-skills',
			base: 'staging/0.1.40',
			author: 'marioprasetyo',
			state: 'merged',
		});
		const afterMerge = (await loadProjectsWorkspace(userId, marioId, true)).issues.find((i) => i.key === 'KAN-44')!;
		expect(afterMerge.githubPrState).toBe('merged');
		expect(afterMerge.status).toBe('done');
	});
});
