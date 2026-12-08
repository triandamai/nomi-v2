import { describe, expect, it } from 'vitest';
import { parseIssueCreate, parseIssuePatch, parseMilestonePatch, parseProjectCreate, parseProjectPatch, parseSprint, parseSprintPatch, parseTeamPatch } from './projects-validate';

describe('optional project fields may be left out', () => {
	it('creates a project from the new-project form, which sends no start date', () => {
		const r = parseProjectCreate({ name: 'Mobile App', key: 'MOB', color: 'violet', icon: 'rocket', isPrivate: false, teamId: null, leadId: 3, dueDate: null });
		expect(r.ok).toBe(true);
		if (r.ok) expect(r.data).toMatchObject({ key: 'MOB', teamId: null, leadId: 3, startDate: null, dueDate: null });
	});

	it('creates a project from just a name and key', () => {
		const r = parseProjectCreate({ name: 'Mobile App', key: 'MOB' });
		expect(r.ok).toBe(true);
		if (r.ok) expect(r.data).toMatchObject({ teamId: null, leadId: null, startDate: null, dueDate: null });
	});

	it('creates an issue from just a project and title', () => {
		const r = parseIssueCreate({ projectId: 1, title: 'Retry failed checkout payments' });
		expect(r.ok).toBe(true);
		if (r.ok) expect(r.data).toMatchObject({ assigneeId: null, parentId: null, sprintId: null, startDate: null, dueDate: null });
	});

	it('creates an issue from the new-issue form, which sends no start date', () => {
		const r = parseIssueCreate({ projectId: 1, type: 'task', parentId: null, sprintId: null, title: 'Retry failed checkout payments', description: '', status: 'todo', priority: 'medium', assigneeId: 1, dueDate: null, estimate: '', labels: [] });
		expect(r.ok).toBe(true);
		if (r.ok) expect(r.data.startDate).toBeNull();
	});

	it('still rejects a malformed date', () => {
		expect(parseProjectCreate({ name: 'Mobile App', key: 'MOB', dueDate: '26 Jul 2026' }).ok).toBe(false);
	});

	it('creates a sprint without dates', () => {
		expect(parseSprint({ name: 'Sprint 12' }).ok).toBe(true);
	});
});

describe('an edit changes only the fields it sends', () => {
	it('renaming an issue leaves its status, priority, labels and description alone', () => {
		const r = parseIssuePatch({ title: 'Retry failed checkout payments (v2)' });
		expect(r).toEqual({ ok: true, data: { title: 'Retry failed checkout payments (v2)' } });
	});

	it('changing an issue priority sends only the priority', () => {
		expect(parseIssuePatch({ priority: 'high' })).toEqual({ ok: true, data: { priority: 'high' } });
	});

	it('clearing an assignee still sends null', () => {
		expect(parseIssuePatch({ assigneeId: null })).toEqual({ ok: true, data: { assigneeId: null } });
	});

	it('renaming a project leaves its status, colour, icon and privacy alone', () => {
		expect(parseProjectPatch({ name: 'Mobile App v2' })).toEqual({ ok: true, data: { name: 'Mobile App v2' } });
	});

	it('renaming a sprint leaves its goal and status alone', () => {
		expect(parseSprintPatch({ name: 'Sprint 13' })).toEqual({ ok: true, data: { name: 'Sprint 13' } });
	});

	it('renaming a team keeps its members, icon and description', () => {
		expect(parseTeamPatch({ name: 'Growth' })).toEqual({ ok: true, data: { name: 'Growth' } });
	});

	it('renaming a milestone keeps its due date and done state', () => {
		expect(parseMilestonePatch({ name: 'Go Live' })).toEqual({ ok: true, data: { name: 'Go Live' } });
		expect(parseMilestonePatch({ status: 'done' })).toEqual({ ok: true, data: { status: 'done' } });
	});

	it('still validates what an edit sends', () => {
		expect(parseIssuePatch({ status: 'shipped' }).ok).toBe(false);
		expect(parseIssuePatch({ title: '' }).ok).toBe(false);
	});
});
