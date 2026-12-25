import type { TransactionSql } from 'postgres';
import { canApprove, canPublish, type Leaders } from '$lib/domain/release-rules';
import { categoryLabel, hasStagingSite } from '$lib/domain/release-view';
import { appTagFor, branchName, branchSuggestions, compareParsedTags, compareVersions, formatVersion, nativeTagFor, nativeVersionProblem, nativeVersionSuggestions, nextPatchVersion, parseAppTag, parseBranch, parseNativeTag, parseTag, parseVersion, previousAppTag, previousNativeTag, previousTag, tagFor, type Environment, type BranchKind, type ReleaseFollowUp, type SingleApp, type Version } from '$lib/domain/semver';
import type { Approval, BranchInfo, BranchOptions, Pipeline, Release, ReleaseAsset, ReleaseStatus, User } from '$lib/domain/types';
import { sql } from './db';
import { GitHubError, type GitHub } from './github';
import { log } from './repo';
import type { DraftInput } from './validate';

export class ReleaseRefused extends Error {}

type Row = Record<string, any>;
type Db = ReturnType<typeof sql> | TransactionSql;

const MAIN = 'main';
const ALREADY_PUBLISHED = 'This release is already published.';
const ENVIRONMENT: Record<BranchKind, Release['environment']> = { staging: 'staging', release: 'production' };

const ts = (v: unknown) => (v instanceof Date ? v.toISOString() : (v as string));
const missingBranch = (name: string) => new ReleaseRefused(`Couldn’t find the branch ${name}.`);
export const leaders = (): Leaders => ({ founderEmail: process.env.DESK_FOUNDER_EMAIL ?? '', ctoEmail: process.env.DESK_CTO_EMAIL ?? '' });
const editableStatus = (status: ReleaseStatus): ReleaseStatus => (status === 'failed' ? 'draft' : status);

function toRelease(r: Row, approvals: Approval[]): Release {
	return {
		id: r.id,
		category: r.category,
		buildType: r.build_type ?? 'release',
		environment: r.environment,
		branch: r.branch,
		version: r.version,
		tag: r.tag,
		commitSha: r.commit_sha,
		previousTag: r.previous_tag,
		notes: r.notes,
		status: r.status,
		failure: r.failure,
		createdBy: r.created_by,
		createdByName: r.created_by_name,
		createdByEmail: r.created_by_email,
		createdAt: ts(r.created_at),
		publishedBy: r.published_by,
		publishedByName: r.published_by_name,
		publishedAt: r.published_at ? ts(r.published_at) : null,
		runId: r.run_id === null ? null : Number(r.run_id),
		runStatus: r.run_status,
		runConclusion: r.run_conclusion,
		approvals,
	};
}

async function readReleases(db: Db, ids: number[] | null): Promise<Release[]> {
	const rows = await db`
		SELECT r.*, c.name AS created_by_name, c.email AS created_by_email, p.name AS published_by_name
		FROM releases r JOIN users c ON c.id = r.created_by LEFT JOIN users p ON p.id = r.published_by
		WHERE ${ids === null ? db`true` : db`r.id = ANY(${ids})`}
		ORDER BY r.created_at DESC, r.id DESC`;
	if (!rows.length) return [];
	const approvals = await db`
		SELECT a.release_id, a.user_id, a.commit_sha, a.created_at, u.name, u.email, COALESCE(m.is_founder, false) AS co_founder
		FROM release_approvals a JOIN users u ON u.id = a.user_id LEFT JOIN members m ON m.id = u.member_id
		WHERE a.release_id = ANY(${rows.map((r) => r.id)}) AND NOT u.disabled
		ORDER BY a.created_at, a.user_id`;
	return rows.map((r) =>
		toRelease(
			r,
			approvals.filter((a) => a.release_id === r.id).map((a): Approval => ({ userId: a.user_id, name: a.name, email: a.email, coFounder: a.co_founder, commitSha: a.commit_sha, at: ts(a.created_at) })),
		),
	);
}

