import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { validateNomiFlow } from '../../flows/document';
import type { NomiFlowDocument } from '../../flows/types';

const repoRoot = fileURLToPath(new URL('../../../../../', import.meta.url));
const uxDir = join(repoRoot, 'docs/ux');
const flowsDir = join(uxDir, 'flows');
const routesDir = join(repoRoot, 'frontend-new/src/routes');
const appSrc = join(repoRoot, 'frontend-new/src');
const scaffolder = join(repoRoot, 'scripts/new-user-story.mjs');

const STATUSES = ['proposed', 'designed', 'building', 'shipped', 'deprecated'] as const;
type Status = (typeof STATUSES)[number];
const RANK: Record<Status, number> = { proposed: 0, designed: 1, building: 2, shipped: 3, deprecated: -1 };
const UNCOVERED_PREFIXES = ['/admin', '/design-system', '/ds', '/flows', '/redesign'];
const SHARED_DS_IMPORTS = ['$lib/ds/agents/Mascot.svelte', '$lib/ds/agents/crew', '$lib/ds/foundations/Icon.svelte'];
const STATE_ROWS = ['Empty', 'Loading', 'Error', 'Populated', 'Mobile'];
const NOT_DESIGNED = /not designed/i;
const PLACEHOLDER = /\b(TODO|TBD|FIXME|lorem ipsum)\b|<(DOMAIN|ID|title|route|slug)>/i;

type Story = {
	file: string;
	id: string;
	title: string;
	status: Status;
	fields: Record<string, string>;
	sections: Record<string, string>;
	routes: string[];
};

function field(text: string, name: string): string {
	const m = text.match(new RegExp(`^- \\*\\*${name}:\\*\\*\\s*(.+)$`, 'm'));
	return m ? m[1].trim() : '';
}

