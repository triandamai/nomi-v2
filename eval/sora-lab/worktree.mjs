import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const GEN_ID_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

/**
 * Validates that a candidate generation ID contains only lowercase alphanumeric hyphen-separated tokens.
 */
export function validateGenId(genId) {
	return typeof genId === 'string' && genId.length > 0 && genId.length <= 64 && GEN_ID_RE.test(genId);
}

/**
 * Resolves a worktree directory strictly inside `<repoRoot>/.sora-lab/worktrees/<genId>`.
 */
export function resolveWorktreePath(repoRoot, genId) {
	if (!validateGenId(genId)) {
		throw new Error(`Invalid genId "${genId}": must match ^[a-z0-9]+(?:-[a-z0-9]+)*$`);
	}
	const baseDir = path.resolve(repoRoot, '.sora-lab', 'worktrees');
	const targetDir = path.resolve(baseDir, genId);
	const rel = path.relative(baseDir, targetDir);
	if (!rel || rel.startsWith('..') || path.isAbsolute(rel)) {
		throw new Error(`Worktree path escaped containment directory: ${targetDir}`);
	}
	return targetDir;
}

function runGit(cwd, args) {
	return execFileSync('git', ['-C', cwd, ...args], {
		encoding: 'utf8',
		stdio: ['ignore', 'pipe', 'pipe'],
	}).trimEnd();
}

/**
 * Creates an isolated git worktree for a candidate generation under `.sora-lab/worktrees/<genId>`.
 */
export function createCandidateWorktree(repoRoot, genId, { ref = 'HEAD', branchPrefix = 'sora-lab/' } = {}) {
	const root = path.resolve(repoRoot);
	const worktreePath = resolveWorktreePath(root, genId);
	if (fs.existsSync(worktreePath)) {
		throw new Error(`Candidate worktree already exists at ${worktreePath}`);
	}
	fs.mkdirSync(path.dirname(worktreePath), { recursive: true });
	const branch = `${branchPrefix}${genId}`;
	runGit(root, ['worktree', 'add', '-B', branch, worktreePath, ref]);
	return { genId, branch, worktreePath };
}

/**
 * Returns git status and diff for a candidate worktree relative to baseRef.
 */
export function diffCandidateWorktree(repoRoot, genId, { baseRef = 'HEAD' } = {}) {
	const root = path.resolve(repoRoot);
	const worktreePath = resolveWorktreePath(root, genId);
	if (!fs.existsSync(worktreePath)) {
		throw new Error(`Candidate worktree not found at ${worktreePath}`);
	}
	const status = runGit(worktreePath, ['status', '--porcelain']);
	const diff = runGit(worktreePath, ['diff', baseRef]);
	const changedFiles = status
		? status
				.split('\n')
				.map((line) => line.slice(3).trim())
				.filter(Boolean)
		: [];
	return { genId, worktreePath, status, diff, changedFiles };
}

/**
 * Removes an isolated candidate worktree and optionally deletes its temporary branch.
 */
export function cleanupCandidateWorktree(repoRoot, genId, { branchPrefix = 'sora-lab/', force = true, deleteBranch = true } = {}) {
	const root = path.resolve(repoRoot);
	const worktreePath = resolveWorktreePath(root, genId);
	const branch = `${branchPrefix}${genId}`;

	if (fs.existsSync(worktreePath)) {
		const args = ['worktree', 'remove'];
		if (force) args.push('--force');
		args.push(worktreePath);
		runGit(root, args);
	}
	runGit(root, ['worktree', 'prune']);

	let branchDeleted = false;
	if (deleteBranch) {
		try {
			runGit(root, ['branch', '-D', branch]);
			branchDeleted = true;
		} catch {
			branchDeleted = false;
		}
	}

	return { genId, worktreePath, removed: true, branchDeleted };
}
