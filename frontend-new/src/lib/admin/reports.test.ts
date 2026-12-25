import { describe, expect, it } from 'vitest';
import type { AppReport } from './api';
import { reportedApps } from './reports';

const report = (id: string, share_id: string, over: Partial<AppReport> = {}): AppReport => ({ id, share_id, project_id: 'p1', project: 'Kasir', reason: 'spam', open: true, created_at: `2026-12-2${id}T03:00:00Z`, ...over });

describe('reportedApps', () => {
	it('is one row per link, the ones still open first', () => {
		const rows = reportedApps([report('5', 's2', { open: false, project: 'Toko' }), report('4', 's1'), report('3', 's1', { reason: 'illegal' }), report('2', 's1')]);
		expect(rows).toEqual([
			{ share: 's1', projectId: 'p1', project: 'Kasir', open: true, count: 3, last: '2026-12-24T03:00:00Z', reasons: ['spam', 'illegal'] },
			{ share: 's2', projectId: 'p1', project: 'Toko', open: false, count: 1, last: '2026-12-25T03:00:00Z', reasons: ['spam'] },
		]);
	});
});
