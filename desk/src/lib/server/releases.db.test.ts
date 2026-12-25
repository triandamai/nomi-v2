import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import type { Pipeline, ReleaseAsset, User } from '$lib/domain/types';
import { GitHubError, type GitHub } from './github';

const url = process.env.DESK_TEST_DATABASE_URL;
const suite = url ? describe : describe.skip;

const MAIN_SHA = 'a1b2c3d4e5f6a7b8c9d0';
const STAGING_SHA = 'f0e1d2c3b4a5968778695';
const MOVED_SHA = '9988776655443322110a';
const RUN_ID = 7311;

function fakeGitHub() {
	const calls = { createRef: 0, upsertRelease: 0, generateNotes: 0 };
	const published: { tag: string; environment: string; category: string; makeLatest: string }[] = [];
	const state = {
		tags: ['v0.1.8', 'v0.1.9-staging1', 'v0.1.9'] as string[],
		branches: new Map<string, string>([['main', MAIN_SHA]]),
		tagRefs: new Map<string, string>(),
		failUpsert: false,
		assets: [] as ReleaseAsset[],
		failCi: false,
		failHead: false,
		failBranchRef: false,
		run: { found: false } as Pipeline,
	};
	const gh: GitHub = {
		async listTags() {
			return [...state.tags];
		},
		async listBranches() {
			return [...state.branches.entries()]
				.filter(([name]) => name.startsWith('staging/') || name.startsWith('release/'))
				.map(([name, sha]) => ({ name, sha }));
		},
		async branchHead(name) {
			if (state.failHead) throw new GitHubError(502, 'Server Error');
			const sha = state.branches.get(name);
			return sha ? { sha, message: `Merge work into ${name}` } : null;
		},
		async commitSummary(sha) {
			return { sha, message: `Commit ${sha.slice(0, 7)}` };
		},
		async ciState() {
			if (state.failCi) throw new GitHubError(403, 'Resource not accessible by personal access token');
			return 'success';
		},
		async createRef(ref, sha) {
			calls.createRef++;
			await new Promise((resolve) => setTimeout(resolve, 20));
			if (ref.startsWith('refs/heads/')) {
				if (state.failBranchRef) throw new GitHubError(502, 'Server Error');
				state.branches.set(ref.slice('refs/heads/'.length), sha);
			} else {
				const tag = ref.slice('refs/tags/'.length);
				state.tagRefs.set(tag, sha);
				state.tags.push(tag);
			}
		},
		async refSha(ref) {
			if (ref.startsWith('refs/heads/')) return state.branches.get(ref.slice('refs/heads/'.length)) ?? null;
			return state.tagRefs.get(ref.slice('refs/tags/'.length)) ?? null;
		},
		async generateNotes(tag, sha, previous) {
			calls.generateNotes++;
			return `## ${tag}\n\nChanges since ${previous ?? 'the start'} at ${sha.slice(0, 7)}`;
		},
		async upsertRelease(tag, _notes, environment, category) {
			calls.upsertRelease++;
			published.push({ tag, environment, category, makeLatest: environment === 'staging' || category !== 'platform' ? 'false' : 'true' });
			if (state.failUpsert) throw new GitHubError(502, 'Server Error');
			return { url: `https://github.com/triandamai/nomi-v2/releases/tag/${tag}` };
		},
		async findRun() {
			return state.run;
		},
		async releaseAssets() {
			return state.assets;
		},
	};
	return { gh, calls, state, published };
}