function parseStory(file: string): Story {
	const text = readFileSync(join(flowsDir, file), 'utf8');
	const head = text.match(/^# ([A-Z]+-\d{2}) — (.+)$/m);
	const sections: Record<string, string> = {};
	for (const part of text.split(/^## /m).slice(1)) {
		const [name, ...body] = part.split('\n');
		sections[name.trim()] = body.join('\n').trim();
	}
	const fields: Record<string, string> = {};
	for (const name of ['Status', 'Domain', 'Routes', 'Backend', 'Preview', 'Flow', 'PR', 'E2E', 'Superseded by']) fields[name] = field(text, name);
	const status = fields.Status.replace(/`/g, '') as Status;
	const routes = [...fields.Routes.matchAll(/`(\/[^`]*)`/g)].map((m) => m[1]);
	return { file, id: head?.[1] ?? '', title: head?.[2]?.trim() ?? '', status, fields, sections, routes };
}

function storyFiles(): string[] {
	return readdirSync(flowsDir)
		.filter((f) => f.endsWith('.md') && !f.startsWith('_'))
		.sort();
}

function pageRoutes(dir = routesDir): string[] {
	const out: string[] = [];
	for (const entry of readdirSync(dir)) {
		const full = join(dir, entry);
		if (statSync(full).isDirectory()) out.push(...pageRoutes(full));
		else if (entry === '+page.svelte') out.push('/' + relative(routesDir, dir).replace(/\\/g, '/'));
	}
	return out.map((r) => (r === '/' ? '/' : r.replace(/\/$/, ''))).sort();
}

function routeDsImports(route: string): string[] {
	const dir = join(routesDir, route);
	const hits: string[] = [];
	for (const entry of readdirSync(dir)) {
		const full = join(dir, entry);
		if (statSync(full).isDirectory() || !/\.(svelte|ts)$/.test(entry) || entry.includes('.test.')) continue;
		for (const m of readFileSync(full, 'utf8').matchAll(/from\s+['"](\$lib\/ds\/[^'"]+)['"]/g)) {
			if (!SHARED_DS_IMPORTS.some((ok) => m[1].startsWith(ok))) hits.push(`${entry} → ${m[1]}`);
		}
	}
	return hits;
}

function indexRows(): Map<string, { file: string; status: string; title: string }> {
	const text = readFileSync(join(uxDir, 'INDEX.md'), 'utf8');
	const rows = new Map<string, { file: string; status: string; title: string }>();
	for (const m of text.matchAll(/^\| \[([A-Z]+-\d{2})\]\(flows\/([^)]+)\) \| ([^|]+) \| [^|]* \| `([a-z]+)` \|$/gm)) {
		rows.set(m[1], { file: m[2], title: m[3].trim(), status: m[4] });
	}
	return rows;
}

describe('ux flow library (docs/ux)', () => {
	const stories = storyFiles().map(parseStory);

	it('names every story file <DOMAIN>-<NN>-<slug>.md with a matching heading and a unique id', () => {
		const problems: string[] = [];
		const seen = new Set<string>();
		for (const s of stories) {
			const m = s.file.match(/^([A-Z]+-\d{2})-[a-z0-9]+(-[a-z0-9]+)*\.md$/);
			if (!m) problems.push(`${s.file}: file name must be <DOMAIN>-<NN>-<kebab-slug>.md`);
			else if (m[1] !== s.id) problems.push(`${s.file}: heading id ${s.id || '(missing)'} must be ${m[1]}`);
			if (seen.has(s.id)) problems.push(`${s.file}: duplicate id ${s.id}`);
			seen.add(s.id);
		}
		expect(problems).toEqual([]);
	});

	it('keeps docs/ux/INDEX.md in two-way sync with docs/ux/flows/', () => {
		const rows = indexRows();
		const problems: string[] = [];
		for (const s of stories) {
			const row = rows.get(s.id);
			if (!row) problems.push(`${s.id}: missing from docs/ux/INDEX.md — add a row (node scripts/new-user-story.mjs adds it for you)`);
			else {
				if (row.file !== s.file) problems.push(`${s.id}: INDEX links flows/${row.file}, file is flows/${s.file}`);
				if (row.status !== s.status) problems.push(`${s.id}: INDEX says \`${row.status}\`, story says \`${s.status}\``);
				if (row.title !== s.title) problems.push(`${s.id}: INDEX title "${row.title}" differs from story title "${s.title}"`);
			}
		}
		for (const id of rows.keys()) if (!stories.some((s) => s.id === id)) problems.push(`${id}: INDEX row has no story file`);
		expect(problems).toEqual([]);
	});

	it('requires more detail as a story moves from proposed to shipped', () => {
		const problems: string[] = [];
		for (const s of stories) {
			const p = (msg: string) => problems.push(`${s.id}: ${msg}`);
			if (!STATUSES.includes(s.status)) {
				p(`status must be one of ${STATUSES.join(', ')}`);
				continue;
			}
			if (!s.fields.Domain) p('needs a Domain field');
			if (!s.routes.length) p('needs at least one route in Routes');
			for (const name of ['User story', 'Acceptance']) if (!s.sections[name]) p(`needs a "## ${name}" section`);
			if (s.status === 'deprecated') {
				const by = s.fields['Superseded by'].replace(/`/g, '');
				if (!stories.some((o) => o.id === by)) p('deprecated stories need "Superseded by:" pointing at an existing story');
				continue;
			}
			if (RANK[s.status] >= RANK.designed) {
				for (const name of ['Happy path', 'States', 'Viewports', 'Components', 'Design system decisions', 'Verification']) {
					if (!s.sections[name]) p(`${s.status} stories need a "## ${name}" section`);
				}
				for (const row of STATE_ROWS) {
					if (!new RegExp(`^\\| \\*\\*${row}\\*\\* \\|`, 'm').test(s.sections.States ?? '')) p(`States table needs a **${row}** row`);
				}
				if (!/src\/lib\/ui\/\S+\.svelte/.test(s.sections.Components ?? '')) p('Components must name at least one src/lib/ui block');
				if (!s.fields.Preview) p('designed stories need a Preview link');
			}
			if (RANK[s.status] >= RANK.building) {
				if (NOT_DESIGNED.test(s.sections.States ?? '')) p('every state must be designed before building starts');
				if (!/#\d+/.test(s.fields.PR)) p('building stories need the PR number (PR: #123)');
			}
			if (s.status === 'shipped') {
				const e2e = s.fields.E2E.replace(/`/g, '');
				if (!e2e || !existsSync(join(repoRoot, e2e))) p('shipped stories need an E2E path that exists');
				if (/- \[ \]/.test(s.sections.Verification ?? '')) p('shipped stories need every Verification box ticked');
				for (const route of s.routes) for (const hit of routeDsImports(route)) p(`shipped route ${route} still imports the old design system: ${hit}`);
			}
		}
		expect(problems).toEqual([]);
	});

	it('only names routes and src/lib/ui files that exist, and has no placeholders', () => {
		const pages = new Set(pageRoutes());
		const problems: string[] = [];
		for (const s of stories) {
			const text = readFileSync(join(flowsDir, s.file), 'utf8');
			for (const r of s.routes) if (!pages.has(r)) problems.push(`${s.id}: route ${r} has no +page.svelte in frontend-new/src/routes`);
			for (const m of text.matchAll(/`src\/(lib\/ui\/[^`]+\.svelte)`/g)) {
				if (!existsSync(join(appSrc, m[1]))) problems.push(`${s.id}: src/${m[1]} does not exist`);
			}
			if (PLACEHOLDER.test(text)) problems.push(`${s.id}: replace placeholder text (${text.match(PLACEHOLDER)?.[0]})`);
		}
		expect(problems).toEqual([]);
	});

	it('covers every user-facing page with at least one story', () => {
		const covered = new Set(stories.filter((s) => s.status !== 'deprecated').flatMap((s) => s.routes));
		const missing = pageRoutes()
			.filter((r) => !UNCOVERED_PREFIXES.some((p) => r === p || r.startsWith(p + '/')))
			.filter((r) => !covered.has(r))
			.map((r) => `${r}: no user story covers this page — run node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" --route ${r}`);
		expect(missing).toEqual([]);
	});

	it('forbids .pen files in docs/ux/flows/ and validates every .flow.json manifest and capture file', () => {
		const storyBases = new Set(stories.map((s) => s.file.replace(/\.md$/, '')));
		const entries = readdirSync(flowsDir);
		const problems: string[] = [];

		for (const penFile of entries.filter((f) => f.endsWith('.pen')).sort()) {
			problems.push(`${penFile}: .pen files are retired from docs/ux/flows/ — use .flow.json + npm run flows:snap instead`);
		}

		const flowFiles = entries.filter((f) => f.endsWith('.flow.json')).sort();
		for (const flowFile of flowFiles) {
			const base = flowFile.replace(/\.flow\.json$/, '');
			if (!storyBases.has(base)) {
				problems.push(`${flowFile}: orphan .flow.json without matching docs/ux/flows/${base}.md`);
				continue;
			}
			const raw = readFileSync(join(flowsDir, flowFile), 'utf8');
			const errs = validateNomiFlow(raw);
			for (const err of errs) {
				problems.push(`${flowFile}: ${err}`);
			}
			if (errs.length === 0) {
				const doc = JSON.parse(raw) as NomiFlowDocument;
				for (const frame of doc.frames) {
					if (frame.captures?.dark && !existsSync(join(repoRoot, frame.captures.dark))) {
						problems.push(`${flowFile}: missing dark capture ${frame.captures.dark} — run npm run flows:snap`);
					}
					if (frame.captures?.light && !existsSync(join(repoRoot, frame.captures.light))) {
						problems.push(`${flowFile}: missing light capture ${frame.captures.light} — run npm run flows:snap`);
					}
				}
			}
		}

		for (const s of stories) {
			const flowRef = s.fields.Flow.replace(/`/g, '');
			if (flowRef && flowRef !== 'none yet' && !existsSync(join(repoRoot, flowRef))) {
				problems.push(`${s.id}: Flow path ${flowRef} does not exist — generate it via /flows or npm run flows:snap`);
			}
		}

		expect(problems).toEqual([]);
	});
});

describe('scripts/new-user-story.mjs', () => {
	function sandbox() {
		const dir = mkdtempSync(join(tmpdir(), 'nomi-ux-'));
		cpSync(uxDir, join(dir, 'ux'), { recursive: true });
		return dir;
	}
	const run = (dir: string, args: string[]) =>
		execFileSync('node', [scaffolder, ...args], { env: { ...process.env, NOMI_UX_DIR: join(dir, 'ux') }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

	it('adds the next free id in a domain, writes the file and its INDEX row', () => {
		const dir = sandbox();
		try {
			const before = readdirSync(join(dir, 'ux/flows')).filter((f) => f.startsWith('CHAT-') && f.endsWith('.md')).length;
			const out = run(dir, ['CHAT', 'voice-notes', 'Record and send a voice note', '--route', '/(app)/chat/[id]']);
			const next = `CHAT-${String(before + 1).padStart(2, '0')}`;
			expect(out).toContain(`${next}-voice-notes.md`);
			const file = readFileSync(join(dir, `ux/flows/${next}-voice-notes.md`), 'utf8');
			expect(file).toMatch(new RegExp(`^# ${next} — Record and send a voice note$`, 'm'));
			expect(file).toContain('- **Status:** `proposed`');
			expect(file).toContain('`/(app)/chat/[id]`');
			expect(file).toContain(`- **Flow:** \`docs/ux/flows/${next}-voice-notes.flow.json\``);
			const flowRaw = readFileSync(join(dir, `ux/flows/${next}-voice-notes.flow.json`), 'utf8');
			expect(validateNomiFlow(flowRaw)).toEqual([]);
			const index = readFileSync(join(dir, 'ux/INDEX.md'), 'utf8');
			expect(index).toContain(`| [${next}](flows/${next}-voice-notes.md) | Record and send a voice note | \`/(app)/chat/[id]\` | \`proposed\` |`);
			expect(index.indexOf(`[${next}]`)).toBeGreaterThan(index.indexOf('[CHAT-01]'));
			expect(index.indexOf(`[${next}]`)).toBeLessThan(index.indexOf('## BUILD'));
		} finally {
			rmSync(dir, { recursive: true, force: true });
		}
	});

	it('opens a new domain section at the end of INDEX for a domain that does not exist yet', () => {
		const dir = sandbox();
		try {
			run(dir, ['GALLERY', 'browse-templates', 'Browse community templates', '--route', '/(app)']);
			const index = readFileSync(join(dir, 'ux/INDEX.md'), 'utf8');
			expect(index).toMatch(/## GALLERY\n\n\| ID \| Story \| Routes \| Status \|\n\|---\|---\|---\|---\|\n\| \[GALLERY-01\]/);
		} finally {
			rmSync(dir, { recursive: true, force: true });
		}
	});

	it('refuses a bad domain or slug without writing anything', () => {
		const dir = sandbox();
		try {
			const before = readdirSync(join(dir, 'ux/flows')).length;
			expect(() => run(dir, ['chat', 'Voice Notes', 'x'])).toThrow();
			expect(readdirSync(join(dir, 'ux/flows')).length).toBe(before);
		} finally {
			rmSync(dir, { recursive: true, force: true });
		}
	});
});
