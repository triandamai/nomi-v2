#!/usr/bin/env node
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const uxDir = process.env.NOMI_UX_DIR ?? join(here, '..', 'docs', 'ux');
const flowsDir = join(uxDir, 'flows');
const indexPath = join(uxDir, 'INDEX.md');

const usage = `Usage: node scripts/new-user-story.mjs <DOMAIN> <slug> "<title>" [--route <route>]...

  DOMAIN  upper-case area, existing or new: AUTH, HOME, CHAT, BUILD, APPS, INBOX, SET, SYS, MARKET…
  slug    kebab-case file slug, e.g. voice-notes
  title   short story title, e.g. "Record and send a voice note"
  --route a page under frontend-new/src/routes, e.g. /(app)/chat/[id] (repeatable)

Example: node scripts/new-user-story.mjs CHAT voice-notes "Record and send a voice note" --route "/(app)/chat/[id]"`;

function fail(message) {
	console.error(`${message}\n\n${usage}`);
	process.exit(1);
}

const args = process.argv.slice(2);
const routes = [];
const positional = [];
for (let i = 0; i < args.length; i++) {
	if (args[i] === '--route') routes.push(args[++i] ?? '');
	else if (args[i] === '-h' || args[i] === '--help') {
		console.log(usage);
		process.exit(0);
	} else positional.push(args[i]);
}

const [domain, slug, title] = positional;
if (!domain || !slug || !title) fail('Missing <DOMAIN>, <slug> or "<title>".');
if (!/^[A-Z]{2,10}$/.test(domain)) fail(`DOMAIN must be 2–10 upper-case letters, got "${domain}".`);
if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug)) fail(`slug must be kebab-case, got "${slug}".`);
if (title.includes('|')) fail('title cannot contain "|".');
for (const r of routes) if (!r.startsWith('/')) fail(`route must start with "/", got "${r}".`);

const used = readdirSync(flowsDir)
	.map((f) => f.match(new RegExp(`^${domain}-(\\d{2})-`)))
	.filter(Boolean)
	.map((m) => Number(m[1]));
const id = `${domain}-${String((used.length ? Math.max(...used) : 0) + 1).padStart(2, '0')}`;
const file = `${id}-${slug}.md`;
if (existsSync(join(flowsDir, file))) fail(`${file} already exists.`);

const routeList = routes.length ? routes.map((r) => `\`${r}\``).join(', ') : '`/`';
const template = readFileSync(join(flowsDir, '_TEMPLATE.md'), 'utf8');
const story = template
	.replace(/^# .+$/m, `# ${id} — ${title}`)
	.replace(/^- \*\*Status:\*\* .+$/m, '- **Status:** `proposed`')
	.replace(/^- \*\*Domain:\*\* .+$/m, `- **Domain:** ${domain}`)
	.replace(/^- \*\*Routes:\*\* .+$/m, `- **Routes:** ${routeList}`);

const row = `| [${id}](flows/${file}) | ${title} | ${routeList} | \`proposed\` |`;
const lines = readFileSync(indexPath, 'utf8').split('\n');
const heading = lines.findIndex((l) => l === `## ${domain}` || l.startsWith(`## ${domain} `));
let index;
if (heading === -1) {
	const body = lines.join('\n').replace(/\n+$/, '');
	index = `${body}\n\n## ${domain}\n\n| ID | Story | Routes | Status |\n|---|---|---|---|\n${row}\n`;
} else {
	let last = heading;
	for (let i = heading + 1; i < lines.length && !lines[i].startsWith('## '); i++) if (lines[i].startsWith('|')) last = i;
	lines.splice(last + 1, 0, row);
	index = lines.join('\n');
}

writeFileSync(join(flowsDir, file), story);
writeFileSync(indexPath, index);
console.log(`Created docs/ux/flows/${file} and added ${id} to docs/ux/INDEX.md.
Next: write the User story and Acceptance sections, then open your PR with the story in it.`);