async function readRelease(db: Db, id: number): Promise<Release | null> {
	const [release] = await readReleases(db, [id]);
	return release ?? null;
}

async function withLockedRelease<T>(id: number, work: (tx: TransactionSql, release: Release) => Promise<T>): Promise<T> {
	return (await sql().begin(async (tx) => {
		await tx`SELECT id FROM releases WHERE id = ${id} FOR UPDATE`;
		const release = await readRelease(tx, id);
		if (!release) throw new ReleaseRefused('This release was deleted.');
		return work(tx, release);
	})) as T;
}

async function updateLocked(id: number, work: (tx: TransactionSql, release: Release) => Promise<void>): Promise<Release> {
	return withLockedRelease(id, async (tx, release) => {
		await work(tx, release);
		return (await readRelease(tx, id))!;
	});
}

function latestTag(kind: BranchKind, version: Version, tags: string[]): string | null {
	const sameVersion = tags.flatMap((name) => {
		const parsed = parseTag(name);
		return parsed && compareVersions(parsed.version, version) === 0 ? [{ name, parsed }] : [];
	});
	if (kind === 'release') {
		const prod = sameVersion.filter((tag) => tag.parsed.staging === null).sort((a, b) => compareParsedTags(b.parsed, a.parsed));
		return prod[0]?.name ?? null;
	}
	const staged = sameVersion.filter((tag) => tag.parsed.staging !== null).sort((a, b) => b.parsed.staging! - a.parsed.staging!);
	return staged[0]?.name ?? null;
}

async function ciOrNone(gh: GitHub, sha: string): Promise<BranchInfo['ci']> {
	try {
		return await gh.ciState(sha);
	} catch (error) {
		if (error instanceof GitHubError && !error.rateLimited) return 'none';
		throw error;
	}
}

async function branchInfo(gh: GitHub, name: string, sha: string, tags: string[]): Promise<BranchInfo> {
	const { kind, version } = parseBranch(name)!;
	const [head, ci] = await Promise.all([gh.commitSummary(sha), ciOrNone(gh, sha)]);
	return { name, kind, version: formatVersion(version), sha: head?.sha ?? sha, message: head?.message ?? '', ci, latestTag: latestTag(kind, version, tags), nextTag: tagFor(kind, version, tags) };
}

function newestFirst(names: string[]): string[] {
	return names
		.flatMap((name) => {
			const parsed = parseBranch(name);
			return parsed ? [{ name, version: parsed.version }] : [];
		})
		.sort((a, b) => compareVersions(b.version, a.version) || a.name.localeCompare(b.name))
		.map((branch) => branch.name);
}

export async function listBranchInfoWithTags(gh: GitHub): Promise<{ list: BranchInfo[]; tags: string[] }> {
	const [branches, tags] = await Promise.all([gh.listBranches(), gh.listTags()]);
	const shas = new Map(branches.map((b) => [b.name, b.sha]));
	const list = await Promise.all(newestFirst([...shas.keys()]).map((name) => branchInfo(gh, name, shas.get(name)!, tags)));
	return { list, tags };
}

export async function listBranchInfo(gh: GitHub): Promise<BranchInfo[]> {
	return (await listBranchInfoWithTags(gh)).list;
}

export async function branchOptions(gh: GitHub, kind: BranchKind): Promise<BranchOptions> {
	const [branches, tags] = await Promise.all([gh.listBranches(), gh.listTags()]);
	const names = branches.map((b) => b.name);
	const suggestions = branchSuggestions(kind, tags, names);
	const sources = [MAIN, ...newestFirst(names)];
	const staging = suggestions[0] && `staging/${suggestions[0]}`;
	const defaultSource = kind === 'release' && staging && names.includes(staging) ? staging : MAIN;
	const shas = new Map(branches.map((b) => [b.name, b.sha]));
	const summaries = await Promise.all(sources.map((name) => (name === MAIN ? gh.branchHead(MAIN) : gh.commitSummary(shas.get(name)!))));
	const heads: BranchOptions['heads'] = {};
	sources.forEach((name, i) => {
		const summary = summaries[i];
		if (summary) heads[name] = summary;
	});
	return { suggestions, sources, defaultSource, heads };
}

