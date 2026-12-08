import { addDays } from './dates';
import type {
	FileKind,
	Issue,
	IssueFilters,
	IssuePriority,
	IssueStatus,
	IssueType,
	Member,
	ProjectColor,
	ProjectStatus,
} from './types';

export const STATUS_META: Record<IssueStatus, { label: string; short: string; order: number; group: 'backlog' | 'active' | 'blocked' | 'done' }> = {
	idea: { label: 'Idea', short: 'Idea', order: 0, group: 'backlog' },
	todo: { label: 'To Do', short: 'To Do', order: 1, group: 'backlog' },
	in_progress: { label: 'In Progress', short: 'In Progress', order: 2, group: 'active' },
	review: { label: 'Review', short: 'Review', order: 3, group: 'active' },
	blocked: { label: 'Blocked', short: 'Blocked', order: 4, group: 'blocked' },
	done: { label: 'Done', short: 'Done', order: 5, group: 'done' },
};

export const PRIORITY_META: Record<IssuePriority, { label: string; weight: number }> = {
	urgent: { label: 'Urgent', weight: 4 },
	high: { label: 'High', weight: 3 },
	medium: { label: 'Medium', weight: 2 },
	low: { label: 'Low', weight: 1 },
	none: { label: 'No priority', weight: 0 },
};

export const TYPE_META: Record<IssueType, { label: string }> = {
	epic: { label: 'Epic' },
	task: { label: 'Task' },
	bug: { label: 'Bug' },
	subtask: { label: 'Subtask' },
};

export const PROJECT_STATUS_META: Record<ProjectStatus, { label: string; dot: string }> = {
	planning: { label: 'Planning', dot: 'bg-text-3' },
	in_progress: { label: 'In Progress', dot: 'bg-accent' },
	at_risk: { label: 'At Risk', dot: 'bg-danger' },
	on_hold: { label: 'On Hold', dot: 'bg-warning' },
	completed: { label: 'Completed', dot: 'bg-accent' },
};

export const PROJECT_COLOR_STYLES: Record<ProjectColor, { bg: string; text: string; dot: string }> = {
	mint: { bg: 'bg-accent-bg', text: 'text-accent', dot: 'bg-accent' },
	blue: { bg: 'bg-crew-tara-bg', text: 'text-crew-tara-ink', dot: 'bg-crew-tara' },
	violet: { bg: 'bg-crew-iris-bg', text: 'text-crew-iris-ink', dot: 'bg-crew-iris' },
	amber: { bg: 'bg-crew-kala-bg', text: 'text-crew-kala-ink', dot: 'bg-crew-kala' },
	rose: { bg: 'bg-crew-raga-bg', text: 'text-crew-raga-ink', dot: 'bg-crew-raga' },
	teal: { bg: 'bg-crew-rena-bg', text: 'text-crew-rena-ink', dot: 'bg-crew-rena' },
	slate: { bg: 'bg-crew-maya-bg', text: 'text-crew-maya-ink', dot: 'bg-crew-maya' },
	orange: { bg: 'bg-crew-dana-bg', text: 'text-crew-dana-ink', dot: 'bg-crew-dana' },
};

export const STATUS_TONE: Record<IssueStatus, { chip: string; stripe: string }> = {
	idea: { chip: 'border-text-3/50 bg-text-3/15 text-text-2', stripe: 'bg-text-3' },
	todo: { chip: 'border-crew-tara/60 bg-crew-tara/20 text-text', stripe: 'bg-crew-tara' },
	in_progress: { chip: 'border-warning/60 bg-warning/20 text-text', stripe: 'bg-warning' },
	review: { chip: 'border-crew-iris/60 bg-crew-iris/20 text-text', stripe: 'bg-crew-iris' },
	blocked: { chip: 'border-danger/60 bg-danger/20 text-text', stripe: 'bg-danger' },
	done: { chip: 'border-accent/60 bg-accent/20 text-text', stripe: 'bg-accent' },
};

