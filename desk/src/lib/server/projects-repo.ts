import { detectFileKind, extractDriveFileId, extractMentions, parseJiraCsv, slugifyTeam } from '$lib/domain/projects';
import type {
	FileKind,
	GoogleConnectionInfo,
	Issue,
	IssueComment,
	IssueFilters,
	Member,
	NotificationItem,
	Project,
	ProjectFile,
	ProjectMilestone,
	ProjectSprint,
	SavedView,
	Team,
} from '$lib/domain/types';
import { sql } from './db';
import { getGoogleConnectionInfo } from './google-drive';
import { log } from './repo';
import type {
	IssueBulkInput,
	IssueCreateInput,
	IssuePatchInput,
	MilestoneInput,
	ProjectCreateInput,
	ProjectPatchInput,
	SavedViewInput,
	SprintInput,
	TeamCreateInput,
	TeamPatchInput,
} from './projects-validate';

type Row = Record<string, any>;
const d = (v: unknown) =>
	v instanceof Date
		? `${v.getFullYear()}-${String(v.getMonth() + 1).padStart(2, '0')}-${String(v.getDate()).padStart(2, '0')}`
		: ((v as string | null) ?? null);
const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : (v as string));

const mapTeam = (r: Row): Team => ({
	id: r.id,
	slug: r.slug,
	name: r.name,
	description: r.description ?? '',
	icon: r.icon ?? 'users',
	memberIds: (r.member_ids as number[] | null) ?? [],
	position: r.position ?? 0,
	createdAt: ts(r.created_at),
});

const mapProject = (r: Row): Project => ({
	id: r.id,
	key: r.key,
	name: r.name,
	description: r.description ?? '',
	icon: r.icon ?? 'folder-kanban',
	color: r.color ?? 'mint',
	status: r.status,
	teamId: r.team_id ?? null,
	leadId: r.lead_id ?? null,
	startDate: d(r.start_date),
	dueDate: d(r.due_date),
	nextIssueNumber: r.next_issue_number ?? 1,
	isPrivate: Boolean(r.is_private),
	favoritedBy: (r.favorited_by as number[] | null) ?? [],
	memberIds: (r.member_ids as number[] | null) ?? [],
	archived: Boolean(r.archived),
	position: r.position ?? 0,
	createdAt: ts(r.created_at),
	updatedAt: ts(r.updated_at),
});

const mapMilestone = (r: Row): ProjectMilestone => ({
	id: r.id,
	projectId: r.project_id,
	name: r.name,
	dueDate: d(r.due_date)!,
	status: r.status,
	position: r.position ?? 0,
});

const mapSprint = (r: Row): ProjectSprint => ({
	id: r.id,
	projectId: r.project_id,
	name: r.name,
	goal: r.goal ?? '',
	status: r.status,
	startDate: d(r.start_date),
	endDate: d(r.end_date),
	position: r.position ?? 0,
	createdAt: ts(r.created_at),
});

const mapIssue = (r: Row): Issue => ({
	id: r.id,
	projectId: r.project_id,
	number: r.number,
	key: r.key,
	type: r.type,
	parentId: r.parent_id ?? null,
	sprintId: r.sprint_id ?? null,
	title: r.title,
	description: r.description ?? '',
	status: r.status,
	priority: r.priority,
	assigneeId: r.assignee_id ?? null,
	reporterId: r.reporter_id ?? null,
	startDate: d(r.start_date),
	dueDate: d(r.due_date),
	estimate: r.estimate ?? '',
	recur: r.recur ?? '',
	labels: (r.labels as string[] | null) ?? [],
	githubBranch: r.github_branch ?? '',
	githubPrUrl: r.github_pr_url ?? '',
	githubPrNumber: r.github_pr_number != null ? Number(r.github_pr_number) : null,
	githubPrState: (r.github_pr_state as Issue['githubPrState']) ?? '',
	githubPrTitle: r.github_pr_title ?? '',
	agentName: r.agent_name ?? '',
	agentState: (r.agent_state as Issue['agentState']) ?? '',
	agentNote: r.agent_note ?? '',
	agentUpdatedAt: r.agent_updated_at ? ts(r.agent_updated_at) : null,
	wikiSlug: r.wiki_slug ?? '',
	releaseTag: r.release_tag ?? '',
	favoritedBy: (r.favorited_by as number[] | null) ?? [],
	blockedByIds: (r.blocked_by_ids as number[] | null) ?? [],
	commentCount: Number(r.comment_count ?? 0),
	fileCount: Number(r.file_count ?? 0),
	archived: Boolean(r.archived),
	position: r.position ?? 0,
	createdAt: ts(r.created_at),
	updatedAt: ts(r.updated_at),
	completedAt: r.completed_at ? ts(r.completed_at) : null,
});

