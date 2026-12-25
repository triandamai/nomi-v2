import { afterEach, describe, expect, it, vi } from 'vitest';
import { closeLink, loadSharing, makeLink } from './share';

const link = { id: 's1', url: 'https://ab.cobain.app/', created_at: '2026-12-25T03:00:00Z', expires_at: '2027-01-01T03:00:00Z' };
const answers = (body: unknown, status = 200) => vi.spyOn(globalThis, 'fetch').mockImplementation(async () => new Response(body === null ? null : JSON.stringify(body), { status }));

describe('sharing an app to try', () => {
	afterEach(() => vi.restoreAllMocks());

	it('makes a link, and says why when it can’t', async () => {
		const asked = answers(link, 201);
		expect(await makeLink('p1')).toEqual({ link });
		expect(asked).toHaveBeenCalledWith('/projects/p1/preview-shares', { method: 'POST' });
		answers({ error: 'closed_by_staff' }, 403);
		expect(await makeLink('p1')).toEqual({ refused: 'closed_by_staff' });
		answers(null, 500);
		expect(await makeLink('p1')).toEqual({ refused: 'failed' });
		vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('offline'));
		expect(await makeLink('p1')).toEqual({ refused: 'failed' });
	});

	it('a link that is already gone counts as off', async () => {
		answers(null, 204);
		expect(await closeLink('p1', 's1')).toBe(true);
		answers(null, 404);
		expect(await closeLink('p1', 's1')).toBe(true);
		answers(null, 500);
		expect(await closeLink('p1', 's1')).toBe(false);
	});

	it('knows nothing about sharing when the server doesn’t say', async () => {
		answers({ available: true, shares: [link], closed_by: null });
		expect((await loadSharing('p1'))?.available).toBe(true);
		answers(null, 403);
		expect(await loadSharing('p1')).toBeNull();
	});
});