export const DEFAULT_LABELS = ['DEV', 'PD', 'SWE', 'GTM', 'Infra', 'Finance', 'Ops', 'Design', 'Bug', 'QA'] as const;

export const LABEL_DOT: Record<string, string> = {
	DEV: 'bg-crew-tara',
	PD: 'bg-crew-iris',
	SWE: 'bg-crew-rena',
	GTM: 'bg-crew-kala',
	Infra: 'bg-crew-dana',
	Finance: 'bg-accent',
	Ops: 'bg-crew-maya',
	Design: 'bg-crew-personality',
	Bug: 'bg-danger',
	QA: 'bg-crew-sora',
};

export function labelDotClass(label: string): string {
	return LABEL_DOT[label] ?? 'bg-text-3';
}

export function normalizeProjectKey(raw: string): string {
	return raw
		.trim()
		.toUpperCase()
		.replace(/[^A-Z0-9]/g, '')
		.slice(0, 10);
}

export function slugifyTeam(raw: string): string {
	return raw
		.trim()
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 48);
}

export function suggestGitBranch(key: string, title: string, type: IssueType = 'task'): string {
	const prefix = type === 'bug' ? 'fix' : 'feat';
	const slug = title
		.replace(/^\[[^\]]+\]\s*/, '')
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 42)
		.replace(/-+$/, '');
	return `${prefix}/${key.toLowerCase()}${slug ? `-${slug}` : ''}`;
}

export function extractIssueKeys(text: string): string[] {
	if (!text) return [];
	const matches = text.toUpperCase().match(/\b[A-Z][A-Z0-9]{1,9}-\d+\b/g) ?? [];
	return [...new Set(matches)];
}

export function isClosingReference(text: string, key: string): boolean {
	if (!text || !key) return false;
	const escaped = key.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
	return new RegExp(`\\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\\s+(?:#?${escaped})\\b`, 'i').test(text);
}

export function detectFileKind(url: string, mimeType = ''): FileKind {
	const m = mimeType.toLowerCase();
	if (m === 'application/vnd.google-apps.document') return 'gdoc';
	if (m === 'application/vnd.google-apps.spreadsheet') return 'gsheet';
	if (m === 'application/vnd.google-apps.presentation') return 'gslide';
	if (m === 'application/vnd.google-apps.folder') return 'gfolder';
	if (m === 'application/pdf') return 'pdf';
	if (m.startsWith('image/')) return 'image';

	const u = url.toLowerCase();
	if (u.includes('docs.google.com/document')) return 'gdoc';
	if (u.includes('docs.google.com/spreadsheets')) return 'gsheet';
	if (u.includes('docs.google.com/presentation')) return 'gslide';
	if (u.includes('drive.google.com/drive/folders')) return 'gfolder';
	if (u.includes('figma.com')) return 'figma';
	if (u.includes('github.com')) return 'github';
	if (u.startsWith('/wiki/') || u.includes('/wiki/')) return 'wiki';
	if (u.endsWith('.pdf')) return 'pdf';
	if (/\.(png|jpe?g|webp|gif|svg)(\?|$)/.test(u)) return 'image';
	if (u.includes('drive.google.com')) return 'file';
	return 'link';
}

export function extractDriveFileId(url: string): string | null {
	const patterns = [
		/\/file\/d\/([a-zA-Z0-9_-]{10,})/,
		/\/document\/d\/([a-zA-Z0-9_-]{10,})/,
		/\/spreadsheets\/d\/([a-zA-Z0-9_-]{10,})/,
		/\/presentation\/d\/([a-zA-Z0-9_-]{10,})/,
		/\/folders\/([a-zA-Z0-9_-]{10,})/,
		/[?&]id=([a-zA-Z0-9_-]{10,})/,
	];
	for (const re of patterns) {
		const m = url.match(re);
		if (m) return m[1];
	}
	return null;
}

