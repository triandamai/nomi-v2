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

export type Member = { id: number; name: string; email: string | null; isFounder: boolean; active: boolean; hasAccount: boolean; canEditWiki: boolean };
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
