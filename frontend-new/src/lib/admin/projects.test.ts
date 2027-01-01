import { describe, expect, it } from 'vitest';
import type { AdminProject } from './api';
import { PROJECT_LOGS, issueSummary, phaseLabel, projectTab, projectTabs, providerLabel, sandboxSummary } from './projects';

const project = (over: Partial<AdminProject>): AdminProject => ({
	id: 'p1',
	org_id: 'o1',
	name: 'warung-kopi-menu',
	owner_email: 'budi@contoh.id',
	workspace: 'Warung Budi',
	runtime: 'sandbox',
	created_at: '2026-11-01T00:00:00Z',
	sandbox_phase: null,
	sandbox_records: 0,
	open_issues: 0,
	issues: 0,
	...over,
});

describe('admin projects', () => {
	it('says when a project never had a sandbox, and how many it has had', () => {
		expect(sandboxSummary(project({}))).toBe('No sandbox');
		expect(sandboxSummary(project({ sandbox_records: 3, sandbox_phase: 'running' }))).toBe('1 active · 3 records');
		expect(sandboxSummary(project({ sandbox_records: 1, sandbox_phase: 'stopped' }))).toBe('0 active · 1 record');
	});

	it('names who runs a sandbox, and shows an unknown one as it is', () => {
		expect(['fly', 'boat', 'nirvana', 'other'].map(providerLabel)).toEqual(['Fly.io Sprites', 'boat.dev', 'Nirvana', 'other']);
	});

	it('counts open issues', () => {
		expect(issueSummary(project({}))).toBe('No issues');
		expect(issueSummary(project({ issues: 4 }))).toBe('No open issues');
		expect(issueSummary(project({ issues: 4, open_issues: 1 }))).toBe('1 open issue');
		expect(issueSummary(project({ issues: 4, open_issues: 3 }))).toBe('3 open issues');
	});

	it('names a phase, an unknown one as idle', () => {
		expect(phaseLabel('waking')).toBe('Waking up');
		expect(phaseLabel('nope' as never)).toBe('Idle');
	});

	it('opens one project on a tab, and on its issues when the logs are not someone’s to read', () => {
		expect(projectTab(null, true)).toBe('sandbox');
		expect(projectTab('crew', true)).toBe('crew');
		expect(projectTab('nope', true)).toBe('sandbox');
		expect(projectTab('crew', false)).toBe('issues');
		expect(projectTab(null, false)).toBe('issues');
		expect(PROJECT_LOGS).toEqual({ sandbox: 'sandboxes', crew: 'turns', builds: 'builds', deployments: 'deployments' });
	});

	it('names each tab, with Crew for the crew’s turns', () => {
		expect(projectTabs(true).map((tab) => [tab.id, tab.label])).toEqual([
			['sandbox', 'Sandbox'],
			['crew', 'Crew'],
			['builds', 'Builds'],
			['deployments', 'Deployments'],
			['issues', 'Issues'],
		]);
		expect(projectTabs(false).map((tab) => tab.id)).toEqual(['issues']);
	});
});