export async function createBranch(gh: GitHub, kind: BranchKind, version: string, source: string, user: User): Promise<BranchInfo> {
	const parsed = parseVersion(version);
	if (!parsed) throw new ReleaseRefused('Use a version like 0.2.0.');
	const branch = branchName(kind, parsed);
	if (await gh.branchHead(branch)) throw new ReleaseRefused(`${branch} already exists.`);
	const listed = (await gh.listBranches()).map((b) => b.name);
	if (source !== MAIN && !listed.includes(source)) throw missingBranch(source);
	const sourceHead = await gh.branchHead(source);
	if (!sourceHead) throw missingBranch(source);
	await gh.createRef(`refs/heads/${branch}`, sourceHead.sha);
	await sql()`INSERT INTO branch_events (branch, source, commit_sha, created_by) VALUES (${branch}, ${source}, ${sourceHead.sha}, ${user.id})`;
	await log(user.memberId, `${user.name} cut ${branch} from ${source}`, '/branches');
	return branchInfo(gh, branch, sourceHead.sha, await gh.listTags());
}

export async function createDraft(gh: GitHub, input: DraftInput | { category: 'native'; branch: string; version: string; buildType?: 'release' | 'debug' }, user: User): Promise<Release> {
	if (input.category === 'native') return createNativeDraft(gh, input.branch, input.version, input.buildType ?? 'release', user);
	if (input.category === 'platform') return createPlatformDraft(gh, input.branch, input.followUp, user);
	return createAppDraft(gh, input.category, input.branch, input.followUp, user);
}

const NATIVE_UNSIGNED_NOTICE = 'These builds are unsigned. macOS asks before opening the app, iOS needs re-signing before it installs, and each Android build uses a new signing key, so uninstall the previous version before installing this one.';

async function createNativeDraft(gh: GitHub, branch: string, versionText: string, buildType: 'release' | 'debug', user: User): Promise<Release> {
	const parsed = parseBranch(branch);
	if (!parsed) throw new ReleaseRefused('Pick a staging/ or release/ branch.');
	const version = parseVersion(versionText);
	if (!version) throw new ReleaseRefused('Use a version like 1.0.1.');
	const environment = ENVIRONMENT[parsed.kind];
	const formatted = formatVersion(version);
	const [unfinished] = await sql()`
		SELECT id, tag, branch FROM releases
		WHERE category = 'native' AND environment = ${environment} AND version = ${formatted} AND build_type = ${buildType} AND status IN ('draft', 'failed')
		ORDER BY created_at DESC, id DESC LIMIT 1`;
	if (unfinished) return resumeNativeDraft(unfinished, branch);
	const tags = await gh.listTags();
	const { tag, available } = nativeTagFor(environment, version, tags, buildType);
	const problem = nativeVersionProblem(version, parseNativeTag(tag)?.staging ?? undefined);
	if (problem) throw new ReleaseRefused(problem);
	const alreadyReleased = new ReleaseRefused(`${tag} is already released.`);
	if (!available) throw alreadyReleased;
	const [existing] = await sql()`SELECT id, status, tag, branch FROM releases WHERE tag = ${tag}`;
	if (existing?.status === 'published') throw alreadyReleased;
	if (existing) return resumeNativeDraft(existing, branch);
	const head = await gh.branchHead(branch);
	if (!head) throw missingBranch(branch);
	const previous = previousNativeTag(tag, tags);
	const notes = `${NATIVE_UNSIGNED_NOTICE}\n\n${await gh.generateNotes(tag, head.sha, previous)}`;
	const [row] = await sql()`
		INSERT INTO releases (category, build_type, environment, branch, version, tag, commit_sha, previous_tag, notes, created_by)
		VALUES ('native', ${buildType}, ${environment}, ${branch}, ${formatted}, ${tag}, ${head.sha}, ${previous}, ${notes}, ${user.id})
		ON CONFLICT (tag) DO NOTHING RETURNING id`;
	const id = row?.id ?? (await sql()`SELECT id FROM releases WHERE tag = ${tag}`)[0].id;
	return (await getRelease(id))!;
}