const mapComment = (r: Row): IssueComment => ({
	id: r.id,
	issueId: r.issue_id,
	authorId: r.author_id ?? null,
	body: r.body,
	reactions: (r.reactions as Record<string, number[]>) ?? {},
	createdAt: ts(r.created_at),
	updatedAt: ts(r.updated_at),
});

const mapFile = (r: Row): ProjectFile => ({
	id: r.id,
	projectId: r.project_id,
	issueId: r.issue_id ?? null,
	title: r.title,
	url: r.url,
	mimeType: r.mime_type ?? '',
	fileKind: r.file_kind,
	sizeBytes: r.size_bytes != null ? Number(r.size_bytes) : null,
	driveFileId: r.drive_file_id ?? null,
	driveOwnerUserId: r.drive_owner_user_id ?? null,
	managedByPortal: Boolean(r.managed_by_portal),
	addedBy: r.added_by ?? null,
	createdAt: ts(r.created_at),
});

const mapView = (r: Row): SavedView => ({
	id: r.id,
	projectId: r.project_id ?? null,
	name: r.name,
	viewType: r.view_type,
	filters: (r.filters as IssueFilters) ?? {},
	groupBy: r.group_by ?? 'status',
	sortBy: r.sort_by ?? 'manual',
	createdBy: r.created_by ?? null,
	isShared: Boolean(r.is_shared),
	createdAt: ts(r.created_at),
});

const mapNotification = (r: Row): NotificationItem => ({
	id: Number(r.id),
	recipientId: r.recipient_id,
	actorId: r.actor_id ?? null,
	kind: r.kind,
	issueId: r.issue_id ?? null,
	channelId: r.channel_id ? Number(r.channel_id) : null,
	messageId: r.message_id ? Number(r.message_id) : null,
	title: r.title,
	body: r.body ?? '',
	href: r.href ?? '',
	readAt: r.read_at ? ts(r.read_at) : null,
	createdAt: ts(r.created_at),
});

export type ProjectsWorkspace = {
	teams: Team[];
	projects: Project[];
	milestones: ProjectMilestone[];
	sprints: ProjectSprint[];
	issues: Issue[];
	files: ProjectFile[];
	views: SavedView[];
	notifications: NotificationItem[];
	google: GoogleConnectionInfo;
	githubSyncConfigured: boolean;
};

export async function loadProjectsWorkspace(userId: number, memberId: number | null, isAdmin = false): Promise<ProjectsWorkspace> {
	const db = sql();
	const [teamRows, projRows, msRows, sprintRows, issueRows, fileRows, viewRows, notifRows, google] = await Promise.all([
		db`
			SELECT t.*,
				COALESCE(array_agg(tm.member_id ORDER BY tm.member_id) FILTER (WHERE tm.member_id IS NOT NULL), '{}') AS member_ids
			FROM teams t
			LEFT JOIN team_members tm ON tm.team_id = t.id
			GROUP BY t.id
			ORDER BY t.position, t.id`,
		db`
			SELECT p.*,
				COALESCE(array_agg(pm.member_id) FILTER (WHERE pm.member_id IS NOT NULL), '{}') AS member_ids
			FROM projects p
			LEFT JOIN project_members pm ON pm.project_id = p.id
			GROUP BY p.id
			ORDER BY p.position, p.id`,
		db`SELECT * FROM project_milestones ORDER BY due_date, position, id`,
		db`SELECT * FROM project_sprints ORDER BY position, id`,
		db`
			SELECT i.*,
				COALESCE((SELECT array_agg(d.blocked_by_id ORDER BY d.blocked_by_id) FROM issue_dependencies d WHERE d.issue_id = i.id), '{}') AS blocked_by_ids,
				(SELECT count(*)::int FROM issue_comments c WHERE c.issue_id = i.id) AS comment_count,
				(SELECT count(*)::int FROM project_files f WHERE f.issue_id = i.id) AS file_count
			FROM issues i
			ORDER BY i.position, i.number, i.id`,
		db`SELECT * FROM project_files ORDER BY created_at DESC, id DESC`,
		db`SELECT * FROM saved_views ORDER BY id`,
		memberId
			? db`SELECT * FROM notifications WHERE recipient_id = ${memberId} ORDER BY created_at DESC LIMIT 80`
			: Promise.resolve([]),
		getGoogleConnectionInfo(userId),
	]);

	const visibleProjects = projRows
		.map(mapProject)
		.filter((p) => !p.isPrivate || isAdmin || (memberId != null && (p.leadId === memberId || p.memberIds.includes(memberId))));
	const visibleIds = new Set(visibleProjects.map((p) => p.id));

	return {
		teams: teamRows.map(mapTeam),
		projects: visibleProjects,
		milestones: msRows.map(mapMilestone).filter((m) => visibleIds.has(m.projectId)),
		sprints: sprintRows.map(mapSprint).filter((s) => visibleIds.has(s.projectId)),
		issues: issueRows.map(mapIssue).filter((i) => visibleIds.has(i.projectId)),
		files: fileRows.map(mapFile).filter((f) => visibleIds.has(f.projectId)),
		views: viewRows.map(mapView).filter((v) => v.projectId === null || visibleIds.has(v.projectId)),
		notifications: notifRows.map(mapNotification),
		google,
		githubSyncConfigured: Boolean(process.env.DESK_GITHUB_TOKEN?.trim()),
	};
}

