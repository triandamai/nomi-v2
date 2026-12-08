import { describe, expect, it } from 'vitest';
import {
	detectFileKind,
	extractDriveFileId,
	extractIssueKeys,
	extractMentions,
	filterIssues,
	isClosingReference,
	jiraMarkupToMarkdown,
	normalizeProjectKey,
	parseJiraDate,
	sortIssues,
	suggestGitBranch,
} from './projects';
import { KAN_SEED_ISSUES } from './projects-seed';
import type { Issue, Member } from './types';

describe('KAN Jira seed integrity', () => {
	it('parses all 51 real Jira issues with exact 3-level hierarchy', () => {
		expect(KAN_SEED_ISSUES).toHaveLength(51);
		expect(KAN_SEED_ISSUES.filter((i) => i.type === 'epic')).toHaveLength(9);
		expect(KAN_SEED_ISSUES.filter((i) => i.type === 'task')).toHaveLength(39);
		expect(KAN_SEED_ISSUES.filter((i) => i.type === 'subtask')).toHaveLength(3);

		const byKey = new Map(KAN_SEED_ISSUES.map((r) => [r.key, r]));
		expect(byKey.get('KAN-13')?.dueDate).toBe('2027-02-07');
		expect(byKey.get('KAN-11')?.parentKey).toBe('KAN-4');
		expect(byKey.get('KAN-39')?.parentKey).toBe('KAN-11');
		expect(byKey.get('KAN-40')?.parentKey).toBe('KAN-11');
		expect(byKey.get('KAN-38')?.parentKey).toBe('KAN-22');
		expect(byKey.get('KAN-44')?.labels).toContain('PD');
		expect(byKey.get('KAN-47')?.labels).toContain('SWE');
		expect(byKey.get('KAN-57')?.labels).toEqual(expect.arrayContaining(['PD', 'SWE']));
	});

	it('converts Jira smart-links and bold/lists to clean Markdown', () => {
		expect(jiraMarkupToMarkdown('*Goal:* Ship clean')).toBe('**Goal:** Ship clean');
		const linked = jiraMarkupToMarkdown(
			'Refer: [https://nomi-build.atlassian.net/wiki/spaces/PM/pages/229635/Cost+And+Plan+Strategy+Breakdown|https://nomi-build.atlassian.net/wiki/spaces/PM/pages/229635/Cost+And+Plan+Strategy+Breakdown|smart-link]',
		);
		expect(linked).toContain('[Cost And Plan Strategy Breakdown](https://nomi-build.atlassian.net/wiki/spaces/PM/pages/229635/Cost+And+Plan+Strategy+Breakdown)');
	});
});

describe('project & drive helpers', () => {
	it('normalizes project keys and parses Jira dates', () => {
		expect(normalizeProjectKey(' Mobile-App ')).toBe('MOBILEAPP');
		expect(parseJiraDate('07/Feb/27 12:00 AM')).toBe('2027-02-07');
		expect(parseJiraDate('2026-12-15')).toBe('2026-12-15');
	});

	it('detects Google Docs, Sheets, Slides, Drive folders, Figma, and GitHub links', () => {
		expect(detectFileKind('https://docs.google.com/document/d/1AbCdEfGhIjKlMnOpQrSt/edit')).toBe('gdoc');
		expect(detectFileKind('https://docs.google.com/spreadsheets/d/1AbCdEfGhIjKlMnOpQrSt/edit')).toBe('gsheet');
		expect(detectFileKind('https://docs.google.com/presentation/d/1AbCdEfGhIjKlMnOpQrSt/edit')).toBe('gslide');
		expect(detectFileKind('https://drive.google.com/drive/folders/1AbCdEfGhIjKlMnOpQrSt')).toBe('gfolder');
		expect(detectFileKind('https://www.figma.com/design/abc/Nomi')).toBe('figma');
		expect(detectFileKind('https://github.com/triandamai/nomi-v2/pull/480')).toBe('github');
		expect(extractDriveFileId('https://docs.google.com/document/d/1AbCdEfGhIjKlMnOpQrSt/edit')).toBe('1AbCdEfGhIjKlMnOpQrSt');
	});

	it('extracts @mentions for active teammates', () => {
		const members: Member[] = [
			{ id: 1, name: 'Mario', email: 'mario@nomi.build', isFounder: true, active: true, hasAccount: true, canEditWiki: true },
			{ id: 2, name: 'Trian', email: 'trian@nomi.build', isFounder: true, active: true, hasAccount: true, canEditWiki: true },
		];
		const hits = extractMentions('Hey @mario please check with @Trian before release', members);
		expect(hits.map((m) => m.id)).toEqual([1, 2]);
	});

	it('filters and sorts issues accurately', () => {
		const base: Issue = {
			id: 1, projectId: 1, number: 1, key: 'KAN-1', type: 'task', parentId: null, sprintId: null,
			title: 'Waitlist UI', description: '', status: 'todo', priority: 'low', assigneeId: 1, reporterId: 1,
			startDate: null, dueDate: '2026-12-10', estimate: '', recur: '', labels: ['PD'],
			githubBranch: '', githubPrUrl: '', githubPrNumber: null, githubPrState: '', githubPrTitle: '', agentName: '', agentState: '', agentNote: '', agentUpdatedAt: null, wikiSlug: '', releaseTag: '', favoritedBy: [],
			blockedByIds: [], commentCount: 0, fileCount: 0, archived: false, position: 0,
			createdAt: '2026-12-01T00:00:00Z', updatedAt: '2026-12-01T00:00:00Z', completedAt: null,
		};
		const urgent: Issue = { ...base, id: 2, number: 2, key: 'KAN-2', title: 'Fix export font', priority: 'urgent', labels: ['SWE'], dueDate: '2026-12-05' };
		const filtered = filterIssues([base, urgent], { label: ['SWE'] }, '2026-12-07');
		expect(filtered.map((i) => i.key)).toEqual(['KAN-2']);
		const sorted = sortIssues([base, urgent], 'priority');
		expect(sorted.map((i) => i.key)).toEqual(['KAN-2', 'KAN-1']);
	});

	it('generates clean git branch slugs and extracts issue keys from PR text', () => {
		expect(suggestGitBranch('KAN-44', '[PD] Prune & Consolidate 128-Skill Library', 'task')).toBe(
			'feat/kan-44-prune-consolidate-128-skill-library',
		);
		expect(suggestGitBranch('KAN-47', 'Fix Export Fonts', 'bug')).toBe('fix/kan-47-fix-export-fonts');
		expect(extractIssueKeys('feat/kan-44-skills Fixes KAN-47 and refs kan-44')).toEqual(['KAN-44', 'KAN-47']);
		expect(isClosingReference('Closes KAN-44', 'KAN-44')).toBe(true);
		expect(isClosingReference('Mentions KAN-44', 'KAN-44')).toBe(false);
	});
});
