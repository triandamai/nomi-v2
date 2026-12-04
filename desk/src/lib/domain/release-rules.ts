import type { Approval, Release, ReleaseStatus } from './types';

export const REQUIRED_APPROVALS = 2;
const SHORT_SHA_LENGTH = 7;

type Approvable = Pick<Release, 'environment' | 'createdBy' | 'commitSha' | 'approvals'> & { status?: ReleaseStatus };

export function validApprovals(r: Pick<Release, 'createdBy' | 'commitSha' | 'approvals'>): Approval[] {
	return r.approvals.filter((a) => a.commitSha === r.commitSha && a.userId !== r.createdBy);
}

export function canApprove(r: Approvable, userId: number): string | null {
	if (r.status && r.status !== 'draft') return 'This release is already published.';
	if (r.environment === 'staging') return 'Staging releases don’t need approvals.';
	if (r.createdBy === userId) return 'You created this release, so two other people approve it.';
	if (r.approvals.some((a) => a.userId === userId && a.commitSha === r.commitSha)) return 'You already approved this commit.';
	return null;
}

export function canPublish(r: Pick<Release, 'environment' | 'branch' | 'createdBy' | 'commitSha' | 'approvals'> & { status?: ReleaseStatus }, headSha: string): string | null {
	if (r.status && r.status !== 'draft') return 'This release is already published.';
	if (headSha !== r.commitSha) return `${r.branch} moved to ${headSha.slice(0, SHORT_SHA_LENGTH)}. Use latest commit first.`;
	if (r.environment === 'staging') return null;
	const count = validApprovals(r).length;
	if (count < REQUIRED_APPROVALS) return `Needs ${REQUIRED_APPROVALS} approvals from other people. ${count} so far.`;
	return null;
}