async function resumeNativeDraft(draft: Row, branch: string): Promise<Release> {
	if (draft.branch !== branch) throw new ReleaseRefused(`${draft.tag} is already drafted from ${draft.branch}. Open that draft or delete it first.`);
	return (await getRelease(draft.id))!;
}

export async function nativeVersionOptions(gh: GitHub, environment: Environment): Promise<string[]> {
	const suggestions = nativeVersionSuggestions(environment, await gh.listTags());
	return suggestions.filter((s) => nativeVersionProblem(parseVersion(s)!) === null);
}

async function createAppDraft(gh: GitHub, app: SingleApp, branch: string, followUp: ReleaseFollowUp | undefined, user: User): Promise<Release> {
	const parsed = parseBranch(branch);
	if (!parsed) throw new ReleaseRefused('Pick a staging/ or release/ branch.');
	if (parsed.kind === 'staging') throw new ReleaseRefused(`${categoryLabel(app)} has no staging site. Pick a release/ branch.`);
	const [unfinished] = await sql()`SELECT id, tag FROM releases WHERE category = ${app} AND branch = ${branch} AND status IN ('draft', 'failed') ORDER BY created_at DESC, id DESC LIMIT 1`;
	if (unfinished) {
		const existingKind = parseAppTag(app, unfinished.tag)?.followUp?.kind;
		if (followUp && existingKind && existingKind !== followUp) {
			throw new ReleaseRefused(`${unfinished.tag} is already drafted from ${branch}. Open that draft or delete it first.`);
		}
		return (await getRelease(unfinished.id))!;
	}
	const tags = await gh.listTags();
	const { tag } = appTagFor(app, parsed.kind, parsed.version, tags, followUp);
	const [existing] = await sql()`SELECT id, status FROM releases WHERE tag = ${tag}`;
	if (existing?.status === 'published') throw new ReleaseRefused(`${tag} is already released.`);
	if (existing) return (await getRelease(existing.id))!;
	const head = await gh.branchHead(branch);
	if (!head) throw missingBranch(branch);
	const previous = previousAppTag(app, tag, tags);
	const notes = await gh.generateNotes(tag, head.sha, previous);
	const [row] = await sql()`
		INSERT INTO releases (category, environment, branch, version, tag, commit_sha, previous_tag, notes, created_by)
		VALUES (${app}, ${ENVIRONMENT[parsed.kind]}, ${branch}, ${formatVersion(parsed.version)}, ${tag}, ${head.sha}, ${previous}, ${notes}, ${user.id})
		ON CONFLICT (tag) DO NOTHING RETURNING id`;
	const id = row?.id ?? (await sql()`SELECT id FROM releases WHERE tag = ${tag}`)[0].id;
	return (await getRelease(id))!;
}

