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
});
