#!/usr/bin/env node
import { execFileSync } from 'node:child_process';

const currentEnv = process.argv[2] === 'production' ? 'production' : 'staging';
const currentRef = process.env.GITHUB_REF_NAME || currentEnv;
const currentSha = (process.env.GITHUB_SHA || '').slice(0, 7);
const runId = process.env.GITHUB_RUN_ID || '';
const repo = process.env.GITHUB_REPOSITORY || 'triandamai/nomi-v2';
const repoUrl = `https://github.com/${repo}`;
const stagingUrl = process.env.PUBLIC_FLOWS_STAGING_URL || 'https://nomi-gallery-staging.nomi.workers.dev/flows';
const prodUrl = process.env.PUBLIC_FLOWS_PROD_URL || 'https://nomi-gallery.nomi.workers.dev/flows';

function git(args) {
	try {
		return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
	} catch {
		return '';
	}
}

const cutoffMs = Date.now() - 30 * 24 * 60 * 60 * 1000;
const lines = git(['log', '-n', '20', '--pretty=format:%H%x1f%h%x1f%s%x1f%an%x1f%cI%x1f%D'])
	.split('\n')
	.filter(Boolean);

const entries = [];
for (let i = 0; i < lines.length; i++) {
	const [fullSha, shortSha, subject, author, iso, refs] = lines[i].split('\x1f');
	const ts = Date.parse(iso);
	if (i > 0 && Number.isFinite(ts) && ts < cutoffMs) continue;
	const prMatch = subject?.match(/#(\d+)/);
	const isProdTag = /\btag:\s*(?:gallery-)?v\d+\.\d+\.\d+(?!-staging)/.test(refs ?? '');
	const isStagingTag = /\btag:\s*(?:gallery-)?v\d+\.\d+\.\d+-staging/.test(refs ?? '');
	const env = i === 0 ? currentEnv : isProdTag ? 'production' : isStagingTag ? 'staging' : 'branch';
	const branch = i === 0 ? currentRef : isProdTag ? 'main' : isStagingTag ? 'staging' : currentRef;
	entries.push({
		id: `deploy-${env}-${shortSha}`,
		env,
		branch,
		sha: shortSha || currentSha,
		title: subject || 'Deployed Nomi Flows',
		author: author || 'team',
		deployedAt: iso || new Date().toISOString(),
		prNumber: prMatch ? Number(prMatch[1]) : undefined,
		commitUrl: fullSha ? `${repoUrl}/commit/${fullSha}` : undefined,
		runUrl: i === 0 && runId ? `${repoUrl}/actions/runs/${runId}` : `${repoUrl}/actions`,
		url: env === 'production' ? prodUrl : stagingUrl,
		deployedBy: 'github-actions[bot]',
		current: i === 0,
	});
}

process.stdout.write(JSON.stringify(entries));