async function notify(recipientId: number | null, actorId: number | null, kind: NotificationItem['kind'], issueId: number | null, title: string, body: string, href: string) {
	if (!recipientId || recipientId === actorId) return;
	await sql()`
		INSERT INTO notifications (recipient_id, actor_id, kind, issue_id, title, body, href)
		VALUES (${recipientId}, ${actorId}, ${kind}, ${issueId}, ${title.slice(0, 220)}, ${body.slice(0, 600)}, ${href})`;
}

// ---------- Projects ----------
export async function getProjectById(id: number): Promise<Project | null> {
	const [r] = await sql()`
		SELECT p.*, COALESCE(array_agg(pm.member_id) FILTER (WHERE pm.member_id IS NOT NULL), '{}') AS member_ids
		FROM projects p
		LEFT JOIN project_members pm ON pm.project_id = p.id
		WHERE p.id = ${id}
		GROUP BY p.id`;
	return r ? mapProject(r) : null;
}

export async function createProject(input: ProjectCreateInput, actorId: number | null): Promise<Project> {
	const db = sql();
	const [{ maxPos }] = await db`SELECT COALESCE(MAX(position), -1)::int AS "maxPos" FROM projects`;
	const [row] = await db`
		INSERT INTO projects (key, name, description, icon, color, status, team_id, lead_id, start_date, due_date, is_private, position)
		VALUES (
			${input.key},
			${input.name},
			${input.description},
			${input.icon},
			${input.color},
			${input.status},
			${input.teamId ?? null},
			${input.leadId ?? actorId},
			${input.startDate},
			${input.dueDate},
			${input.isPrivate},
			${maxPos + 1}
		)
		RETURNING *`;

	const members = input.memberIds?.length
		? input.memberIds
		: (await db`SELECT id FROM members WHERE active`).map((m) => m.id as number);
	const memberSet = new Set<number>(members);
	if (actorId) memberSet.add(actorId);
	if (input.leadId) memberSet.add(input.leadId);
	for (const mid of memberSet) {
		await db`
			INSERT INTO project_members (project_id, member_id, role)
			VALUES (${row.id}, ${mid}, ${mid === (input.leadId ?? actorId) ? 'lead' : 'member'})
			ON CONFLICT DO NOTHING`;
	}
	await log(actorId, `Created project ${input.key} · ${input.name}`, `/projects/${input.key}`);
	return (await getProjectById(row.id as number))!;
}

export async function updateProject(id: number, patch: ProjectPatchInput, actorId: number | null): Promise<Project | null> {
	const db = sql();
	const existing = await getProjectById(id);
	if (!existing) return null;

	const cols: Record<string, unknown> = { updated_at: new Date() };
	if (patch.name !== undefined) cols.name = patch.name;
	if (patch.description !== undefined) cols.description = patch.description;
	if (patch.icon !== undefined) cols.icon = patch.icon;
	if (patch.color !== undefined) cols.color = patch.color;
	if (patch.status !== undefined) cols.status = patch.status;
	if (patch.teamId !== undefined) cols.team_id = patch.teamId;
	if (patch.leadId !== undefined) cols.lead_id = patch.leadId;
	if (patch.startDate !== undefined) cols.start_date = patch.startDate;
	if (patch.dueDate !== undefined) cols.due_date = patch.dueDate;
	if (patch.isPrivate !== undefined) cols.is_private = patch.isPrivate;
	if (patch.archived !== undefined) cols.archived = patch.archived;

	if (patch.favorite !== undefined && actorId != null) {
		const favs = new Set(existing.favoritedBy);
		if (patch.favorite) favs.add(actorId);
		else favs.delete(actorId);
		cols.favorited_by = [...favs];
	}

	await db`UPDATE projects SET ${db(cols)} WHERE id = ${id}`;
	if (patch.memberIds !== undefined) {
		await db`DELETE FROM project_members WHERE project_id = ${id}`;
		for (const mid of new Set(patch.memberIds)) {
			await db`
				INSERT INTO project_members (project_id, member_id, role)
				VALUES (${id}, ${mid}, ${mid === (patch.leadId ?? existing.leadId) ? 'lead' : 'member'})
				ON CONFLICT DO NOTHING`;
		}
	}
	return getProjectById(id);
}

