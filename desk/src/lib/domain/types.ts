export const PLATFORMS = ['Instagram', 'TikTok', 'X', 'LinkedIn'] as const;
export type Platform = (typeof PLATFORMS)[number];
export const PLATFORM_SHORT: Record<string, string> = { Instagram: 'IG', TikTok: 'TT', X: 'X', LinkedIn: 'IN' };
export const FORMATS: Record<string, string[]> = {
	Instagram: ['Reel', 'Post', 'Carousel', 'Story'],
	TikTok: ['Video', 'Photo'],
	X: ['Post', 'Thread'],
	LinkedIn: ['Post', 'Article'],
};
export const PILLARS = ['UGC', 'Daily life', 'Knowledge sharing', 'UMKM story', 'Tips & tricks', 'Meme', 'Soft selling', 'Discussion', 'Achievement'];
export const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as const;
export type Day = (typeof DAYS)[number];

export type PostStatus = 'draft' | 'scheduled' | 'posted';
export type Stats = { views?: number; likes?: number; comments?: number; shares?: number; saves?: number };

export type Member = { id: number; name: string; email: string | null; isFounder: boolean; active: boolean; hasAccount: boolean; canEditWiki: boolean; avatarUrl?: string | null };
export type User = { id: number; email: string; name: string; role: 'admin' | 'member'; memberId: number | null; mustReset: boolean; isFounder: boolean; canEditWiki: boolean };

export type WikiSpace = 'company' | 'gtm' | 'design' | 'engineering';
export type WikiAudience = 'everyone' | 'non-technical' | 'technical';
export type WikiPage = {
	id: number;
	slug: string;
	space: WikiSpace;
	audience: WikiAudience;
	title: string;
	summary: string;
	body: string;
	brainTab: string | null;
	position: number;
	updatedBy: number | null;
	updatedByName: string | null;
	createdAt: string;
	updatedAt: string;
};
export type WikiRevision = {
	id: number;
	pageId: number;
	title: string;
	summary: string;
	body: string;
	note: string;
	editorId: number | null;
	editorName: string | null;
	createdAt: string;
};

export type Post = {
	id: number;
	title: string;
	account: 'nomi' | 'personal';
	ownerId: number | null;
	platform: string;
	format: string;
	pillar: string;
	status: PostStatus;
	date: string | null;
	time: string;
	driveUrl: string;
	postUrl: string;
	caption: string;
	refs: string[];
	stats: Stats | null;
	statsAt: string | null;
	ideaId: number | null;
	createdBy: number | null;
	createdAt: string;
	updatedAt: string;
};

export type Idea = { id: number; text: string; refs: string[]; pillar: string; platform: string; status: 'open' | 'planned' | 'archived'; votes: number[]; authorId: number | null; createdAt: string };
export type ItemArea = 'launch' | 'content' | 'tools' | 'ops';
export type ItemStatus = 'todo' | 'doing' | 'blocked' | 'done';
export type Item = { id: number; title: string; area: ItemArea; owner: string; status: ItemStatus; due: string | null; notes: string; source: number | null; position: number };
export type BudgetLine = { id: number; item: string; forWho: string; qty: number; unit: number; currency: 'IDR' | 'USD'; period: 'month' | 'year' | 'once'; paidBy: string; status: 'planned' | 'bought' | 'reimbursed'; notes: string; position: number };
export type Channel = { id: number; account: 'nomi' | 'personal'; platform: string; focus: string[]; actions: string[]; best: string; notes: string; position: number };
export type DmLog = { memberId: number; date: string; count: number };

export type Slot = { day: Day; time: string };
export type Targets = { reels: number; x: number; days: number; dm: number };
export type PortalAiSettings = {
	adminModelId: string | null;
	modelLabel: string;
	chatEnabled: boolean;
};
export type BoardAutomationSettings = {
	autoCreateUntrackedPr: boolean;
	defaultProjectKey: string;
	postShipLogOnMerge: boolean;
};

