import { describe, expect, it } from 'vitest';
import { canApprove, canPublish, validApprovals } from './release-rules';
import type { Approval } from './types';

const base = { environment: 'production' as const, branch: 'release/0.2.0', createdBy: 1, commitSha: 'abc', approvals: [] as Approval[] };
const a = (userId: number, commitSha = 'abc') => ({ userId, name: 'Brama', commitSha, at: '2026-12-04T07:05:00Z' });

describe('canApprove', () => {
	it('creator cannot approve', () => expect(canApprove(base, 1)).toBe('You created this release, so two other people approve it.'));
	it('no double approval', () => expect(canApprove({ ...base, approvals: [a(2)] }, 2)).toBe('You already approved this commit.'));
	it('allows approving again after the commit changed', () => expect(canApprove({ ...base, approvals: [a(2, 'old')] }, 2)).toBeNull());
	it('allows another person', () => expect(canApprove(base, 2)).toBeNull());
	it('refuses staging', () => expect(canApprove({ ...base, environment: 'staging' }, 2)).toBe('Staging releases don’t need approvals.'));
	it('refuses a published release', () => expect(canApprove({ ...base, status: 'published' }, 2)).toBe('This release is already published.'));
});

describe('validApprovals', () => {
	it('stale approvals do not count', () => expect(validApprovals({ ...base, approvals: [a(2, 'old'), a(3)] })).toHaveLength(1));
	it('creator approvals do not count', () => expect(validApprovals({ ...base, approvals: [a(1), a(3)] })).toHaveLength(1));
});

describe('canPublish', () => {
	it('needs two', () => expect(canPublish({ ...base, approvals: [a(2)] }, 'abc')).toBe('Needs 2 approvals from other people. 1 so far.'));
	it('refuses a moved head', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'def1234ff')).toBe('release/0.2.0 moved to def1234. Use latest commit first.'));
	it('publishable', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'abc')).toBeNull());
	it('staging skips approvals', () => expect(canPublish({ ...base, environment: 'staging', branch: 'staging/0.2.0' }, 'abc')).toBeNull());
	it('staging still checks the head', () => expect(canPublish({ ...base, environment: 'staging', branch: 'staging/0.2.0' }, 'def1234ff')).toBe('staging/0.2.0 moved to def1234. Use latest commit first.'));
	it('refuses a published release', () => expect(canPublish({ ...base, status: 'published', approvals: [a(2), a(3)] }, 'abc')).toBe('This release is already published.'));
});
