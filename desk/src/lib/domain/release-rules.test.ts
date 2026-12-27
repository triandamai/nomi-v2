import { describe, expect, it } from 'vitest';
import { canApprove, canPublish, validApprovals, type Leaders } from './release-rules';
import type { Approval } from './types';

const leaders: Leaders = { founderEmail: 'mario@nomi.build', ctoEmail: 'Trian@nomi.build' };
const base = { environment: 'production' as const, branch: 'release/0.2.0', createdBy: 1, createdByEmail: 'mario@nomi.build', commitSha: 'abc', approvals: [] as Approval[] };
const a = (userId: number, commitSha = 'abc') => ({ userId, name: 'Brama', email: `user${userId}@nomi.build`, coFounder: false, commitSha, at: '2026-12-04T07:05:00Z' });
const person = (userId: number, email: string, coFounder: boolean): Approval => ({ ...a(userId), email, coFounder });
const mario = person(1, 'mario@nomi.build', true);
const trian = person(2, 'trian@nomi.build', true);
const brama = person(3, 'brama@nomi.build', true);
const alfi = person(4, 'alfi@nomi.build', false);
const azdi = person(5, 'azdi@nomi.build', false);
const byBrama = { ...base, createdBy: 3, createdByEmail: 'brama@nomi.build' };
const byAzdi = { ...base, createdBy: 5, createdByEmail: 'azdi@nomi.build' };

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
	it('needs two', () => expect(canPublish({ ...base, approvals: [a(2)] }, 'abc', leaders)).toBe('Needs 2 approvals from other people. 1 so far.'));
	it('refuses a moved head', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'def1234ff', leaders)).toBe('release/0.2.0 moved to def1234. Use latest commit first.'));
	it('the founder’s release takes any two other people', () => expect(canPublish({ ...base, approvals: [a(2), a(3)] }, 'abc', leaders)).toBeNull());
	it('staging skips approvals', () => expect(canPublish({ ...base, environment: 'staging', branch: 'staging/0.2.0' }, 'abc', leaders)).toBeNull());
	it('staging still checks the head', () => expect(canPublish({ ...base, environment: 'staging', branch: 'staging/0.2.0' }, 'def1234ff', leaders)).toBe('staging/0.2.0 moved to def1234. Use latest commit first.'));
	it('refuses a published release', () => expect(canPublish({ ...base, status: 'published', approvals: [a(2), a(3)] }, 'abc', leaders)).toBe('This release is already published.'));
});

describe('canPublish when someone other than the founder created it', () => {
	it('takes the CTO and a co-founder', () => expect(canPublish({ ...byAzdi, approvals: [trian, brama] }, 'abc', leaders)).toBeNull());
	it('takes the founder and the CTO', () => expect(canPublish({ ...byBrama, approvals: [mario, trian] }, 'abc', leaders)).toBeNull());
	it('matches leader emails in any case', () => expect(canPublish({ ...byAzdi, approvals: [{ ...trian, email: 'TRIAN@nomi.build' }, brama] }, 'abc', leaders)).toBeNull());
	it('refuses two people outside the founders', () => expect(canPublish({ ...byBrama, approvals: [alfi, azdi] }, 'abc', leaders)).toBe('Needs approvals from the founder or CTO and from a co-founder.'));
	it('refuses co-founders without the founder or CTO', () => expect(canPublish({ ...byAzdi, approvals: [brama, alfi] }, 'abc', leaders)).toBe('Needs an approval from the founder or CTO.'));
	it('refuses the founder with someone outside the founders', () => expect(canPublish({ ...byBrama, approvals: [mario, alfi] }, 'abc', leaders)).toBe('Needs an approval from a co-founder too.'));
	it('refuses the CTO alone', () => expect(canPublish({ ...byAzdi, approvals: [trian] }, 'abc', leaders)).toBe('Needs an approval from a co-founder too.'));
	it('ignores the creator’s own approval', () => expect(canPublish({ ...byBrama, approvals: [person(3, 'brama@nomi.build', true), trian] }, 'abc', leaders)).toBe('Needs an approval from a co-founder too.'));
	it('applies to the CTO’s own release', () => expect(canPublish({ ...base, createdBy: 2, createdByEmail: 'trian@nomi.build', approvals: [brama, alfi] }, 'abc', leaders)).toBe('Needs an approval from the founder or CTO.'));
});

describe('canPublish without the founder and CTO configured', () => {
	it('names both variables', () => expect(canPublish({ ...base, approvals: [trian, brama] }, 'abc', { founderEmail: '', ctoEmail: ' ' })).toBe('Set DESK_FOUNDER_EMAIL and DESK_CTO_EMAIL on the server to publish to production.'));
	it('names the missing one', () => expect(canPublish({ ...byAzdi, approvals: [trian, brama] }, 'abc', { ...leaders, ctoEmail: '' })).toBe('Set DESK_CTO_EMAIL on the server to publish to production.'));
	it('leaves staging alone', () => expect(canPublish({ ...base, environment: 'staging', branch: 'staging/0.2.0' }, 'abc', { founderEmail: '', ctoEmail: '' })).toBeNull());
});

describe('canPublish when the founder or CTO publishes', () => {
	it('lets the founder publish without approvals', () => expect(canPublish(base, 'abc', leaders, 'mario@nomi.build')).toBeNull());
	it('lets the CTO publish someone else’s release without approvals', () => expect(canPublish(byAzdi, 'abc', leaders, 'TRIAN@nomi.build')).toBeNull());
	it('still checks the head', () => expect(canPublish(byAzdi, 'def1234ff', leaders, 'mario@nomi.build')).toBe('release/0.2.0 moved to def1234. Use latest commit first.'));
	it('still needs approvals for anyone else', () => expect(canPublish(byAzdi, 'abc', leaders, 'brama@nomi.build')).toBe('Needs approvals from the founder or CTO and from a co-founder.'));
	it('still needs both variables set', () => expect(canPublish(byAzdi, 'abc', { ...leaders, ctoEmail: '' }, 'mario@nomi.build')).toBe('Set DESK_CTO_EMAIL on the server to publish to production.'));
});

describe('canPublish with several CTOs', () => {
	const several: Leaders = { ...leaders, ctoEmail: 'Trian@nomi.build, azdi@nomi.build,' };
	it('lets every CTO publish without approvals', () => {
		expect(canPublish(byBrama, 'abc', several, 'trian@nomi.build')).toBeNull();
		expect(canPublish(byBrama, 'abc', several, 'AZDI@nomi.build')).toBeNull();
	});
	it('takes any CTO and a co-founder', () => expect(canPublish({ ...base, createdBy: 4, createdByEmail: 'alfi@nomi.build', approvals: [azdi, brama] }, 'abc', several)).toBeNull());
	it('still needs approvals for anyone else', () => expect(canPublish(byBrama, 'abc', several, 'alfi@nomi.build')).toBe('Needs approvals from the founder or CTO and from a co-founder.'));
	it('never takes the whole list or part of an email for a person', () => {
		expect(canPublish(byBrama, 'abc', several, several.ctoEmail)).not.toBeNull();
		expect(canPublish(byBrama, 'abc', several, 'di@nomi.build')).not.toBeNull();
	});
	it('counts a list without any email as not set', () => expect(canPublish(byAzdi, 'abc', { ...leaders, ctoEmail: ' , ' }, 'mario@nomi.build')).toBe('Set DESK_CTO_EMAIL on the server to publish to production.'));
});