export type Settings = {
	slots: Slot[];
	anchor: string;
	/** Member ids, in the order @nomibuild slots go round. */
	rotation: number[];
	targets: Targets;
	/** Rotation posts are generated up to and including this day, so deleting one never brings it back. */
	rotationFilledUntil: string | null;
	meetingUrl: string | null;
	/** How the team sounds. Nomi (the agent) writes every script and caption in this voice. */
	voice?: string;
	portalAi?: PortalAiSettings;
	boardAutomation?: BoardAutomationSettings;
};

export type AgentStep = { tool: string; label: string; ok: boolean; href?: string | null };
export type AgentRun = { id: number; memberId: number | null; prompt: string; reply: string; steps: AgentStep[]; status: 'running' | 'done' | 'error'; model: string; costUsd: number; inputTokens: number; outputTokens: number; createdAt: string };

export type Activity = { id: number; actorId: number | null; summary: string; href: string | null; at: string };

export type ReleaseStatus = 'draft' | 'published' | 'failed';
export type Approval = { userId: number; name: string; email: string; coFounder: boolean; commitSha: string; at: string };
export type ReleaseCategory = 'platform' | 'desk' | 'native';
export type ReleaseFollowUp = 'patch' | 'hotfix';
export type NativeBuildType = 'release' | 'debug';
export type ReleaseAsset = { name: string; size: number; url: string };
export type Release = {
	id: number;
	category: ReleaseCategory;
	buildType: NativeBuildType;
	environment: 'staging' | 'production';
	branch: string;
	version: string;
	tag: string;
	commitSha: string;
	previousTag: string | null;
	notes: string;
	status: ReleaseStatus;
	failure: string | null;
	createdBy: number;
	createdByName: string;
	createdByEmail: string;
	createdAt: string;
	publishedBy: number | null;
	publishedByName: string | null;
	publishedAt: string | null;
	runId: number | null;
	runStatus: string | null;
	runConclusion: string | null;
	approvals: Approval[];
};
export type PipelineJob = { name: string; status: string; conclusion: string | null; startedAt: string | null; completedAt: string | null; url: string };
export type Pipeline = { found: false } | { found: true; runId: number; status: string; conclusion: string | null; url: string; jobs: PipelineJob[] };
export type BranchInfo = { name: string; kind: 'staging' | 'release'; version: string; sha: string; message: string; ci: 'success' | 'failure' | 'pending' | 'none'; latestTag: string | null; nextTag: { tag: string; available: boolean } };
export type CommitSummary = { sha: string; message: string };
export type BranchOptions = { suggestions: string[]; sources: string[]; defaultSource: string; heads: Record<string, CommitSummary> };
export type PipelineWithAssets = Pipeline & { assets: ReleaseAsset[] };

export const PROJECT_STATUSES = ['planning', 'in_progress', 'at_risk', 'on_hold', 'completed'] as const;
export type ProjectStatus = (typeof PROJECT_STATUSES)[number];
export const PROJECT_COLORS = ['mint', 'blue', 'violet', 'amber', 'rose', 'teal', 'slate', 'orange'] as const;
export type ProjectColor = (typeof PROJECT_COLORS)[number];
export const PROJECT_ICONS = [
	'folder-kanban',
	'rocket',
	'globe',
	'smartphone',
	'layers',
	'sparkles',
	'megaphone',
	'shield',
	'cpu',
	'palette',
	'compass',
	'terminal',
] as const;
export type ProjectIcon = (typeof PROJECT_ICONS)[number];

