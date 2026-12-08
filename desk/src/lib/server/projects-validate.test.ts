import { describe, expect, it } from 'vitest';
import { parseIssueCreate, parseProjectCreate, parseSprint } from './projects-validate';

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

	it('still rejects a malformed date', () => {
		expect(parseProjectCreate({ name: 'Mobile App', key: 'MOB', dueDate: '26 Jul 2026' }).ok).toBe(false);
	});

	it('creates a sprint without dates', () => {
		expect(parseSprint({ name: 'Sprint 12' }).ok).toBe(true);
	});
});
