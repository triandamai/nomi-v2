import { existsSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import {
	AGENT_BRIEFS,
	BRAIN_BASELINE,
	BRAIN_SECTIONS,
	CREW_ROSTER,
	DESIGN_SKILLS,
	NOMI_DOMAINS,
	ONBOARDING_STEPS,
	WORKSPACES,
	buildAgentContext,
	renderLlmsFull,
	renderLlmsTxt,
	searchBrain,
	type LiveBrainSnapshot,
} from './brain';

const SAMPLE_SNAPSHOT: LiveBrainSnapshot = {
	origin: 'https://portal.nomi.build',
	members: [
		{ id: 1, name: 'Mario', isFounder: true, active: true, email: 'mario@nomi.build', hasAccount: true },
		{ id: 2, name: 'Trian', isFounder: true, active: true, email: 'trian@nomi.build', hasAccount: true },
		{ id: 3, name: 'Alfi', isFounder: false, active: true, email: null, hasAccount: false },
		{ id: 4, name: 'Inactive', isFounder: false, active: false, email: null, hasAccount: false },
	],
	items: [
		{ id: 10, title: 'Get DOKU payment gateway verified', area: 'launch', owner: 'Mario', status: 'doing', due: null, notes: 'Documents resubmitted.' },
		{ id: 11, title: 'Ship T&C and Privacy Policy to production', area: 'ops', owner: 'Trian', status: 'blocked', due: null, notes: 'Waiting on production PR.' },
		{ id: 12, title: 'Seed portal', area: 'ops', owner: 'Trian', status: 'done', due: null, notes: '' },
	],
	wikiPages: [
		{
			slug: 'welcome-to-nomi',
			space: 'company',
			audience: 'everyone',
			title: 'Welcome to Nomi',
			summary: 'Product promise and surfaces.',
			brainTab: 'overview',
			updatedAt: '2026-12-07T00:00:00.000Z',
			body: '# Welcome to Nomi\n\nLive handbook chapter.',
		},
	],
};

describe('Nomi Source Brain domain catalog', () => {
	it('covers all 8 sections, 12 built-in crew agents, 5 workspaces, and 7 domains', () => {
		expect(BRAIN_SECTIONS).toHaveLength(8);
		expect(CREW_ROSTER).toHaveLength(12);
		expect(WORKSPACES).toHaveLength(5);
		expect(NOMI_DOMAINS).toHaveLength(7);
		expect(ONBOARDING_STEPS.length).toBeGreaterThanOrEqual(8);
		expect(AGENT_BRIEFS.length).toBeGreaterThanOrEqual(4);
		expect(CREW_ROSTER.map((c) => c.name)).toContain('Sora');
		expect(CREW_ROSTER.map((c) => c.name)).toContain('Koda');
		expect(CREW_ROSTER.map((c) => c.name)).toContain('Iris');
	});

	it('gives the design engineer brief only repo paths that exist and the rules the repo enforces today', () => {
		const brief = AGENT_BRIEFS.find((b) => b.id === 'design-engineer');
		expect(brief).toBeDefined();
		const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../../../..');
		const paths = brief!.prompt.match(/(?:[\w.-]+\/)+[\w.-]+\.(?:md|ts|mjs|json|sh)\b/g) ?? [];
		expect(paths.length).toBeGreaterThanOrEqual(8);
		for (const path of paths) expect(existsSync(resolve(repoRoot, path)), path).toBe(true);
		for (const rule of ['/redesign', 'nomi_start_task', 'nomi_link_pr', 'BACKEND_TODO.md', 'test:twins', 'catalog.ts', 'npm run i18n', 'Closes KAN-', 'nomi-interface-craft', 'unverified']) {
			expect(brief!.prompt).toContain(rule);
		}
	});

	it('states the real number of bundled design skills wherever the design engineer brief counts them', () => {
		const brief = AGENT_BRIEFS.find((b) => b.id === 'design-engineer')!;
		const counts = [...`${brief.whenToUse}\n${brief.prompt}`.matchAll(/(\d+) design skills/g)].map((m) => Number(m[1]));
		expect(counts.length).toBeGreaterThan(0);
		for (const count of counts) expect(count).toBe(DESIGN_SKILLS.length);
	});

	it('contains zero placeholders anywhere in rendered knowledge or JSON context', () => {
		const full = renderLlmsFull(SAMPLE_SNAPSHOT);
		const ctx = JSON.stringify(buildAgentContext(SAMPLE_SNAPSHOT));
		const forbidden = [/lorem ipsum/i, /\bTBD\b/, /\bTODO\b(?!\.md)/, /\[LOKASI/i, /\[KEPUTUSAN/i, /coming soon/i, /replace me/i, /insert here/i];
		for (const pattern of forbidden) {
			expect(full).not.toMatch(pattern);
			expect(ctx).not.toMatch(pattern);
		}
	});

	it('renders llms.txt with portal endpoints and core agent rules', () => {
		const txt = renderLlmsTxt('https://portal.nomi.build/');
		expect(txt).toContain('https://portal.nomi.build/api/brain/llms-full.txt');
		expect(txt).toContain('https://portal.nomi.build/api/brain/context.json');
		expect(txt).toContain(BRAIN_BASELINE.stagingBranch);
		expect(txt).toContain('Zero AI attribution');
		expect(txt).toContain('Shipyard');
	});

	it('merges live portal members and open launch plan items into llms-full.txt and context.json', () => {
		const full = renderLlmsFull(SAMPLE_SNAPSHOT);
		expect(full).toContain('Mario — Founder (mario@nomi.build)');
		expect(full).toContain('Alfi — Content team');
		expect(full).not.toContain('Inactive —');
		expect(full).toContain('[DOING] (launch) Get DOKU payment gateway verified');
		expect(full).toContain('[BLOCKED] (ops) Ship T&C and Privacy Policy to production');
		expect(full).toContain('Completed plan items: 1');
		expect(full).toContain('Live Team Wiki Chapters');
		expect(full).toContain('Welcome to Nomi (/wiki/welcome-to-nomi)');

		const ctx = buildAgentContext(SAMPLE_SNAPSHOT);
		expect(ctx.live.members).toHaveLength(3);
		expect(ctx.live.planItems).toHaveLength(3);
		expect(ctx.live.wikiPages).toHaveLength(1);
	});

	it('searches across crew, workspaces, rules, commands, onboarding, and live snapshot', () => {
		expect(searchBrain('')).toEqual([]);
		expect(searchBrain('nomi-render').some((h) => h.section === 'architecture')).toBe(true);
		expect(searchBrain('stealth').some((h) => h.section === 'overview')).toBe(true);
		expect(searchBrain('pr-base.sh').some((h) => h.section === 'playbook')).toBe(true);
		expect(searchBrain('DOKU', SAMPLE_SNAPSHOT).some((h) => h.section === 'roadmap')).toBe(true);
		expect(searchBrain('Mario', SAMPLE_SNAPSHOT).some((h) => h.section === 'roadmap')).toBe(true);
	});
});