export async function reorderProjects(orderedIds: number[]) {
	const db = sql();
	for (const [idx, id] of orderedIds.entries()) {
		await db`UPDATE projects SET position = ${idx} WHERE id = ${id}`;
	}
}

export async function deleteProject(id: number, actorId: number | null): Promise<boolean> {
	const existing = await getProjectById(id);
	if (!existing) return false;
	await sql()`DELETE FROM projects WHERE id = ${id}`;
	await log(actorId, `Deleted project ${existing.key} · ${existing.name}`, '/projects');
	return true;
}

// ---------- Milestones ----------
export async function createMilestone(projectId: number, input: MilestoneInput): Promise<ProjectMilestone> {
	const [r] = await sql()`
		INSERT INTO project_milestones (project_id, name, due_date, status)
		VALUES (${projectId}, ${input.name}, ${input.dueDate}, ${input.status})
		RETURNING *`;
	return mapMilestone(r);
}

export async function updateMilestone(id: number, patch: Partial<MilestoneInput>): Promise<ProjectMilestone | null> {
	const cols: Record<string, unknown> = {};
	if (patch.name !== undefined) cols.name = patch.name;
	if (patch.dueDate !== undefined) cols.due_date = patch.dueDate;
	if (patch.status !== undefined) cols.status = patch.status;
	if (!Object.keys(cols).length) return null;
	const [r] = await sql()`UPDATE project_milestones SET ${sql()(cols)} WHERE id = ${id} RETURNING *`;
	return r ? mapMilestone(r) : null;
}

export async function deleteMilestone(id: number): Promise<boolean> {
	const res = await sql()`DELETE FROM project_milestones WHERE id = ${id}`;
	return res.count > 0;
}

// ---------- Sprints ----------
export async function createSprint(projectId: number, input: SprintInput): Promise<ProjectSprint> {
	const [{ maxPos }] = await sql()`SELECT COALESCE(MAX(position), -1)::int AS "maxPos" FROM project_sprints WHERE project_id = ${projectId}`;
	const [r] = await sql()`
		INSERT INTO project_sprints (project_id, name, goal, status, start_date, end_date, position)
		VALUES (${projectId}, ${input.name}, ${input.goal}, ${input.status}, ${input.startDate}, ${input.endDate}, ${maxPos + 1})
		RETURNING *`;
	return mapSprint(r);
}

export async function updateSprint(id: number, patch: Partial<SprintInput>): Promise<ProjectSprint | null> {
	const cols: Record<string, unknown> = {};
	if (patch.name !== undefined) cols.name = patch.name;
	if (patch.goal !== undefined) cols.goal = patch.goal;
	if (patch.status !== undefined) cols.status = patch.status;
	if (patch.startDate !== undefined) cols.start_date = patch.startDate;
	if (patch.endDate !== undefined) cols.end_date = patch.endDate;
	if (!Object.keys(cols).length) return null;
	const [r] = await sql()`UPDATE project_sprints SET ${sql()(cols)} WHERE id = ${id} RETURNING *`;
	return r ? mapSprint(r) : null;
}

export async function deleteSprint(id: number): Promise<boolean> {
	const res = await sql()`DELETE FROM project_sprints WHERE id = ${id}`;
	return res.count > 0;
}

// ---------- Issues ----------
export async function getIssueById(id: number): Promise<Issue | null> {
	const [r] = await sql()`
		SELECT i.*,
			COALESCE((SELECT array_agg(d.blocked_by_id ORDER BY d.blocked_by_id) FROM issue_dependencies d WHERE d.issue_id = i.id), '{}') AS blocked_by_ids,
			(SELECT count(*)::int FROM issue_comments c WHERE c.issue_id = i.id) AS comment_count,
			(SELECT count(*)::int FROM project_files f WHERE f.issue_id = i.id) AS file_count
		FROM issues i WHERE i.id = ${id}`;
	return r ? mapIssue(r) : null;
}

