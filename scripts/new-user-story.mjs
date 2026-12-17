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

export function buildStarterFlow({ id, title, routes, previewUrl = null, happyPath = [], states = [] }) {
	const route = routes[0] ?? '/';
	const liveRoute = route.replace(/\/\([^)]+\)/g, '') || '/';
	const slugBase = id.toLowerCase();
	const steps = happyPath.length > 0
		? happyPath.slice(0, 2)
		: [`Open ${liveRoute} with real Indonesian builder context.`, 'Complete the primary action and review feedback.'];
	const emptyCopy =
		states.find((s) => s.name.toLowerCase() === 'empty')?.behaviour ??
		'First-visit empty state with one clear next action.';
	const errorCopy =
		states.find((s) => s.name.toLowerCase() === 'error')?.behaviour ??
		'Plain-language error state with retry and preserved input.';

	const fDesktop = `${slugBase}-desktop`;
	const fMobile = `${slugBase}-mobile`;
	const fEmpty = `${slugBase}-empty`;
	const fError = `${slugBase}-error`;

	return {
		version: 1,
		storyId: id,
		route,
		...(previewUrl ? { previewUrl } : {}),
		sections: [
			{ id: `${slugBase}-primary`, title: `${id} — ${title}`, frameIds: [fDesktop, fMobile] },
			{ id: `${slugBase}-states`, title: 'Edge & Recovery States', frameIds: [fEmpty, fError] },
		],
		frames: [
			{
				id: fDesktop,
				name: `${id} / Desktop · Populated`,
				x: 0,
				y: 0,
				width: 1280,
				height: 800,
				state: 'populated',
				viewport: 'desktop',
				platform: 'web',
				liveRoute,
				caption: steps[0] ?? title,
			},
			{
				id: fMobile,
				name: `${id} / Mobile · 390px`,
				x: 1420,
				y: 0,
				width: 390,
				height: 844,
				state: 'mobile',
				viewport: 'mobile',
				platform: 'web',
				liveRoute,
				caption: steps[1] ?? `Mobile reflow for ${liveRoute} at 390px.`,
			},
			{
				id: fEmpty,
				name: `${id} / Empty state`,
				x: 0,
				y: 940,
				width: 1280,
				height: 800,
				state: 'empty',
				viewport: 'desktop',
				platform: 'web',
				liveRoute,
				caption: emptyCopy,
			},
			{
				id: fError,
				name: `${id} / Error state`,
				x: 1420,
				y: 940,
				width: 390,
				height: 844,
				state: 'error',
				viewport: 'mobile',
				platform: 'web',
				liveRoute,
				caption: errorCopy,
			},
		],
		edges: [
			{
				id: `${slugBase}-e1`,
				fromFrameId: fDesktop,
				toFrameId: fMobile,
				fromSide: 'right',
				toSide: 'left',
				label: 'Mobile viewport',
				kind: 'branch',
			},
			{
				id: `${slugBase}-e2`,
				fromFrameId: fEmpty,
				toFrameId: fDesktop,
				fromSide: 'top',
				toSide: 'bottom',
				label: 'First action completes',
				kind: 'happy',
			},
			{
				id: `${slugBase}-e3`,
				fromFrameId: fDesktop,
				toFrameId: fError,
				fromSide: 'bottom',
				toSide: 'top',
				label: 'Request fails',
				kind: 'error',
			},
		],
	};
}

function fail(message) {
	console.error(`${message}\n\n${usage}`);
	process.exit(1);
}

function main() {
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
	const flowFile = `${id}-${slug}.flow.json`;
	if (existsSync(join(flowsDir, file))) fail(`${file} already exists.`);

	const routeList = routes.length ? routes.map((r) => `\`${r}\``).join(', ') : '`/`';
	const flowRel = `docs/ux/flows/${flowFile}`;
	const template = readFileSync(join(flowsDir, '_TEMPLATE.md'), 'utf8');
	const story = template
		.replace(/^# .+$/m, `# ${id} — ${title}`)
		.replace(/^- \*\*Status:\*\* .+$/m, '- **Status:** `proposed`')
		.replace(/^- \*\*Domain:\*\* .+$/m, `- **Domain:** ${domain}`)
		.replace(/^- \*\*Routes:\*\* .+$/m, `- **Routes:** ${routeList}`)
		.replace(/^- \*\*Flow:\*\* .+$/m, `- **Flow:** \`${flowRel}\``);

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

	const flowDoc = buildStarterFlow({ id, title, routes: routes.length ? routes : ['/'] });
	writeFileSync(join(flowsDir, file), story);
	writeFileSync(join(flowsDir, flowFile), `${JSON.stringify(flowDoc, null, 2)}\n`);
	writeFileSync(indexPath, index);
	console.log(`Created docs/ux/flows/${file}, ${flowRel}, and added ${id} to docs/ux/INDEX.md.
Next: build the UI on $lib/ui/, then run npm run flows:snap inside frontend-new/ to capture real Dark & Light screenshots.`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
	main();
}
