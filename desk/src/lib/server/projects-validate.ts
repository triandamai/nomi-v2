import { z } from 'zod';
import {
	FILE_KINDS,
	ISSUE_PRIORITIES,
	ISSUE_STATUSES,
	ISSUE_TYPES,
	PROJECT_COLORS,
	PROJECT_STATUSES,
	SPRINT_STATUSES,
	TEAM_ICONS,
	VIEW_TYPES,
} from '$lib/domain/types';
import { normalizeProjectKey, slugifyTeam } from '$lib/domain/projects';

const optDate = z
	.string()
	.nullish()
	.transform((v) => {
		const s = (v ?? '').trim();
		return s || null;
	})
	.refine((v) => v === null || /^\d{4}-\d{2}-\d{2}$/.test(v), 'Use YYYY-MM-DD');

const optInt = z.number().int().positive().nullish().transform((v) => v ?? null);

const safeUrl = z
	.string()
	.trim()
	.refine(
		(v) => !v || v.startsWith('https://') || v.startsWith('http://') || v.startsWith('/'),
		'Use an http://, https://, or internal / link.',
	);

const projectSchema = z.object({
	key: z
		.string()
		.transform((v) => normalizeProjectKey(v))
		.refine((v) => v.length >= 2 && v.length <= 10, 'Key must be 2–10 letters or numbers.'),
	name: z.string().trim().min(1, 'Name is required.').max(120),
	description: z.string().trim().max(2000).default(''),
	icon: z.string().trim().min(1).max(40).default('folder-kanban'),
	color: z.enum(PROJECT_COLORS).default('mint'),
	status: z.enum(PROJECT_STATUSES).default('in_progress'),
	teamId: optInt,
	leadId: optInt,
	startDate: optDate,
	dueDate: optDate,
	isPrivate: z.boolean().default(false),
	memberIds: z.array(z.number().int().positive()).max(100).optional(),
});

function editable<S extends z.ZodRawShape>(schema: z.ZodObject<S>) {
	const shape = Object.fromEntries(
		Object.entries(schema.shape).map(([k, v]) => [k, z.optional((v instanceof z.ZodDefault ? v.unwrap() : v) as z.ZodType)]),
	) as unknown as { [K in keyof S]: z.ZodOptional<S[K] extends z.ZodDefault<infer I> ? I : S[K]> };
	return z.object(shape);
}

const projectPatchSchema = editable(projectSchema).extend({
	archived: z.boolean().optional(),
	favorite: z.boolean().optional(),
});

const milestoneSchema = z.object({
	name: z.string().trim().min(1, 'Milestone name is required.').max(140),
	dueDate: z.string().regex(/^\d{4}-\d{2}-\d{2}$/, 'Due date is required.'),
	status: z.enum(['open', 'done']).default('open'),
});

const sprintSchema = z.object({
	name: z.string().trim().min(1, 'Sprint name is required.').max(120),
	goal: z.string().trim().max(500).default(''),
	status: z.enum(SPRINT_STATUSES).default('planned'),
	startDate: optDate,
	endDate: optDate,
});

const issueCreateSchema = z.object({
	projectId: z.number().int().positive(),
	type: z.enum(ISSUE_TYPES).default('task'),
	parentId: optInt,
	sprintId: optInt,
	title: z.string().trim().min(1, 'Title is required.').max(260),
	description: z.string().max(30000).default(''),
	status: z.enum(ISSUE_STATUSES).default('todo'),
	priority: z.enum(ISSUE_PRIORITIES).default('medium'),
	assigneeId: optInt,
	startDate: optDate,
	dueDate: optDate,
	estimate: z.string().trim().max(24).default(''),
	recur: z.string().trim().max(40).default(''),
	labels: z.array(z.string().trim().min(1).max(32)).max(12).default([]),
	githubBranch: z.string().trim().max(180).default(''),
	githubPrUrl: safeUrl.default(''),
	wikiSlug: z.string().trim().max(120).default(''),
	releaseTag: z.string().trim().max(60).default(''),
	blockedByIds: z.array(z.number().int().positive()).max(30).optional(),
});

const issuePatchSchema = editable(issueCreateSchema.omit({ projectId: true })).extend({
	projectId: z.number().int().positive().optional(),
	position: z.number().int().min(0).optional(),
	archived: z.boolean().optional(),
	favorite: z.boolean().optional(),
});