export const ISSUE_TYPES = ['epic', 'task', 'bug', 'subtask'] as const;
export type IssueType = (typeof ISSUE_TYPES)[number];
export const ISSUE_STATUSES = ['idea', 'todo', 'in_progress', 'review', 'blocked', 'done'] as const;
export type IssueStatus = (typeof ISSUE_STATUSES)[number];
export const ISSUE_PRIORITIES = ['urgent', 'high', 'medium', 'low', 'none'] as const;
export type IssuePriority = (typeof ISSUE_PRIORITIES)[number];
export const SPRINT_STATUSES = ['planned', 'active', 'completed'] as const;
export type SprintStatus = (typeof SPRINT_STATUSES)[number];
export const FILE_KINDS = ['gdoc', 'gsheet', 'gslide', 'gfolder', 'pdf', 'image', 'figma', 'github', 'wiki', 'file', 'link'] as const;
export type FileKind = (typeof FILE_KINDS)[number];
export const VIEW_TYPES = ['board', 'list', 'table', 'timeline', 'calendar'] as const;
export type ProjectViewType = (typeof VIEW_TYPES)[number];

export const TEAM_ICONS = ['palette', 'code', 'megaphone', 'target', 'cpu', 'sparkles', 'layers', 'users'] as const;
export type TeamIcon = (typeof TEAM_ICONS)[number];

export type Team = {
	id: number;
	slug: string;
	name: string;
	description: string;
	icon: string;
	memberIds: number[];
	position: number;
	createdAt: string;
};

export type Project = {
	id: number;
	key: string;
	name: string;
	description: string;
	icon: string;
	color: ProjectColor;
	status: ProjectStatus;
	teamId: number | null;
	leadId: number | null;
	startDate: string | null;
	dueDate: string | null;
	nextIssueNumber: number;
	isPrivate: boolean;
	favoritedBy: number[];
	memberIds: number[];
	archived: boolean;
	position: number;
	createdAt: string;
	updatedAt: string;
};

export type ProjectMilestone = {
	id: number;
	projectId: number;
	name: string;
	dueDate: string;
	status: 'open' | 'done';
	position: number;
};

export type ProjectSprint = {
	id: number;
	projectId: number;
	name: string;
	goal: string;
	status: SprintStatus;
	startDate: string | null;
	endDate: string | null;
	position: number;
	createdAt: string;
};

export type Issue = {
	id: number;
	projectId: number;
	number: number;
	key: string;
	type: IssueType;
	parentId: number | null;
	sprintId: number | null;
	title: string;
	description: string;
	status: IssueStatus;
	priority: IssuePriority;
	assigneeId: number | null;
	reporterId: number | null;
	startDate: string | null;
	dueDate: string | null;
	estimate: string;
	recur: string;
	labels: string[];
	githubBranch: string;
	githubPrUrl: string;
	githubPrNumber: number | null;
	githubPrState: '' | 'draft' | 'open' | 'merged' | 'closed';
	githubPrTitle: string;
	agentName: string;
	agentState: '' | 'working' | 'review' | 'blocked';
	agentNote: string;
	agentUpdatedAt: string | null;
	wikiSlug: string;
	releaseTag: string;
	favoritedBy: number[];
	blockedByIds: number[];
	commentCount: number;
	fileCount: number;
	archived: boolean;
	position: number;
	createdAt: string;
	updatedAt: string;
	completedAt: string | null;
};

export type IssueComment = {
	id: number;
	issueId: number;
	authorId: number | null;
	body: string;
	reactions: Record<string, number[]>;
	createdAt: string;
	updatedAt: string;
};

export type ProjectFile = {
	id: number;
	projectId: number;
	issueId: number | null;
	title: string;
	url: string;
	mimeType: string;
	fileKind: FileKind;
	sizeBytes: number | null;
	driveFileId: string | null;
	driveOwnerUserId: number | null;
	managedByPortal: boolean;
	addedBy: number | null;
	createdAt: string;
};

export type GoogleConnectionInfo = {
	connected: boolean;
	configured: boolean;
	googleEmail: string | null;
	connectedAt: string | null;
};

export type IssueFilters = {
	q?: string;
	status?: IssueStatus[];
	priority?: IssuePriority[];
	type?: IssueType[];
	assigneeId?: (number | 'unassigned')[];
	label?: string[];
	epicId?: number | null;
	sprintId?: number | 'backlog' | null;
	due?: 'overdue' | 'today' | 'week' | 'later' | 'none' | null;
	showDone?: boolean;
};