export async function createIssue(input: IssueCreateInput, actorId: number | null): Promise<Issue> {
	const db = sql();
	const created = await db.begin(async (txRaw) => {
		const tx = txRaw as unknown as ReturnType<typeof sql>;
		const [proj] = await tx`
			UPDATE projects
			SET next_issue_number = next_issue_number + 1, updated_at = now()
			WHERE id = ${input.projectId}
			RETURNING key, next_issue_number - 1 AS num`;
		if (!proj) throw new Error('Project not found');
		const num = Number(proj.num);
		const key = `${proj.key}-${num}`;
		const [{ maxPos }] = await tx`SELECT COALESCE(MAX(position), -1)::int AS "maxPos" FROM issues WHERE project_id = ${input.projectId} AND status = ${input.status}`;

		const [row] = await tx`
			INSERT INTO issues (
				project_id, number, key, type, parent_id, sprint_id, title, description,
				status, priority, assignee_id, reporter_id, start_date, due_date,
				estimate, recur, labels, github_branch, github_pr_url, wiki_slug, release_tag,
				position, completed_at
			)
			VALUES (
				${input.projectId}, ${num}, ${key}, ${input.type}, ${input.parentId}, ${input.sprintId},
				${input.title}, ${input.description}, ${input.status}, ${input.priority},
				${input.assigneeId}, ${actorId}, ${input.startDate}, ${input.dueDate},
				${input.estimate}, ${input.recur}, ${input.labels}, ${input.githubBranch},
				${input.githubPrUrl}, ${input.wikiSlug}, ${input.releaseTag},
				${maxPos + 1}, ${input.status === 'done' ? new Date() : null}
			)
			RETURNING id, key`;

		if (input.blockedByIds?.length) {
			for (const depId of new Set(input.blockedByIds)) {
				if (depId !== row.id) {
					await tx`INSERT INTO issue_dependencies (issue_id, blocked_by_id) VALUES (${row.id}, ${depId}) ON CONFLICT DO NOTHING`;
				}
			}
		}
		return { id: row.id as number, key: row.key as string, projectKey: proj.key as string };
	});

	const href = `/projects/${created.projectKey}?issue=${created.key}`;
	await log(actorId, `Created ${created.key}: ${input.title}`, href);
	if (input.assigneeId) {
		await notify(input.assigneeId, actorId, 'assign', created.id, `Assigned ${created.key}`, input.title, href);
	}
	return (await getIssueById(created.id))!;
}

export async function updateIssue(id: number, patch: IssuePatchInput, actorId: number | null): Promise<Issue | null> {
	const db = sql();
	const prev = await getIssueById(id);
	if (!prev) return null;
	const proj = await getProjectById(prev.projectId);

	const cols: Record<string, unknown> = { updated_at: new Date() };
	if (patch.type !== undefined) cols.type = patch.type;
	if (patch.parentId !== undefined && patch.parentId !== id) cols.parent_id = patch.parentId;
	if (patch.sprintId !== undefined) cols.sprint_id = patch.sprintId;
	if (patch.title !== undefined) cols.title = patch.title;
	if (patch.description !== undefined) cols.description = patch.description;
	if (patch.status !== undefined) {
		cols.status = patch.status;
		cols.completed_at = patch.status === 'done' ? new Date() : null;
	}
	if (patch.priority !== undefined) cols.priority = patch.priority;
	if (patch.assigneeId !== undefined) cols.assignee_id = patch.assigneeId;
	if (patch.startDate !== undefined) cols.start_date = patch.startDate;
	if (patch.dueDate !== undefined) cols.due_date = patch.dueDate;
	if (patch.estimate !== undefined) cols.estimate = patch.estimate;
	if (patch.recur !== undefined) cols.recur = patch.recur;
	if (patch.labels !== undefined) cols.labels = patch.labels;
	if (patch.githubBranch !== undefined) cols.github_branch = patch.githubBranch;
	if (patch.githubPrUrl !== undefined) cols.github_pr_url = patch.githubPrUrl;
	if (patch.wikiSlug !== undefined) cols.wiki_slug = patch.wikiSlug;
	if (patch.releaseTag !== undefined) cols.release_tag = patch.releaseTag;
	if (patch.position !== undefined) cols.position = patch.position;
	if (patch.archived !== undefined) cols.archived = patch.archived;

	if (patch.favorite !== undefined && actorId != null) {
		const favs = new Set(prev.favoritedBy);
		if (patch.favorite) favs.add(actorId);
		else favs.delete(actorId);
		cols.favorited_by = [...favs];
	}

	await db`UPDATE issues SET ${db(cols)} WHERE id = ${id}`;

	if (patch.blockedByIds !== undefined) {
		await db`DELETE FROM issue_dependencies WHERE issue_id = ${id}`;
		for (const depId of new Set(patch.blockedByIds)) {
			if (depId !== id) {
				await db`INSERT INTO issue_dependencies (issue_id, blocked_by_id) VALUES (${id}, ${depId}) ON CONFLICT DO NOTHING`;
			}
		}
	}

	const href = proj ? `/projects/${proj.key}?issue=${prev.key}` : '/issues';
	if (patch.status !== undefined && patch.status !== prev.status) {
		await log(actorId, `Moved ${prev.key} to ${patch.status.replace('_', ' ')}`, href);
		if (prev.assigneeId) {
			await notify(prev.assigneeId, actorId, 'status', id, `${prev.key} moved to ${patch.status.replace('_', ' ')}`, prev.title, href);
		}
	}
	if (patch.assigneeId !== undefined && patch.assigneeId !== prev.assigneeId && patch.assigneeId !== null) {
		await notify(patch.assigneeId, actorId, 'assign', id, `Assigned ${prev.key}`, patch.title ?? prev.title, href);
	}
	return getIssueById(id);
}

