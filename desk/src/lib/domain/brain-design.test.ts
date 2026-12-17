import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { DESIGN_LINT, DESIGN_SKILLS, USER_STORIES, buildAgentContext, renderLlmsFull, searchBrain, type LiveBrainSnapshot } from './brain';
import { WIKI_SEED_CHAPTERS } from './wiki-seed';

const repoRoot = fileURLToPath(new URL('../../../../', import.meta.url));
const SNAPSHOT: LiveBrainSnapshot = { origin: 'https://portal.nomi.build', members: [], items: [], wikiPages: [] };

function bundledSkills(): string[] {
	const dir = join(repoRoot, '.claude/skills');
	return readdirSync(dir)
		.filter((name) => existsSync(join(dir, name, 'SKILL.md')))
		.sort();
}

function storyIndex() {
	const text = readFileSync(join(repoRoot, 'docs/ux/INDEX.md'), 'utf8');
	const rows = [...text.matchAll(/^\| \[([A-Z]+)-\d{2}\]\(flows\/[^)]+\) \| [^|]+ \| [^|]* \| `([a-z]+)` \|$/gm)];
	const byStatus: Record<string, number> = {};
	const byDomain: Record<string, number> = {};
	for (const [, domain, status] of rows) {
		byStatus[status] = (byStatus[status] ?? 0) + 1;
		byDomain[domain] = (byDomain[domain] ?? 0) + 1;
	}
	return { total: rows.length, byStatus, byDomain };
}

describe('Source Brain: design system knowledge stays in step with the repo', () => {
	it('lists every bundled skill in .claude/skills, and nothing else', () => {
		expect(DESIGN_SKILLS.map((s) => s.name).sort()).toEqual(bundledSkills());
	});

	it('never states a skill count that differs from the bundled skills', () => {
		const text = [renderLlmsFull(SNAPSHOT), ...WIKI_SEED_CHAPTERS.map((c) => `${c.summary}\n${c.body}`)].join('\n');
		const counts = [...text.matchAll(/(\d+) (?:bundled |pre-bundled |design )?skills\b/g)].map((m) => Number(m[1]));
		for (const count of counts) expect(count).toBe(DESIGN_SKILLS.length);
	});

	it('names every bundled skill in the AI agents wiki chapter', () => {
		const chapter = WIKI_SEED_CHAPTERS.find((c) => c.slug === 'working-with-ai-agents');
		const missing = bundledSkills().filter((name) => !chapter?.body.includes(`/${name}`));
		expect(missing).toEqual([]);
	});

	it('matches the user story counts in docs/ux/INDEX.md', () => {
		const index = storyIndex();
		expect(USER_STORIES.total).toBe(index.total);
		expect(Object.fromEntries(USER_STORIES.byStatus.filter((s) => s.count > 0).map((s) => [s.status, s.count]))).toEqual(index.byStatus);
		expect(Object.fromEntries(USER_STORIES.byDomain.map((d) => [d.domain, d.count]))).toEqual(index.byDomain);
	});

	it('points every lint entry at a file that exists', () => {
		const missing = DESIGN_LINT.filter((l) => !existsSync(join(repoRoot, l.file))).map((l) => l.file);
		expect(missing).toEqual([]);
	});

	it('serves skills, lint and stories to agents and to search', () => {
		const full = renderLlmsFull(SNAPSHOT);
		expect(full).toContain('### Bundled skills');
		expect(full).toContain('/better-accessibility');
		expect(full).toContain('### Lint & guards');
		expect(full).toContain('uxFlowLint.test.ts');
		expect(full).toContain('### User stories');
		const context = buildAgentContext(SNAPSHOT);
		expect(context.designSkills).toHaveLength(DESIGN_SKILLS.length);
		expect(context.designLint).toHaveLength(DESIGN_LINT.length);
		expect(context.userStories.total).toBe(USER_STORIES.total);
		expect(searchBrain('viewport-audit').some((h) => h.section === 'design')).toBe(true);
		expect(searchBrain('uxFlowLint').some((h) => h.title.includes('uxFlowLint'))).toBe(true);
	});
});