export function formatBytes(bytes: number | null | undefined): string {
	if (!bytes || bytes <= 0) return '';
	if (bytes < 1024) return `${bytes} B`;
	if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
	if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
	return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function jiraMarkupToMarkdown(raw: string): string {
	if (!raw) return '';
	let out = raw.replace(/\r\n/g, '\n');
	// Smart links and named links: [label|url|smart-link] or [label|url]
	out = out.replace(/\[([^|\]]+)\|([^|\]]+)(?:\|[^\]]+)?\]/g, (_, label: string, url: string) => {
		const cleanLabel = label.trim();
		const cleanUrl = url.trim();
		if (cleanLabel === cleanUrl) {
			const slug = cleanUrl.split('/').filter(Boolean).pop()?.replace(/\+/g, ' ') ?? cleanUrl;
			return `[${slug}](${cleanUrl})`;
		}
		return `[${cleanLabel}](${cleanUrl})`;
	});
	// Nested bullet points (** -> 2-space indented -)
	out = out.replace(/^\*\*\s+/gm, '  - ');
	// Single Jira bullets (* -> -)
	out = out.replace(/^\*\s+/gm, '- ');
	// Jira bold *Text* -> **Text** (avoiding list markers)
	out = out.replace(/(^|[\s(])\*([^*\n]+?)\*(?=[\s.,:;!?)']|$)/g, '$1**$2**');
	return out.trim();
}

export function extractPrefixLabels(title: string): string[] {
	const m = title.match(/^\[([^\]]+)\]/);
	if (!m) return [];
	const tag = m[1].toUpperCase();
	const out = new Set<string>();
	if (tag.includes('DEV')) out.add('DEV');
	if (tag.includes('PD')) out.add('PD');
	if (tag.includes('SWE')) out.add('SWE');
	if (tag.includes('GTM')) out.add('GTM');
	if (tag.includes('OPS')) out.add('Ops');
	if (tag.includes('QA')) out.add('QA');
	return [...out];
}

export function extractMentions(body: string, members: Member[]): Member[] {
	const found = new Map<number, Member>();
	const lower = body.toLowerCase();
	for (const m of members) {
		const first = m.name.split(/\s+/)[0].toLowerCase();
		const full = m.name.toLowerCase();
		if (new RegExp(`@${first}\\b`).test(lower) || new RegExp(`@${full}\\b`).test(lower)) {
			found.set(m.id, m);
		}
	}
	return [...found.values()];
}

export function childIssues(allIssues: Issue[], parentId: number): Issue[] {
	return allIssues
		.filter((i) => !i.archived && i.parentId === parentId)
		.sort((a, b) => a.position - b.position || a.number - b.number);
}

export function subtaskStats(allIssues: Issue[], parentId: number): { done: number; total: number } {
	const kids = childIssues(allIssues, parentId);
	return { done: kids.filter((k) => k.status === 'done').length, total: kids.length };
}

export function projectProgress(allIssues: Issue[], projectId: number): { total: number; done: number; open: number; overdue: number; pct: number } {
	const items = allIssues.filter((i) => i.projectId === projectId && !i.archived && i.type !== 'epic');
	const done = items.filter((i) => i.status === 'done').length;
	const open = items.length - done;
	const pct = items.length ? Math.round((done / items.length) * 100) : 0;
	return { total: items.length, done, open, overdue: 0, pct };
}

export function projectHealth(allIssues: Issue[], projectId: number, today: string) {
	const base = projectProgress(allIssues, projectId);
	const overdue = allIssues.filter(
		(i) => i.projectId === projectId && !i.archived && i.type !== 'epic' && i.status !== 'done' && i.dueDate && i.dueDate < today,
	).length;
	return { ...base, overdue };
}

export function filterIssues(issues: Issue[], filters: IssueFilters, today: string): Issue[] {
	const q = filters.q?.trim().toLowerCase() ?? '';
	const showDone = filters.showDone ?? true;
	const weekEnd = addDays(today, 7);

	return issues.filter((i) => {
		if (i.archived) return false;
		if (!showDone && i.status === 'done') return false;
		if (filters.status?.length && !filters.status.includes(i.status)) return false;
		if (filters.priority?.length && !filters.priority.includes(i.priority)) return false;
		if (filters.type?.length && !filters.type.includes(i.type)) return false;
		if (filters.assigneeId?.length) {
			const match = filters.assigneeId.some((a) => (a === 'unassigned' ? i.assigneeId === null : i.assigneeId === a));
			if (!match) return false;
		}
		if (filters.label?.length && !filters.label.some((l) => i.labels.includes(l))) return false;
		if (filters.epicId != null && i.parentId !== filters.epicId && i.id !== filters.epicId) return false;
		if (filters.sprintId === 'backlog' && i.sprintId !== null) return false;
		if (typeof filters.sprintId === 'number' && i.sprintId !== filters.sprintId) return false;
		if (filters.due) {
			if (filters.due === 'none' && i.dueDate !== null) return false;
			if (filters.due === 'overdue' && !(i.dueDate && i.dueDate < today && i.status !== 'done')) return false;
			if (filters.due === 'today' && i.dueDate !== today) return false;
			if (filters.due === 'week' && !(i.dueDate && i.dueDate >= today && i.dueDate <= weekEnd)) return false;
			if (filters.due === 'later' && !(i.dueDate && i.dueDate > weekEnd)) return false;
		}
		if (q) {
			const hay = `${i.key} ${i.title} ${i.description} ${i.labels.join(' ')} ${i.githubBranch}`.toLowerCase();
			if (!hay.includes(q)) return false;
		}
		return true;
	});
}

export function sortIssues(issues: Issue[], sortBy: string): Issue[] {
	const arr = [...issues];
	switch (sortBy) {
		case 'priority':
			return arr.sort((a, b) => PRIORITY_META[b.priority].weight - PRIORITY_META[a.priority].weight || a.number - b.number);
		case 'due':
			return arr.sort((a, b) => (a.dueDate ?? '9999-99-99').localeCompare(b.dueDate ?? '9999-99-99') || a.number - b.number);
		case 'updated':
			return arr.sort((a, b) => b.updatedAt.localeCompare(a.updatedAt));
		case 'key':
			return arr.sort((a, b) => a.number - b.number);
		case 'manual':
		default:
			return arr.sort((a, b) => a.position - b.position || a.number - b.number);
	}
}

export type ParsedJiraRow = {
	key: string;
	number: number;
	projectKey: string;
	projectName: string;
	title: string;
	type: IssueType;
	status: IssueStatus;
	priority: IssuePriority;
	description: string;
	dueDate: string | null;
	reporterName: string;
	assigneeName: string;
	parentKey: string | null;
	labels: string[];
};

const MONTHS: Record<string, string> = {
	jan: '01', feb: '02', mar: '03', apr: '04', may: '05', jun: '06',
	jul: '07', aug: '08', sep: '09', oct: '10', nov: '11', dec: '12',
};

export function parseJiraDate(raw: string): string | null {
	const s = raw.trim();
	if (!s) return null;
	if (/^\d{4}-\d{2}-\d{2}/.test(s)) return s.slice(0, 10);
	const m = s.match(/^(\d{1,2})\/([A-Za-z]{3})\/(\d{2,4})/);
	if (!m) return null;
	const day = m[1].padStart(2, '0');
	const mon = MONTHS[m[2].toLowerCase()];
	if (!mon) return null;
	const year = m[3].length === 2 ? `20${m[3]}` : m[3];
	return `${year}-${mon}-${day}`;
}

export function parseCsvRecords(csv: string): string[][] {
	const rows: string[][] = [];
	let row: string[] = [];
	let field = '';
	let inQuotes = false;

	for (let i = 0; i < csv.length; i++) {
		const ch = csv[i];
		if (inQuotes) {
			if (ch === '"') {
				if (csv[i + 1] === '"') {
					field += '"';
					i++;
				} else {
					inQuotes = false;
				}
			} else {
				field += ch;
			}
		} else if (ch === '"') {
			inQuotes = true;
		} else if (ch === ',') {
			row.push(field);
			field = '';
		} else if (ch === '\n' || ch === '\r') {
			if (ch === '\r' && csv[i + 1] === '\n') i++;
			row.push(field);
			if (row.some((cell) => cell.length > 0)) rows.push(row);
			row = [];
			field = '';
		} else {
			field += ch;
		}
	}
	if (field.length > 0 || row.length > 0) {
		row.push(field);
		if (row.some((cell) => cell.length > 0)) rows.push(row);
	}
	return rows;
}

export function parseJiraCsv(csv: string): ParsedJiraRow[] {
	const records = parseCsvRecords(csv);
	if (records.length < 2) return [];
	const header = records[0].map((h) => h.trim().toLowerCase());
	const col = (name: string) => header.indexOf(name.toLowerCase());

	const iSummary = col('summary');
	const iKey = col('issue key');
	const iType = col('issue type');
	const iStatus = col('status');
	const iProjKey = col('project key');
	const iProjName = col('project name');
	const iPriority = col('priority');
	const iAssignee = col('assignee');
	const iReporter = col('reporter');
	const iDue = col('due date');
	const iDesc = col('description');
	const iParentKey = col('parent key');

	const mapType = (v: string): IssueType => {
		const t = v.trim().toLowerCase();
		if (t === 'epic') return 'epic';
		if (t === 'subtask' || t === 'sub-task') return 'subtask';
		if (t === 'bug') return 'bug';
		return 'task';
	};
	const mapStatus = (v: string): IssueStatus => {
		const s = v.trim().toLowerCase();
		if (s === 'idea' || s === 'backlog') return 'idea';
		if (s === 'in progress' || s === 'doing') return 'in_progress';
		if (s === 'review' || s === 'in review') return 'review';
		if (s === 'blocked') return 'blocked';
		if (s === 'done' || s === 'closed' || s === 'resolved') return 'done';
		return 'todo';
	};
	const mapPriority = (v: string): IssuePriority => {
		const p = v.trim().toLowerCase();
		if (p === 'highest' || p === 'urgent' || p === 'critical') return 'urgent';
		if (p === 'high') return 'high';
		if (p === 'low' || p === 'lowest') return 'low';
		if (p === 'none') return 'none';
		return 'medium';
	};

	const out: ParsedJiraRow[] = [];
	for (let r = 1; r < records.length; r++) {
		const rec = records[r];
		const get = (idx: number) => (idx >= 0 ? (rec[idx] ?? '').trim() : '');
		const title = get(iSummary);
		const key = get(iKey).toUpperCase();
		if (!title || !key) continue;
		const numMatch = key.match(/-(\d+)$/);
		const number = numMatch ? Number(numMatch[1]) : r;
		const projectKey = normalizeProjectKey(get(iProjKey) || key.split('-')[0] || 'KAN') || 'KAN';
		out.push({
			key,
			number,
			projectKey,
			projectName: get(iProjName) || 'Nomi Build',
			title,
			type: mapType(get(iType)),
			status: mapStatus(get(iStatus)),
			priority: mapPriority(get(iPriority)),
			description: jiraMarkupToMarkdown(get(iDesc)),
			dueDate: parseJiraDate(get(iDue)),
			reporterName: get(iReporter),
			assigneeName: get(iAssignee),
			parentKey: get(iParentKey).toUpperCase() || null,
			labels: extractPrefixLabels(title),
		});
	}
	return out;
}