export async function bulkUpdateIssues(input: IssueBulkInput, actorId: number | null): Promise<number> {
	const db = sql();
	const cols: Record<string, unknown> = { updated_at: new Date() };
	if (input.status !== undefined) {
		cols.status = input.status;
		cols.completed_at = input.status === 'done' ? new Date() : null;
	}
	if (input.priority !== undefined) cols.priority = input.priority;
	if (input.assigneeId !== undefined) cols.assignee_id = input.assigneeId;
	if (input.sprintId !== undefined) cols.sprint_id = input.sprintId;
	if (input.archived !== undefined) cols.archived = input.archived;
	if (Object.keys(cols).length === 1) return 0;
	const res = await db`UPDATE issues SET ${db(cols)} WHERE id = ANY(${input.ids})`;
	await log(actorId, `Bulk updated ${res.count} issue${res.count === 1 ? '' : 's'}`, '/issues');
	return res.count;
}

export async function deleteIssue(id: number, actorId: number | null): Promise<boolean> {
	const prev = await getIssueById(id);
	if (!prev) return false;
	await sql()`DELETE FROM issues WHERE id = ${id}`;
	await log(actorId, `Deleted ${prev.key}: ${prev.title}`, '/issues');
	return true;
}

export async function importJiraCsvToProject(projectId: number, csv: string, actorId: number | null): Promise<{ imported: number; skipped: number }> {
	const rows = parseJiraCsv(csv);
	if (!rows.length) return { imported: 0, skipped: 0 };
	const db = sql();
	const proj = await getProjectById(projectId);
	if (!proj) throw new Error('Project not found');
	const members = await db`SELECT id, name FROM members`;
	const findMember = (raw: string): number | null => {
		const l = raw.trim().toLowerCase();
		if (!l) return null;
		const exact = members.find((m) => (m.name as string).toLowerCase() === l);
		if (exact) return exact.id as number;
		const first = l.split(/\s+/)[0];
		const partial = members.find((m) => (m.name as string).toLowerCase().split(/\s+/)[0] === first);
		return partial ? (partial.id as number) : null;
	};

	let imported = 0;
	let skipped = 0;
	const keyToId = new Map<string, number>();

	await db.begin(async (txRaw) => {
		const tx = txRaw as unknown as ReturnType<typeof sql>;
		const existingKeys = new Set(
			(await tx`SELECT key FROM issues WHERE project_id = ${projectId}`).map((r) => r.key as string),
		);
		let nextNum = proj.nextIssueNumber;

		for (const [idx, row] of rows.entries()) {
			const sameProj = row.projectKey === proj.key;
			const targetKey = sameProj ? row.key : `${proj.key}-${nextNum}`;
			const targetNum = sameProj ? row.number : nextNum;
			if (existingKeys.has(targetKey)) {
				skipped++;
				continue;
			}
			if (targetNum >= nextNum) nextNum = targetNum + 1;
			const [ins] = await tx`
				INSERT INTO issues (
					project_id, number, key, type, title, description, status, priority,
					assignee_id, reporter_id, due_date, labels, position
				)
				VALUES (
					${projectId}, ${targetNum}, ${targetKey}, ${row.type}, ${row.title}, ${row.description},
					${row.status}, ${row.priority}, ${findMember(row.assigneeName)},
					${findMember(row.reporterName) ?? actorId}, ${row.dueDate}, ${row.labels}, ${idx}
				)
				ON CONFLICT (key) DO NOTHING
				RETURNING id`;
			if (ins) {
				keyToId.set(row.key, ins.id as number);
				existingKeys.add(targetKey);
				imported++;
			} else {
				skipped++;
			}
		}

		for (const row of rows) {
			if (!row.parentKey) continue;
			const id = keyToId.get(row.key);
			const parentId = keyToId.get(row.parentKey);
			if (id && parentId) {
				await tx`UPDATE issues SET parent_id = ${parentId} WHERE id = ${id}`;
			}
		}

		await tx`UPDATE projects SET next_issue_number = GREATEST(next_issue_number, ${nextNum}), updated_at = now() WHERE id = ${projectId}`;
	});

	if (imported > 0) {
		await log(actorId, `Imported ${imported} Jira issues into ${proj.key}`, `/projects/${proj.key}`);
	}
	return { imported, skipped };
}