suite('releases', () => {
	let releases: typeof import('./releases');
	let db: typeof import('./db');
	let trian: User;
	let brama: User;
	let herry: User;

	async function seedUser(name: string, role: User['role']): Promise<User> {
		const [r] = await db.sql()`
			INSERT INTO users (email, name, password_hash, role, member_id)
			VALUES (${`${name.toLowerCase()}@nomi.build`}, ${name}, '!', ${role}, (SELECT id FROM members WHERE name = ${name}))
			RETURNING *`;
		return { id: r.id, email: r.email, name: r.name, role: r.role, memberId: r.member_id, mustReset: false, isFounder: name !== 'Alfi', canEditWiki: role === 'admin' || name !== 'Alfi' };
	}

	beforeAll(async () => {
		const admin = postgres(url!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = url;
		process.env.DESK_FOUNDER_EMAIL = 'trian@nomi.build';
		process.env.DESK_CTO_EMAIL = 'herry@nomi.build';
		db = await import('./db');
		releases = await import('./releases');
		await db.ensureReady();
		trian = await seedUser('Trian', 'admin');
		brama = await seedUser('Brama', 'member');
		herry = await seedUser('Herry', 'member');
	});
	afterAll(async () => db?.closeDb());
	beforeEach(async () => {
		await db.sql()`TRUNCATE releases, release_approvals, branch_events, activity`;
	});

	it('creates a staging branch and logs "Trian cut staging/0.2.0 from main"', async () => {
		const { gh, state } = fakeGitHub();
		const info = await releases.createBranch(gh, 'staging', '0.2.0', 'main', trian);
		expect(info).toMatchObject({ name: 'staging/0.2.0', kind: 'staging', version: '0.2.0', sha: MAIN_SHA, ci: 'success', latestTag: null, nextTag: { tag: 'v0.2.0-staging1', available: true } });
		expect(state.branches.get('staging/0.2.0')).toBe(MAIN_SHA);
		const [event] = await db.sql()`SELECT * FROM branch_events`;
		expect(event).toMatchObject({ branch: 'staging/0.2.0', source: 'main', commit_sha: MAIN_SHA, created_by: trian.id });
		const [entry] = await db.sql()`SELECT * FROM activity`;
		expect(entry).toMatchObject({ actor_id: trian.memberId, summary: 'Trian cut staging/0.2.0 from main', href: '/branches' });
		await expect(releases.createBranch(gh, 'staging', '0.2.0', 'main', trian)).rejects.toThrow('staging/0.2.0 already exists.');
		await expect(releases.createBranch(gh, 'staging', '0.2', 'main', trian)).rejects.toThrow('Use a version like 0.2.0.');
		await expect(releases.createBranch(gh, 'release', '0.2.0', 'develop', trian)).rejects.toThrow('Couldn’t find the branch develop.');
	});

	it('draft tag is v0.2.0-staging1, previous tag v0.1.9-staging1', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		expect(draft).toMatchObject({ environment: 'staging', tag: 'v0.2.0-staging1', previousTag: 'v0.1.9-staging1', commitSha: STAGING_SHA, status: 'draft', createdBy: trian.id, createdByName: 'Trian', approvals: [] });
		expect(draft.notes).toContain('Changes since v0.1.9-staging1');
		expect((await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian)).id).toBe(draft.id);
		expect(calls.generateNotes).toBe(1);
		await expect(releases.createDraft(gh, { category: 'platform', branch: 'main' }, trian)).rejects.toThrow('Pick a staging/ or release/ branch.');
		state.branches.set('release/0.1.9', STAGING_SHA);
		await expect(releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9' }, trian)).rejects.toThrow('v0.1.9 is already released.');
	});

	it('refuses a moved head', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.branches.set('staging/0.2.0', MOVED_SHA);
		await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('staging/0.2.0 moved to 9988776. Use latest commit first.');
		expect(calls.createRef).toBe(0);
		expect((await releases.getRelease(draft.id))!.status).toBe('draft');
	});

	it('retry after tag created', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.failUpsert = true;
		await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('Server Error');
		expect(await releases.getRelease(draft.id)).toMatchObject({ status: 'failed', failure: 'Server Error' });
		expect(state.tagRefs.get('v0.2.0-staging1')).toBe(STAGING_SHA);
		state.failUpsert = false;
		const published = await releases.publish(gh, draft.id, trian);
		expect(published).toMatchObject({ status: 'published', failure: null, publishedBy: trian.id, publishedByName: 'Trian' });
		expect(calls.createRef).toBe(1);
		expect(calls.upsertRelease).toBe(2);
		const [entry] = await db.sql()`SELECT * FROM activity`;
		expect(entry).toMatchObject({ actor_id: trian.memberId, summary: 'Trian released v0.2.0-staging1', href: `/releases/${draft.id}` });
	});

	it('publish twice concurrently', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		const results = await Promise.allSettled([releases.publish(gh, draft.id, trian), releases.publish(gh, draft.id, trian)]);
		expect(results.filter((r) => r.status === 'fulfilled')).toHaveLength(1);
		const rejected = results.filter((r): r is PromiseRejectedResult => r.status === 'rejected');
		expect(rejected).toHaveLength(1);
		expect(rejected[0].reason).toBeInstanceOf(releases.ReleaseRefused);
		expect(rejected[0].reason.message).toBe('v0.2.0-staging1 was just released by Trian.');
		expect(calls.createRef).toBe(1);
	});

	it('refuses a tag that points at another commit', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.tagRefs.set('v0.2.0-staging1', MOVED_SHA);
		await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('v0.2.0-staging1 already points at another commit on GitHub.');
		expect(calls.upsertRelease).toBe(0);
	});

	it('production needs 2 approvals from others, and useLatest clears approvals', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, trian);
		expect(draft).toMatchObject({ environment: 'production', tag: 'v0.2.0', previousTag: 'v0.1.9' });
		await expect(releases.approve(draft.id, trian)).rejects.toThrow('You created this release, so two other people approve it.');
		await releases.approve(draft.id, brama);
		await expect(releases.publish(gh, draft.id, brama)).rejects.toThrow('Needs 2 approvals from other people. 1 so far.');

		state.branches.set('release/0.2.0', MOVED_SHA);
		const latest = await releases.useLatest(gh, draft.id);
		expect(latest).toMatchObject({ commitSha: MOVED_SHA, approvals: [] });
		expect(latest.notes).toContain('9988776');

		await releases.approve(draft.id, brama);
		const approved = await releases.approve(draft.id, herry);
		expect(approved.approvals.map((a) => [a.name, a.commitSha])).toEqual([['Brama', MOVED_SHA], ['Herry', MOVED_SHA]]);
		const published = await releases.publish(gh, draft.id, brama);
		expect(published).toMatchObject({ status: 'published', publishedByName: 'Brama' });
		expect(calls.createRef).toBe(2);
		expect(state.branches.get('staging/0.2.1')).toBe(MOVED_SHA);
		await expect(releases.deleteDraft(draft.id, trian)).rejects.toThrow('This release is already published.');
	});

	it('a co-founder’s production release needs the founder or CTO and another co-founder', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const alfi = await seedUser('Alfi', 'member');
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, brama);
		await releases.approve(draft.id, alfi);
		await releases.approve(draft.id, trian);
		const withContentTeam = (await releases.getRelease(draft.id))!;
		expect(withContentTeam.approvals.map((a) => [a.name, a.email, a.coFounder])).toEqual([['Alfi', 'alfi@nomi.build', false], ['Trian', 'trian@nomi.build', true]]);
		await expect(releases.publish(gh, draft.id, brama)).rejects.toThrow('Needs an approval from a co-founder too.');
		await releases.approve(draft.id, herry);
		expect(await releases.publish(gh, draft.id, brama)).toMatchObject({ status: 'published', createdByEmail: 'brama@nomi.build' });
	});

	it('blocks production until the founder and CTO are configured', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, trian);
		await releases.approve(draft.id, brama);
		await releases.approve(draft.id, herry);
		delete process.env.DESK_CTO_EMAIL;
		try {
			await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('Set DESK_CTO_EMAIL on the server to publish to production.');
		} finally {
			process.env.DESK_CTO_EMAIL = 'herry@nomi.build';
		}
	});

	it('lets the founder or CTO publish any production release without approvals', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const byBramaForFounder = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, brama);
		expect(await releases.publish(gh, byBramaForFounder.id, trian)).toMatchObject({ status: 'published', publishedByName: 'Trian' });

		state.branches.set('release/0.2.1', STAGING_SHA);
		const byBramaForCto = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.1' }, brama);
		expect(await releases.publish(gh, byBramaForCto.id, herry)).toMatchObject({ status: 'published', publishedByName: 'Herry' });
	});

	it('counts only approvals from active users', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, trian);
		await releases.approve(draft.id, brama);
		await releases.approve(draft.id, herry);
		await db.sql()`UPDATE users SET disabled = true WHERE id = ${herry.id}`;
		try {
			expect((await releases.getRelease(draft.id))!.approvals.map((a) => a.name)).toEqual(['Brama']);
			await expect(releases.publish(gh, draft.id, brama)).rejects.toThrow('Needs 2 approvals from other people. 1 so far.');
		} finally {
			await db.sql()`UPDATE users SET disabled = false WHERE id = ${herry.id}`;
		}
	});

	it('resumes a release that failed after its tag was created', async () => {
		for (const [branch, tag] of [['release/0.2.0', 'v0.2.0'], ['staging/0.2.0', 'v0.2.0-staging1']]) {
			const { gh, state, calls } = fakeGitHub();
			state.branches.set(branch, STAGING_SHA);
			const draft = await releases.createDraft(gh, { category: 'platform', branch: branch }, trian);
			if (branch.startsWith('release/')) {
				await releases.approve(draft.id, brama);
				await releases.approve(draft.id, herry);
			}
			state.failUpsert = true;
			await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('Server Error');
			expect(state.tags).toContain(tag);
			const resumed = await releases.createDraft(gh, { category: 'platform', branch: branch }, trian);
			expect(resumed).toMatchObject({ id: draft.id, tag, status: 'failed', failure: 'Server Error' });
			expect(calls.generateNotes).toBe(1);
		}
	});

	it('stores the pipeline run once found', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.run = { found: true, runId: RUN_ID, status: 'in_progress', conclusion: null, url: 'https://github.com/triandamai/nomi-v2/actions/runs/7311', jobs: [] };
		expect(await releases.pipeline(gh, draft.id)).toEqual({ found: false, assets: [] });
		await releases.publish(gh, draft.id, trian);
		expect(await releases.pipeline(gh, draft.id)).toMatchObject({ found: true, runId: RUN_ID });
		expect((await releases.getRelease(draft.id))!.runId).toBe(RUN_ID);
	});

	it('stores the run status and conclusion each time it is polled', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		await releases.publish(gh, draft.id, trian);
		const url = 'https://github.com/triandamai/nomi-v2/actions/runs/7311';
		state.run = { found: true, runId: RUN_ID, status: 'in_progress', conclusion: null, url, jobs: [] };
		await releases.pipeline(gh, draft.id);
		expect(await releases.getRelease(draft.id)).toMatchObject({ runStatus: 'in_progress', runConclusion: null });
		state.run = { found: true, runId: RUN_ID, status: 'completed', conclusion: 'failure', url, jobs: [] };
		await releases.pipeline(gh, draft.id);
		expect(await releases.getRelease(draft.id)).toMatchObject({ runStatus: 'completed', runConclusion: 'failure' });
	});

	it('lets only the creator or an admin delete a draft', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, brama);
		await expect(releases.deleteDraft(draft.id, herry)).rejects.toThrow('Only the creator or an admin can delete this draft.');
		await releases.deleteDraft(draft.id, trian);
		expect(await releases.getRelease(draft.id)).toBeNull();
	});

	it('lists branches newest version first with their latest tag', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.9', MAIN_SHA);
		state.branches.set('release/0.1.9', MAIN_SHA);
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const list = await releases.listBranchInfo(gh);
		expect(list.map((b) => [b.name, b.latestTag, b.nextTag.tag])).toEqual([
			['staging/0.2.0', null, 'v0.2.0-staging1'],
			['release/0.1.9', 'v0.1.9', 'v0.1.9'],
			['staging/0.1.9', 'v0.1.9-staging1', 'v0.1.9-staging2'],
		]);
		expect(await releases.branchOptions(gh, 'release')).toEqual({
			suggestions: ['0.2.0'],
			sources: ['main', 'staging/0.2.0', 'release/0.1.9', 'staging/0.1.9'],
			defaultSource: 'staging/0.2.0',
			heads: {
				main: { sha: MAIN_SHA, message: 'Merge work into main' },
				'staging/0.2.0': { sha: STAGING_SHA, message: 'Commit f0e1d2c' },
				'release/0.1.9': { sha: MAIN_SHA, message: 'Commit a1b2c3d' },
				'staging/0.1.9': { sha: MAIN_SHA, message: 'Commit a1b2c3d' },
			},
		});
		expect((await releases.branchOptions(gh, 'staging')).defaultSource).toBe('main');
	});

	it('lists branches with ci none when check runs can’t be read', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		state.failCi = true;
		const list = await releases.listBranchInfo(gh);
		expect(list.map((b) => [b.name, b.ci])).toEqual([['staging/0.2.0', 'none']]);
	});

	it('returns branches and tags together while fetching tags only once', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		let tagCalls = 0;
		const origListTags = gh.listTags.bind(gh);
		gh.listTags = async () => {
			tagCalls++;
			return origListTags();
		};
		const { list, tags } = await releases.listBranchInfoWithTags(gh);
		expect(list.map((b) => b.name)).toEqual(['staging/0.2.0']);
		expect(tags).toEqual(state.tags);
		expect(tagCalls).toBe(1);
	});

	it('re-throws rate-limited GitHubError from ciState instead of hiding it as none', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		gh.ciState = async () => {
			throw new GitHubError(403, 'GitHub API rate limit reached.', { rateLimited: true, resetAt: Date.now() + 60_000 });
		};
		await expect(releases.listBranchInfo(gh)).rejects.toMatchObject({ rateLimited: true });
	});

	it('cuts a release branch from a listed staging branch only', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		state.branches.set('feature/x', MOVED_SHA);
		await expect(releases.createBranch(gh, 'release', '0.2.0', 'feature/x', trian)).rejects.toThrow('Couldn’t find the branch feature/x.');
		const info = await releases.createBranch(gh, 'release', '0.2.0', 'staging/0.2.0', trian);
		expect(info).toMatchObject({ name: 'release/0.2.0', sha: STAGING_SHA });
	});

	it('finishes publishing after the tag was cut even if the branch moved', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.failUpsert = true;
		await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('Server Error');
		expect(state.tagRefs.get('v0.2.0-staging1')).toBe(STAGING_SHA);
		state.branches.set('staging/0.2.0', MOVED_SHA);
		await expect(releases.useLatest(gh, draft.id)).rejects.toThrow('v0.2.0-staging1 is already tagged on GitHub. Try again to finish publishing.');
		state.failUpsert = false;
		const published = await releases.publish(gh, draft.id, trian);
		expect(published).toMatchObject({ status: 'published', commitSha: STAGING_SHA, failure: null });
		expect(calls.createRef).toBe(1);
	});

	it('still needs approvals on the tagged commit when finishing a production release', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.2.0' }, trian);
		state.tagRefs.set('v0.2.0', STAGING_SHA);
		state.branches.set('release/0.2.0', MOVED_SHA);
		await expect(releases.publish(gh, draft.id, brama)).rejects.toThrow('Needs 2 approvals from other people. 0 so far.');
	});

	it('keeps the draft when GitHub fails before anything was created', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('staging/0.2.0', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.2.0' }, trian);
		state.failHead = true;
		await expect(releases.publish(gh, draft.id, trian)).rejects.toThrow('Server Error');
		expect(calls.createRef).toBe(0);
		expect(await releases.getRelease(draft.id)).toMatchObject({ status: 'draft', failure: null });
	});

	it('drafts a native staging release with its own tag and no previous tag', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.33', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian);
		expect(draft).toMatchObject({ category: 'native', buildType: 'release', environment: 'staging', tag: 'native-v1.0.1-staging1', version: '1.0.1', previousTag: null, commitSha: STAGING_SHA });
		const again = await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian);
		expect(again.id).toBe(draft.id);
		const debugDraft = await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1', buildType: 'debug' }, trian);
		expect(debugDraft.id).not.toBe(draft.id);
		expect(debugDraft).toMatchObject({ category: 'native', buildType: 'debug', environment: 'staging', tag: 'native-v1.0.1-staging1-debug', version: '1.0.1' });
		const platform = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.1.33' }, trian);
		expect(platform.id).not.toBe(draft.id);
		expect(platform).toMatchObject({ category: 'platform', buildType: 'release', tag: 'v0.1.33-staging1' });
	});

	it('starts a native draft with the unsigned notice', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.33', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian);
		expect(draft.notes.startsWith('These builds are unsigned. macOS asks before opening the app, iOS needs re-signing before it installs, and each Android build uses a new signing key, so uninstall the previous version before installing this one.\n\n')).toBe(true);
	});

	it('refuses to resume a native draft from another branch', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.33', STAGING_SHA);
		state.branches.set('staging/0.1.34', STAGING_SHA);
		await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian);
		await expect(releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.34', version: '1.0.1' }, trian)).rejects.toThrow('native-v1.0.1-staging1 is already drafted from staging/0.1.33. Open that draft or delete it first.');
	});

	it('refuses a native release that is already released or out of range', async () => {
		const { gh, state } = fakeGitHub();
		state.tags.push('native-v1.0.1');
		state.branches.set('release/0.1.33', STAGING_SHA);
		await expect(releases.createDraft(gh, { category: 'native', branch: 'release/0.1.33', version: '1.0.1' }, trian)).rejects.toThrow('native-v1.0.1 is already released.');
		await expect(releases.createDraft(gh, { category: 'native', branch: 'release/0.1.33', version: '1.100.0' }, trian)).rejects.toThrow('Native versions go up to X.99.99');
		await expect(releases.createDraft(gh, { category: 'native', branch: 'release/0.1.33', version: '1.1' }, trian)).rejects.toThrow('Use a version like 1.0.1.');
	});

	it('refuses the 99th native staging build', async () => {
		const { gh, state } = fakeGitHub();
		for (let n = 1; n <= 98; n++) state.tags.push(`native-v1.0.1-staging${n}`);
		state.branches.set('staging/0.1.33', STAGING_SHA);
		await expect(releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian)).rejects.toThrow('at most 98 staging builds');
	});

	it('native production needs 2 approvals, then publishes as a native release that is never latest', async () => {
		const { gh, state, published } = fakeGitHub();
		state.branches.set('release/0.1.33', STAGING_SHA);
		state.tags.push('native-v1.0.0');
		const draft = await releases.createDraft(gh, { category: 'native', branch: 'release/0.1.33', version: '1.0.1' }, trian);
		expect(draft).toMatchObject({ environment: 'production', tag: 'native-v1.0.1', previousTag: 'native-v1.0.0' });
		await releases.approve(draft.id, brama);
		await expect(releases.publish(gh, draft.id, brama)).rejects.toThrow('Needs 2 approvals from other people. 1 so far.');
		await releases.approve(draft.id, herry);
		await releases.publish(gh, draft.id, brama);
		expect(published).toEqual([{ tag: 'native-v1.0.1', environment: 'production', category: 'native', makeLatest: 'false' }]);
	});

	it('returns native assets only after the run succeeded', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.33', STAGING_SHA);
		state.assets = [{ name: 'nomi-1.0.1-staging1.apk', size: 24117248, url: 'https://github.com/triandamai/nomi-v2/releases/download/native-v1.0.1-staging1/nomi.apk' }];
		const draft = await releases.createDraft(gh, { category: 'native', branch: 'staging/0.1.33', version: '1.0.1' }, trian);
		await releases.publish(gh, draft.id, trian);
		const url = 'https://github.com/triandamai/nomi-v2/actions/runs/7311';
		state.run = { found: true, runId: RUN_ID, status: 'in_progress', conclusion: null, url, jobs: [] };
		expect((await releases.pipeline(gh, draft.id)).assets).toEqual([]);
		state.run = { found: true, runId: RUN_ID, status: 'completed', conclusion: 'success', url, jobs: [] };
		expect((await releases.pipeline(gh, draft.id)).assets).toEqual(state.assets);
	});

	it('suggests native versions the validator accepts', async () => {
		const { gh, state } = fakeGitHub();
		state.tags.push('native-v1.99.99');
		const options = await releases.nativeVersionOptions(gh, 'staging');
		expect(options).toEqual(['2.0.0']);
	});

	it('auto-creates the next staging branch when publishing a Nomi production release', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.1.37', STAGING_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.37' }, trian);
		await releases.publish(gh, draft.id, trian);
		expect(state.branches.get('staging/0.1.38')).toBe(STAGING_SHA);
		const events = await db.sql()`SELECT * FROM branch_events WHERE branch = 'staging/0.1.38'`;
		expect(events).toHaveLength(1);
		expect(events[0]).toMatchObject({ branch: 'staging/0.1.38', source: 'release/0.1.37', commit_sha: STAGING_SHA, created_by: trian.id });
		const entries = await db.sql()`SELECT * FROM activity ORDER BY id`;
		expect(entries.map((e) => e.summary)).toEqual(['Trian released v0.1.37', 'Trian cut staging/0.1.38 from release/0.1.37']);
	});

	it('skips creating the next staging branch if it already exists', async () => {
		const { gh, state, calls } = fakeGitHub();
		state.branches.set('release/0.1.37', STAGING_SHA);
		state.branches.set('staging/0.1.38', MAIN_SHA);
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.37' }, trian);
		await releases.publish(gh, draft.id, trian);
		expect(calls.createRef).toBe(1);
		expect(state.branches.get('staging/0.1.38')).toBe(MAIN_SHA);
		expect(await db.sql()`SELECT * FROM branch_events`).toHaveLength(0);
	});

	it('still completes publish if creating the next staging branch fails', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('release/0.1.37', STAGING_SHA);
		state.failBranchRef = true;
		const draft = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.37' }, trian);
		const published = await releases.publish(gh, draft.id, trian);
		expect(published).toMatchObject({ status: 'published', tag: 'v0.1.37' });
		expect(state.branches.get('staging/0.1.38')).toBeUndefined();
	});

	it('does not auto-create a next staging branch for staging, desk, or native releases', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.37', STAGING_SHA);
		state.branches.set('release/0.1.37', STAGING_SHA);
		state.tags.push('native-v1.0.0-staging1');

		const stagingPlatform = await releases.createDraft(gh, { category: 'platform', branch: 'staging/0.1.37' }, trian);
		await releases.publish(gh, stagingPlatform.id, trian);

		const deskProd = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37' }, trian);
		await releases.publish(gh, deskProd.id, trian);

		const nativeProd = await releases.createDraft(gh, { category: 'native', branch: 'release/0.1.37', version: '1.0.0' }, trian);
		await releases.publish(gh, nativeProd.id, trian);

		expect(state.branches.get('staging/0.1.38')).toBeUndefined();
		expect(state.branches.get('staging/1.0.1')).toBeUndefined();
	});

	it('drafts and publishes desk staging, production, and .patchN releases without marking latest', async () => {
		const { gh, state, published, calls } = fakeGitHub();
		state.branches.set('staging/0.1.37', STAGING_SHA);
		state.branches.set('release/0.1.37', STAGING_SHA);

		const staging1 = await releases.createDraft(gh, { category: 'desk', branch: 'staging/0.1.37' }, trian);
		expect(staging1).toMatchObject({ category: 'desk', environment: 'staging', tag: 'desk-v0.1.37-staging1', previousTag: null });
		expect((await releases.createDraft(gh, { category: 'desk', branch: 'staging/0.1.37' }, trian)).id).toBe(staging1.id);
		expect(calls.generateNotes).toBe(1);
		await releases.publish(gh, staging1.id, trian);

		const staging2 = await releases.createDraft(gh, { category: 'desk', branch: 'staging/0.1.37' }, trian);
		expect(staging2).toMatchObject({ category: 'desk', environment: 'staging', tag: 'desk-v0.1.37-staging2', previousTag: 'desk-v0.1.37-staging1' });

		const prod = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37' }, trian);
		expect(prod).toMatchObject({ category: 'desk', environment: 'production', tag: 'desk-v0.1.37', previousTag: null });
		await releases.publish(gh, prod.id, trian);

		const patch1 = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37' }, trian);
		expect(patch1).toMatchObject({ category: 'desk', environment: 'production', tag: 'desk-v0.1.37.patch1', previousTag: 'desk-v0.1.37' });
		await releases.publish(gh, patch1.id, trian);

		const patch2 = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37' }, trian);
		expect(patch2).toMatchObject({ category: 'desk', environment: 'production', tag: 'desk-v0.1.37.patch2', previousTag: 'desk-v0.1.37.patch1' });

		expect(published).toEqual([
			{ tag: 'desk-v0.1.37-staging1', environment: 'staging', category: 'desk', makeLatest: 'false' },
			{ tag: 'desk-v0.1.37', environment: 'production', category: 'desk', makeLatest: 'false' },
			{ tag: 'desk-v0.1.37.patch1', environment: 'production', category: 'desk', makeLatest: 'false' },
		]);
	});

	it('allows patch and hotfix follow-up production releases for Nomi without recreating staging', async () => {
		const { gh, state, published } = fakeGitHub();
		state.branches.set('release/0.1.9', STAGING_SHA);

		await expect(releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9' }, trian)).rejects.toThrow('v0.1.9 is already released.');

		const hotfix1 = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9', followUp: 'hotfix' }, trian);
		expect(hotfix1).toMatchObject({ category: 'platform', environment: 'production', tag: 'v0.1.9.hotfix1', previousTag: 'v0.1.9' });
		await releases.publish(gh, hotfix1.id, trian);
		expect(state.branches.get('staging/0.1.10')).toBeUndefined();

		const hotfix2 = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9', followUp: 'hotfix' }, trian);
		expect(hotfix2).toMatchObject({ tag: 'v0.1.9.hotfix2', previousTag: 'v0.1.9.hotfix1' });
		await releases.publish(gh, hotfix2.id, trian);

		const patch1 = await releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9', followUp: 'patch' }, trian);
		expect(patch1).toMatchObject({ tag: 'v0.1.9.patch1', previousTag: 'v0.1.9.hotfix2' });
		await expect(releases.createDraft(gh, { category: 'platform', branch: 'release/0.1.9', followUp: 'hotfix' }, trian)).rejects.toThrow(
			'v0.1.9.patch1 is already drafted from release/0.1.9. Open that draft or delete it first.',
		);
		await releases.publish(gh, patch1.id, trian);

		expect(published).toEqual([
			{ tag: 'v0.1.9.hotfix1', environment: 'production', category: 'platform', makeLatest: 'true' },
			{ tag: 'v0.1.9.hotfix2', environment: 'production', category: 'platform', makeLatest: 'true' },
			{ tag: 'v0.1.9.patch1', environment: 'production', category: 'platform', makeLatest: 'true' },
		]);
	});

	it('allows hotfix follow-up releases for Desk after production', async () => {
		const { gh, state, published } = fakeGitHub();
		state.branches.set('release/0.1.37', STAGING_SHA);

		const prod = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37' }, trian);
		await releases.publish(gh, prod.id, trian);

		const hotfix1 = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37', followUp: 'hotfix' }, trian);
		expect(hotfix1).toMatchObject({ category: 'desk', environment: 'production', tag: 'desk-v0.1.37.hotfix1', previousTag: 'desk-v0.1.37' });
		await releases.publish(gh, hotfix1.id, trian);

		const hotfix2 = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37', followUp: 'hotfix' }, trian);
		expect(hotfix2).toMatchObject({ tag: 'desk-v0.1.37.hotfix2', previousTag: 'desk-v0.1.37.hotfix1' });
		await expect(releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37', followUp: 'patch' }, trian)).rejects.toThrow(
			'desk-v0.1.37.hotfix2 is already drafted from release/0.1.37. Open that draft or delete it first.',
		);
		await releases.deleteDraft(hotfix2.id, trian);

		const patch1 = await releases.createDraft(gh, { category: 'desk', branch: 'release/0.1.37', followUp: 'patch' }, trian);
		expect(patch1).toMatchObject({ tag: 'desk-v0.1.37.patch1', previousTag: 'desk-v0.1.37.hotfix1' });

		expect(published).toEqual([
			{ tag: 'desk-v0.1.37', environment: 'production', category: 'desk', makeLatest: 'false' },
			{ tag: 'desk-v0.1.37.hotfix1', environment: 'production', category: 'desk', makeLatest: 'false' },
		]);
	});

	it('drafts and publishes gallery releases on their own tags, never latest and with no next staging branch', async () => {
		const { gh, state, published } = fakeGitHub();
		state.branches.set('staging/0.1.46', STAGING_SHA);
		state.branches.set('release/0.1.46', STAGING_SHA);

		const staging = await releases.createDraft(gh, { category: 'gallery', branch: 'staging/0.1.46' }, trian);
		expect(staging).toMatchObject({ category: 'gallery', environment: 'staging', tag: 'gallery-v0.1.46-staging1', previousTag: null });
		await releases.publish(gh, staging.id, trian);
		const prod = await releases.createDraft(gh, { category: 'gallery', branch: 'release/0.1.46' }, trian);
		expect(prod).toMatchObject({ category: 'gallery', environment: 'production', tag: 'gallery-v0.1.46' });
		await releases.publish(gh, prod.id, trian);

		expect(published).toEqual([
			{ tag: 'gallery-v0.1.46-staging1', environment: 'staging', category: 'gallery', makeLatest: 'false' },
			{ tag: 'gallery-v0.1.46', environment: 'production', category: 'gallery', makeLatest: 'false' },
		]);
		expect(state.branches.get('staging/0.1.47')).toBeUndefined();
	});

	it('releases refs to production only, beside a draft of another app on the same branch', async () => {
		const { gh, state } = fakeGitHub();
		state.branches.set('staging/0.1.46', STAGING_SHA);
		state.branches.set('release/0.1.46', STAGING_SHA);

		await expect(releases.createDraft(gh, { category: 'refs', branch: 'staging/0.1.46' }, trian)).rejects.toThrow('Refs has no staging site. Pick a release/ branch.');

		const gallery = await releases.createDraft(gh, { category: 'gallery', branch: 'release/0.1.46' }, trian);
		const refs = await releases.createDraft(gh, { category: 'refs', branch: 'release/0.1.46' }, trian);
		expect(refs.id).not.toBe(gallery.id);
		expect(refs).toMatchObject({ category: 'refs', environment: 'production', tag: 'refs-v0.1.46', previousTag: null });
		await releases.publish(gh, refs.id, trian);

		const hotfix = await releases.createDraft(gh, { category: 'refs', branch: 'release/0.1.46', followUp: 'hotfix' }, trian);
		expect(hotfix).toMatchObject({ tag: 'refs-v0.1.46.hotfix1', previousTag: 'refs-v0.1.46' });
	});
});