export type SavedView = {
	id: number;
	projectId: number | null;
	name: string;
	viewType: ProjectViewType;
	filters: IssueFilters;
	groupBy: string;
	sortBy: string;
	createdBy: number | null;
	isShared: boolean;
	createdAt: string;
};

export type NotificationItem = {
	id: number;
	recipientId: number;
	actorId: number | null;
	kind: 'mention' | 'assign' | 'comment' | 'status' | 'release' | 'chat_mention' | 'chat_dm' | 'chat_reply';
	issueId: number | null;
	channelId?: number | null;
	messageId?: number | null;
	title: string;
	body: string;
	href: string;
	readAt: string | null;
	createdAt: string;
};

export type ChatChannelKind = 'public' | 'private' | 'dm' | 'group_dm';
export type ChatNotifyLevel = 'all' | 'mentions' | 'muted';
export type ChatSoundPreset = 'knock' | 'chime' | 'pop' | 'off';
export type ChatNotificationScope = 'all' | 'mentions_dms' | 'nothing';

export type ChatNotificationPrefs = {
	soundEnabled: boolean;
	soundPreset: ChatSoundPreset;
	notifyScope: ChatNotificationScope;
	muteActiveChannel: boolean;
	dndStart: string | null;
	dndEnd: string | null;
};

export type ChatChannelSummary = {
	id: number;
	slug: string | null;
	name: string;
	topic: string;
	description: string;
	kind: ChatChannelKind;
	projectId: number | null;
	teamId: number | null;
	isDefault: boolean;
	archivedAt: string | null;
	memberIds: number[];
	isMember: boolean;
	starred: boolean;
	notifyLevel: ChatNotifyLevel;
	lastReadMessageId: number;
	unreadCount: number;
	mentionCount: number;
	lastMessageId: number | null;
	lastMessageBody: string;
	lastMessageAuthorId: number | null;
	lastMessageBotName: string | null;
	lastMessageAt: string | null;
	createdAt: string;
};

export type ChatAttachment = {
	id: number;
	messageId: number;
	channelId: number;
	mediaId: number | null;
	projectFileId: number | null;
	title: string;
	url: string;
	mimeType: string;
	fileKind: FileKind;
	sizeBytes: number | null;
	width: number | null;
	height: number | null;
	driveFileId: string | null;
	createdAt: string;
};

export type ChatMessageMetadata = {
	issueKeys?: string[];
	createdIssueId?: number;
	createdIssueKey?: string;
	createdIssueTitle?: string;
	mentionedMemberIds?: number[];
	mentionChannel?: boolean;
	call?: ChatCallRecord;
};

export type ChatCallRecord = { id: number; startedAt: string; endedAt?: string; durationSec?: number; participantIds?: number[] };

export type ChatCall = { id: number; channelId: number; startedAt: string; startedBy: number | null; participantIds: number[]; url: string };

export type ChatMessage = {
	id: number;
	channelId: number;
	authorId: number | null;
	botName: string | null;
	parentId: number | null;
	alsoSentToChannel: boolean;
	replyCount: number;
	lastReplyAt: string | null;
	replyAuthorIds: number[];
	body: string;
	metadata: ChatMessageMetadata;
	reactions: Record<string, number[]>;
	attachments: ChatAttachment[];
	pinnedAt: string | null;
	pinnedBy: number | null;
	saved: boolean;
	editedAt: string | null;
	deletedAt: string | null;
	createdAt: string;
};

export type ChatOverview = {
	channels: ChatChannelSummary[];
	totalUnread: number;
	totalMentions: number;
	onlineMemberIds: number[];
	calls: ChatCall[];
	callsEnabled: boolean;
	recentPreview: {
		channelId: number;
		channelName: string;
		channelKind: ChatChannelKind;
		messageId: number;
		authorId: number | null;
		botName: string | null;
		body: string;
		unreadCount: number;
		mentionCount: number;
		createdAt: string;
	}[];
};