// ---------- Comments ----------
export async function listIssueComments(issueId: number): Promise<IssueComment[]> {
	const rows = await sql()`SELECT * FROM issue_comments WHERE issue_id = ${issueId} ORDER BY created_at, id`;
	return rows.map(mapComment);
}

export async function createIssueComment(issueId: number, body: string, actorId: number | null): Promise<IssueComment> {
	const db = sql();
	const issue = await getIssueById(issueId);
	if (!issue) throw new Error('Issue not found');
	const proj = await getProjectById(issue.projectId);
	const [row] = await db`
		INSERT INTO issue_comments (issue_id, author_id, body)
		VALUES (${issueId}, ${actorId}, ${body})
		RETURNING *`;

	const members = (await db`SELECT id, name, email, is_founder, active, can_edit_wiki FROM members WHERE active`).map(
		(r): Member => ({
			id: r.id,
			name: r.name,
			email: r.email,
			isFounder: r.is_founder,
			active: r.active,
			hasAccount: true,
			canEditWiki: r.can_edit_wiki,
		}),
	);
	const href = proj ? `/projects/${proj.key}?issue=${issue.key}` : '/issues';
	const mentioned = extractMentions(body, members);
	const notifiedIds = new Set<number>();
	for (const m of mentioned) {
		notifiedIds.add(m.id);
		await notify(m.id, actorId, 'mention', issueId, `Mentioned you in ${issue.key}`, body, href);
	}
	if (issue.assigneeId && !notifiedIds.has(issue.assigneeId)) {
		await notify(issue.assigneeId, actorId, 'comment', issueId, `New comment on ${issue.key}`, body, href);
	}
	await log(actorId, `Commented on ${issue.key}`, href);
	return mapComment(row);
}

export async function toggleCommentReaction(commentId: number, emoji: string, memberId: number): Promise<IssueComment | null> {
	const [row] = await sql()`SELECT * FROM issue_comments WHERE id = ${commentId}`;
	if (!row) return null;
	const reactions: Record<string, number[]> = { ...((row.reactions as Record<string, number[]>) ?? {}) };
	const list = new Set(reactions[emoji] ?? []);
	if (list.has(memberId)) list.delete(memberId);
	else list.add(memberId);
	if (list.size) reactions[emoji] = [...list];
	else delete reactions[emoji];
	const [updated] = await sql()`
		UPDATE issue_comments SET reactions = ${sql().json(reactions)}, updated_at = now()
		WHERE id = ${commentId} RETURNING *`;
	return updated ? mapComment(updated) : null;
}

export async function deleteIssueComment(commentId: number): Promise<boolean> {
	const res = await sql()`DELETE FROM issue_comments WHERE id = ${commentId}`;
	return res.count > 0;
}

// ---------- Files ----------
export async function createProjectFile(opts: {
	projectId: number;
	issueId: number | null;
	title: string;
	url: string;
	mimeType?: string;
	fileKind?: FileKind;
	sizeBytes?: number | null;
	driveFileId?: string | null;
	driveOwnerUserId?: number | null;
	managedByPortal?: boolean;
	addedBy: number | null;
}): Promise<ProjectFile> {
	const kind = opts.fileKind ?? detectFileKind(opts.url, opts.mimeType ?? '');
	const driveId = opts.driveFileId ?? extractDriveFileId(opts.url);
	const [row] = await sql()`
		INSERT INTO project_files (
			project_id, issue_id, title, url, mime_type, file_kind, size_bytes,
			drive_file_id, drive_owner_user_id, managed_by_portal, added_by
		)
		VALUES (
			${opts.projectId}, ${opts.issueId}, ${opts.title}, ${opts.url}, ${opts.mimeType ?? ''},
			${kind}, ${opts.sizeBytes ?? null}, ${driveId}, ${opts.driveOwnerUserId ?? null},
			${opts.managedByPortal ?? false}, ${opts.addedBy}
		)
		RETURNING *`;
	return mapFile(row);
}