async function createPlatformDraft(gh: GitHub, branch: string, followUp: ReleaseFollowUp | undefined, user: User): Promise<Release> {
	const parsed = parseBranch(branch);
	if (!parsed) throw new ReleaseRefused('Pick a staging/ or release/ branch.');
	const [unfinished] = await sql()`SELECT id, tag FROM releases WHERE category = 'platform' AND branch = ${branch} AND status IN ('draft', 'failed') ORDER BY created_at DESC, id DESC LIMIT 1`;
	if (unfinished) {
		const existingKind = parseTag(unfinished.tag)?.followUp?.kind;
		if (followUp && existingKind && existingKind !== followUp) {
			throw new ReleaseRefused(`${unfinished.tag} is already drafted from ${branch}. Open that draft or delete it first.`);
		}
		return (await getRelease(unfinished.id))!;
	}
	const tags = await gh.listTags();
	const { tag, available } = tagFor(parsed.kind, parsed.version, tags, followUp);
	const alreadyReleased = new ReleaseRefused(`v${formatVersion(parsed.version)} is already released.`);
	if (!available) throw alreadyReleased;
	const [existing] = await sql()`SELECT id, status FROM releases WHERE tag = ${tag}`;
	if (existing?.status === 'published') throw alreadyReleased;
	if (existing) return (await getRelease(existing.id))!;
	const head = await gh.branchHead(branch);
	if (!head) throw missingBranch(branch);
	const previous = previousTag(tag, tags);
	const notes = await gh.generateNotes(tag, head.sha, previous);
	const [row] = await sql()`
		INSERT INTO releases (environment, branch, version, tag, commit_sha, previous_tag, notes, created_by)
		VALUES (${ENVIRONMENT[parsed.kind]}, ${branch}, ${formatVersion(parsed.version)}, ${tag}, ${head.sha}, ${previous}, ${notes}, ${user.id})
		ON CONFLICT (tag) DO NOTHING RETURNING id`;
	const id = row?.id ?? (await sql()`SELECT id FROM releases WHERE tag = ${tag}`)[0].id;
	return (await getRelease(id))!;
}

export async function listReleases(): Promise<Release[]> {
	return readReleases(sql(), null);
}

export async function getRelease(id: number): Promise<Release | null> {
	return readRelease(sql(), id);
}

export async function updateNotes(id: number, notes: string): Promise<Release> {
	return updateLocked(id, async (tx, release) => {
		if (release.status === 'published') throw new ReleaseRefused(ALREADY_PUBLISHED);
		await tx`UPDATE releases SET notes = ${notes} WHERE id = ${id}`;
	});
}

export async function approve(id: number, user: User): Promise<Release> {
	return updateLocked(id, async (tx, release) => {
		const refusal = canApprove({ ...release, status: editableStatus(release.status) }, user.id);
		if (refusal) throw new ReleaseRefused(refusal);
		await tx`
			INSERT INTO release_approvals (release_id, user_id, commit_sha) VALUES (${id}, ${user.id}, ${release.commitSha})
			ON CONFLICT (release_id, user_id) DO UPDATE SET commit_sha = EXCLUDED.commit_sha, created_at = now()`;
	});
}

export async function useLatest(gh: GitHub, id: number): Promise<Release> {
	return updateLocked(id, async (tx, release) => {
		if (release.status === 'published') throw new ReleaseRefused(ALREADY_PUBLISHED);
		const head = await gh.branchHead(release.branch);
		if (!head) throw missingBranch(release.branch);
		if (head.sha === release.commitSha) return;
		if (await gh.refSha(`refs/tags/${release.tag}`)) throw new ReleaseRefused(`${release.tag} is already tagged on GitHub. Try again to finish publishing.`);
		const notes = await gh.generateNotes(release.tag, head.sha, release.previousTag);
		await tx`UPDATE releases SET commit_sha = ${head.sha}, notes = ${notes} WHERE id = ${id}`;
		await tx`DELETE FROM release_approvals WHERE release_id = ${id}`;
	});
}

