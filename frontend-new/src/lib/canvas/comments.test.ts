import { describe, expect, it } from 'vitest';
import { aboutComment, commentThreads, readPin, type PreviewComment } from './comments';

const comment = (patch: Partial<PreviewComment> = {}): PreviewComment => ({
	id: 'c1',
	project_id: 'p1',
	parent_id: null,
	author_id: 'u1',
	author_name: 'Maya',
	route_path: '/menu',
	selector: null,
	design_id: null,
	x_pct: 42.5,
	y_pct: 18.2,
	body: 'Bigger title',
	status: 'open',
	resolved_by: null,
	resolved_at: null,
	created_at: '2026-12-18T10:00:00Z',
	...patch,
});

describe('comments on the app', () => {
	it('puts replies under the comment they answer, oldest first, only for the page shown', () => {
		const threads = commentThreads(
			[
				comment({ id: 'c3', created_at: '2026-12-19T10:00:00Z' }),
				comment({ id: 'r2', parent_id: 'c1', created_at: '2026-12-18T12:00:00Z' }),
				comment({ id: 'r1', parent_id: 'c1', created_at: '2026-12-18T11:00:00Z' }),
				comment(),
				comment({ id: 'c4', route_path: '/' }),
			],
			'/menu/?table=4',
		);
		expect(threads.map(({ number, root, replies }) => [number, root.id, replies.map((reply) => reply.id)])).toEqual([
			[1, 'c1', ['r1', 'r2']],
			[2, 'c3', []],
		]);
	});

	it('tells Koda the whole conversation', () => {
		const [thread] = commentThreads([comment(), comment({ id: 'r1', parent_id: 'c1', author_name: null, body: ' Agreed ' })], '/menu');
		expect(aboutComment(thread)).toBe('Comment 1 on /menu: Bigger title\nTeammate replied: Agreed');
	});

	it('reads a pin, kept inside the page', () => {
		expect(readPin({ type: 'nomi:comment-pin', routePath: '/menu?x=1', xPct: 120, yPct: 40.123, selector: 'main > h1', designId: '' })).toEqual({ page: '/menu', x: 100, y: 40.12, selector: 'main > h1', designId: null });
		expect(readPin({ type: 'nomi:comment-pin', xPct: 'left', yPct: 1 })).toBeNull();
		expect(readPin({ type: 'nomi:other', xPct: 1, yPct: 1 })).toBeNull();
	});
});