export async function getProjectFileById(id: number): Promise<ProjectFile | null> {
	const [row] = await sql()`SELECT * FROM project_files WHERE id = ${id}`;
	return row ? mapFile(row) : null;
}

export async function deleteProjectFile(id: number): Promise<ProjectFile | null> {
	const [row] = await sql()`DELETE FROM project_files WHERE id = ${id} RETURNING *`;
	return row ? mapFile(row) : null;
}

// ---------- Saved Views ----------
export async function createSavedView(input: SavedViewInput, actorId: number | null): Promise<SavedView> {
	const [row] = await sql()`
		INSERT INTO saved_views (project_id, name, view_type, filters, group_by, sort_by, created_by, is_shared)
		VALUES (${input.projectId}, ${input.name}, ${input.viewType}, ${sql().json(input.filters as never)}, ${input.groupBy}, ${input.sortBy}, ${actorId}, ${input.isShared})
		RETURNING *`;
	return mapView(row);
}

export async function deleteSavedView(id: number): Promise<boolean> {
	const res = await sql()`DELETE FROM saved_views WHERE id = ${id}`;
	return res.count > 0;
}

// ---------- Inbox / Notifications ----------
export async function markNotificationRead(id: number, recipientId: number, read: boolean): Promise<boolean> {
	const res = await sql()`
		UPDATE notifications
		SET read_at = ${read ? new Date() : null}
		WHERE id = ${id} AND recipient_id = ${recipientId}`;
	return res.count > 0;
}

export async function markAllNotificationsRead(recipientId: number): Promise<number> {
	const res = await sql()`UPDATE notifications SET read_at = now() WHERE recipient_id = ${recipientId} AND read_at IS NULL`;
	return res.count;
}

// ---------- Teams ----------
export async function getTeamById(id: number): Promise<Team | null> {
	const [r] = await sql()`
		SELECT t.*,
			COALESCE(array_agg(tm.member_id ORDER BY tm.member_id) FILTER (WHERE tm.member_id IS NOT NULL), '{}') AS member_ids
		FROM teams t
		LEFT JOIN team_members tm ON tm.team_id = t.id
		WHERE t.id = ${id}
		GROUP BY t.id`;
	return r ? mapTeam(r) : null;
}

export async function createTeam(input: TeamCreateInput, actorId: number | null): Promise<Team> {
	const db = sql();
	const slug = input.slug || slugifyTeam(input.name) || `team-${Date.now()}`;
	const [{ maxPos }] = await db`SELECT COALESCE(MAX(position), -1)::int AS "maxPos" FROM teams`;
	const [row] = await db`
		INSERT INTO teams (slug, name, description, icon, position)
		VALUES (${slug}, ${input.name}, ${input.description}, ${input.icon}, ${maxPos + 1})
		RETURNING id`;
	for (const mid of new Set(input.memberIds)) {
		await db`INSERT INTO team_members (team_id, member_id) VALUES (${row.id}, ${mid}) ON CONFLICT DO NOTHING`;
	}
	await log(actorId, `Created team ${input.name}`, `/teams/${slug}`);
	return (await getTeamById(row.id as number))!;
}

export async function updateTeam(id: number, patch: TeamPatchInput): Promise<Team | null> {
	const db = sql();
	const existing = await getTeamById(id);
	if (!existing) return null;
	const cols: Record<string, unknown> = {};
	if (patch.name !== undefined) cols.name = patch.name;
	if (patch.slug !== undefined && patch.slug) cols.slug = patch.slug;
	if (patch.description !== undefined) cols.description = patch.description;
	if (patch.icon !== undefined) cols.icon = patch.icon;
	if (Object.keys(cols).length) {
		await db`UPDATE teams SET ${db(cols)} WHERE id = ${id}`;
	}
	if (patch.memberIds !== undefined) {
		await db`DELETE FROM team_members WHERE team_id = ${id}`;
		for (const mid of new Set(patch.memberIds)) {
			await db`INSERT INTO team_members (team_id, member_id) VALUES (${id}, ${mid}) ON CONFLICT DO NOTHING`;
		}
	}
	return getTeamById(id);
}

export async function deleteTeam(id: number, actorId: number | null): Promise<boolean> {
	const existing = await getTeamById(id);
	if (!existing) return false;
	await sql()`DELETE FROM teams WHERE id = ${id}`;
	await log(actorId, `Deleted team ${existing.name}`, '/team');
	return true;
}