async function ensureNextStagingBranch(gh: GitHub, versionText: string, sourceBranch: string, commitSha: string, user: User): Promise<void> {
	const parsed = parseVersion(versionText);
	if (!parsed) return;
	const nextBranch = branchName('staging', nextPatchVersion(parsed));
	try {
		if (await gh.refSha(`refs/heads/${nextBranch}`)) return;
		await gh.createRef(`refs/heads/${nextBranch}`, commitSha);
		await sql()`INSERT INTO branch_events (branch, source, commit_sha, created_by) VALUES (${nextBranch}, ${sourceBranch}, ${commitSha}, ${user.id})`;
		await log(user.memberId, `${user.name} cut ${nextBranch} from ${sourceBranch}`, '/branches');
	} catch (error) {
		console.error(error);
	}
}

export async function publish(gh: GitHub, id: number, user: User): Promise<Release> {
	let published: { tag: string; category: Release['category']; environment: Release['environment']; version: string; branch: string; commitSha: string };
	let changingGitHub = false;
	try {
		published = await withLockedRelease(id, async (tx, release) => {
			if (release.status === 'published') throw new ReleaseRefused(`${release.tag} was just released by ${release.publishedByName}.`);
			if (release.environment === 'staging' && !hasStagingSite(release.category)) throw new ReleaseRefused(`${categoryLabel(release.category)} has no staging site. Delete this draft and release from a release/ branch.`);
			const editable = { ...release, status: editableStatus(release.status) };
			const tagRef = `refs/tags/${release.tag}`;
			const taggedSha = await gh.refSha(tagRef);
			if (taggedSha && taggedSha !== release.commitSha) throw new ReleaseRefused(`${release.tag} already points at another commit on GitHub.`);
			const head = taggedSha ? { sha: release.commitSha } : await gh.branchHead(release.branch);
			if (!head) throw missingBranch(release.branch);
			const refusal = canPublish(editable, head.sha, leaders(), user.email);
			if (refusal) throw new ReleaseRefused(refusal);
			changingGitHub = true;
			if (!taggedSha) await gh.createRef(tagRef, release.commitSha);
			await gh.upsertRelease(release.tag, release.notes, release.environment, release.category);
			await tx`UPDATE releases SET status = 'published', failure = NULL, published_by = ${user.id}, published_at = now() WHERE id = ${id}`;
			return { tag: release.tag, category: release.category, environment: release.environment, version: release.version, branch: release.branch, commitSha: release.commitSha };
		});
	} catch (error) {
		if (error instanceof GitHubError && changingGitHub) {
			await sql()`UPDATE releases SET status = 'failed', failure = ${error.message} WHERE id = ${id} AND status <> 'published'`;
		}
		throw error;
	}
	await log(user.memberId, `${user.name} released ${published.tag}`, `/releases/${id}`);
	if (published.category === 'platform' && published.environment === 'production' && !parseTag(published.tag)?.followUp) {
		await ensureNextStagingBranch(gh, published.version, published.branch, published.commitSha, user);
	}
	return (await getRelease(id))!;
}

export async function pipeline(gh: GitHub, id: number): Promise<Pipeline & { assets: ReleaseAsset[] }> {
	const release = await getRelease(id);
	if (!release || release.status !== 'published') return { found: false, assets: [] };
	const run = await gh.findRun(release.tag, release.commitSha);
	if (!run.found) return { ...run, assets: [] };
	await sql()`UPDATE releases SET run_id = ${run.runId}, run_status = ${run.status}, run_conclusion = ${run.conclusion} WHERE id = ${id}`;
	const assets = release.category === 'native' && run.conclusion === 'success' ? await gh.releaseAssets(release.tag) : [];
	return { ...run, assets };
}

export async function deleteDraft(id: number, user: User): Promise<void> {
	const release = await getRelease(id);
	if (!release) return;
	if (release.status === 'published') throw new ReleaseRefused(ALREADY_PUBLISHED);
	if (user.role !== 'admin' && user.id !== release.createdBy) throw new ReleaseRefused('Only the creator or an admin can delete this draft.');
	await sql()`DELETE FROM releases WHERE id = ${id} AND status IN ('draft', 'failed')`;
}
