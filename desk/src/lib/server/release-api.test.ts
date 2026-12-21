import { describe, expect, it } from 'vitest';
import { GitHubError } from './github';
import { GITHUB_REFUSED_STATUS, releaseErrors } from './release-api';

const CLOUDFLARE_REPLACED_STATUSES = [502, 504];

describe('releaseErrors', () => {
	it('passes a GitHub refusal through with a status Cloudflare shows as sent', async () => {
		const res = await releaseErrors(async () => {
			throw new GitHubError(403, 'Resource not accessible by personal access token');
		});
		expect(res.status).toBe(GITHUB_REFUSED_STATUS);
		expect(CLOUDFLARE_REPLACED_STATUSES).not.toContain(res.status);
		expect(await res.json()).toEqual({ message: 'GitHub said: Resource not accessible by personal access token' });
	});

	it('returns 429 with retry-after when GitHub rate limits requests', async () => {
		const resetAt = Date.now() + 120_000;
		const res = await releaseErrors(async () => {
			throw new GitHubError(403, 'GitHub API rate limit reached. Try again in 2 min (at 16:20 UTC).', { rateLimited: true, resetAt });
		});
		expect(res.status).toBe(429);
		expect(Number(res.headers.get('retry-after'))).toBeGreaterThan(0);
		expect(await res.json()).toEqual({
			message: 'GitHub API rate limit reached. Try again in 2 min (at 16:20 UTC).',
			rateLimited: true,
			resetAt,
		});
	});
});
