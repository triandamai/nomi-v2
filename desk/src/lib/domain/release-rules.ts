import type { Approval, Release, ReleaseStatus } from './types';

export const REQUIRED_APPROVALS = 2;
const SHORT_SHA_LENGTH = 7;

/** [ctoEmail] holds one email, or several separated by commas. */
export type Leaders = { founderEmail: string; ctoEmail: string };

type Approvable = Pick<Release, 'environment' | 'createdBy' | 'commitSha' | 'approvals'> & { status?: ReleaseStatus };
type Publishable = Pick<Release, 'environment' | 'branch' | 'createdBy' | 'createdByEmail' | 'commitSha' | 'approvals'> & { status?: ReleaseStatus };

const sameEmail = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

const ctoEmails = (leaders: Leaders) => leaders.ctoEmail.split(',').filter((email) => email.trim());

export function leadersProblem(leaders: Leaders): string | null {
	const missing = [!leaders.founderEmail.trim() && 'DESK_FOUNDER_EMAIL', !ctoEmails(leaders).length && 'DESK_CTO_EMAIL'].filter(Boolean);
	return missing.length ? `Set ${missing.join(' and ')} on the server to publish to production.` : null;
}

const isFounder = (email: string, leaders: Leaders) => sameEmail(email, leaders.founderEmail);
const isLead = (email: string, leaders: Leaders) => isFounder(email, leaders) || ctoEmails(leaders).some((cto) => sameEmail(email, cto));

export function validApprovals(r: Pick<Release, 'createdBy' | 'commitSha' | 'approvals'>): Approval[] {
	return r.approvals.filter((a) => a.commitSha === r.commitSha && a.userId !== r.createdBy);
}

export function approvalsMissing(r: Publishable, leaders: Leaders): string | null {
	const problem = leadersProblem(leaders);
	if (problem) return problem;
	const valid = validApprovals(r);
	if (isFounder(r.createdByEmail, leaders)) {
		return valid.length < REQUIRED_APPROVALS ? `Needs ${REQUIRED_APPROVALS} approvals from other people. ${valid.length} so far.` : null;
	}
	const leads = valid.filter((a) => isLead(a.email, leaders));
	const coFounders = valid.filter((a) => a.coFounder || isLead(a.email, leaders));
	if (leads.some((lead) => coFounders.some((c) => c.userId !== lead.userId))) return null;
	if (!leads.length && !coFounders.length) return 'Needs approvals from the founder or CTO and from a co-founder.';
	if (!leads.length) return 'Needs an approval from the founder or CTO.';
	return 'Needs an approval from a co-founder too.';
}

export function canApprove(r: Approvable, userId: number): string | null {
	if (r.status && r.status !== 'draft') return 'This release is already published.';
	if (r.environment === 'staging') return 'Staging releases don’t need approvals.';
	if (r.createdBy === userId) return 'You created this release, so two other people approve it.';
	if (r.approvals.some((a) => a.userId === userId && a.commitSha === r.commitSha)) return 'You already approved this commit.';
	return null;
}

/** Whether [email] is the founder's or a CTO's. They publish production without approvals. */
export const isLeader = (email: string | null | undefined, leaders: Leaders): boolean => !!email?.trim() && !leadersProblem(leaders) && isLead(email, leaders);

export function canPublish(r: Publishable, headSha: string, leaders: Leaders, publisherEmail?: string): string | null {
	if (r.status && r.status !== 'draft') return 'This release is already published.';
	if (headSha !== r.commitSha) return `${r.branch} moved to ${headSha.slice(0, SHORT_SHA_LENGTH)}. Use latest commit first.`;
	if (r.environment === 'staging') return null;
	if (isLeader(publisherEmail, leaders)) return null;
	return approvalsMissing(r, leaders);
}
