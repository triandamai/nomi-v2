import { describe, expect, it, vi } from 'vitest';
import { approveVersion } from './studioApprove';

describe('approving a version in a studio', () => {
	it('posts the version to the chat’s approval and says whether it was kept', async () => {
		const fetcher = vi.fn(async () => new Response('{}', { status: 200 }));
		expect(await approveVersion('s 1', 3, fetcher as never)).toBe(true);
		expect(fetcher).toHaveBeenCalledWith('/chat/s%201/api/design/approval', { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{"version":3}' });
		expect(await approveVersion('s1', 3, (async () => new Response('', { status: 409 })) as never)).toBe(false);
		expect(await approveVersion('s1', 3, (async () => { throw new Error('offline'); }) as never)).toBe(false);
	});
});