const issueBulkSchema = z.object({
	ids: z.array(z.number().int().positive()).min(1).max(100),
	status: z.enum(ISSUE_STATUSES).optional(),
	priority: z.enum(ISSUE_PRIORITIES).optional(),
	assigneeId: z.union([z.number().int().positive(), z.null()]).optional(),
	sprintId: z.union([z.number().int().positive(), z.null()]).optional(),
	archived: z.boolean().optional(),
});

const commentSchema = z.object({
	body: z.string().trim().min(1, 'Comment cannot be empty.').max(10000),
});

const fileLinkSchema = z.object({
	title: z.string().trim().min(1, 'Title is required.').max(200),
	url: safeUrl.refine((v) => v.length > 0, 'Link URL is required.'),
	issueId: optInt,
	fileKind: z.enum(FILE_KINDS).optional(),
	mimeType: z.string().trim().max(120).optional(),
});

const createDriveDocSchema = z.object({
	action: z.literal('create_drive_doc'),
	title: z.string().trim().min(1, 'Document name is required.').max(180),
	kind: z.enum(['gdoc', 'gsheet', 'gslide']),
	issueId: optInt,
	shareWithTeam: z.boolean().default(true),
});

const savedViewSchema = z.object({
	projectId: optInt,
	name: z.string().trim().min(1, 'View name is required.').max(80),
	viewType: z.enum(VIEW_TYPES).default('list'),
	filters: z.record(z.string(), z.unknown()).default({}),
	groupBy: z.string().trim().max(40).default('status'),
	sortBy: z.string().trim().max(40).default('manual'),
	isShared: z.boolean().default(true),
});

const teamCreateSchema = z.object({
	name: z.string().trim().min(1, 'Team name is required.').max(80),
	slug: z
		.string()
		.optional()
		.transform((v) => (v ? slugifyTeam(v) : '')),
	description: z.string().trim().max(400).default(''),
	icon: z.enum(TEAM_ICONS).default('users'),
	memberIds: z.array(z.number().int().positive()).max(100).default([]),
});

const teamPatchSchema = editable(teamCreateSchema);

function formatResult<T>(res: z.ZodSafeParseResult<T>): { ok: true; data: T } | { ok: false; errors: Record<string, string> } {
	if (res.success) return { ok: true, data: res.data };
	const errors: Record<string, string> = {};
	for (const issue of res.error.issues) {
		const key = issue.path[0] ? String(issue.path[0]) : 'form';
		errors[key] ??= issue.message;
	}
	return { ok: false, errors };
}

export const parseProjectCreate = (input: unknown) => formatResult(projectSchema.safeParse(input));
export const parseProjectPatch = (input: unknown) => formatResult(projectPatchSchema.safeParse(input));
export const parseMilestone = (input: unknown) => formatResult(milestoneSchema.safeParse(input));
export const parseMilestonePatch = (input: unknown) => formatResult(editable(milestoneSchema).safeParse(input));
export const parseSprint = (input: unknown) => formatResult(sprintSchema.safeParse(input));
export const parseSprintPatch = (input: unknown) => formatResult(editable(sprintSchema).safeParse(input));
export const parseIssueCreate = (input: unknown) => formatResult(issueCreateSchema.safeParse(input));
export const parseIssuePatch = (input: unknown) => formatResult(issuePatchSchema.safeParse(input));
export const parseIssueBulk = (input: unknown) => formatResult(issueBulkSchema.safeParse(input));
export const parseComment = (input: unknown) => formatResult(commentSchema.safeParse(input));
export const parseFileLink = (input: unknown) => formatResult(fileLinkSchema.safeParse(input));
export const parseCreateDriveDoc = (input: unknown) => formatResult(createDriveDocSchema.safeParse(input));
export const parseSavedView = (input: unknown) => formatResult(savedViewSchema.safeParse(input));
export const parseTeamCreate = (input: unknown) => formatResult(teamCreateSchema.safeParse(input));
export const parseTeamPatch = (input: unknown) => formatResult(teamPatchSchema.safeParse(input));

export type ProjectCreateInput = z.infer<typeof projectSchema>;
export type ProjectPatchInput = z.infer<typeof projectPatchSchema>;
export type MilestoneInput = z.infer<typeof milestoneSchema>;
export type SprintInput = z.infer<typeof sprintSchema>;
export type IssueCreateInput = z.infer<typeof issueCreateSchema>;
export type IssuePatchInput = z.infer<typeof issuePatchSchema>;
export type IssueBulkInput = z.infer<typeof issueBulkSchema>;
export type SavedViewInput = z.infer<typeof savedViewSchema>;
export type TeamCreateInput = z.infer<typeof teamCreateSchema>;
export type TeamPatchInput = z.infer<typeof teamPatchSchema>;
