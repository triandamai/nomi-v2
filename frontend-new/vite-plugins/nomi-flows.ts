import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import type { Plugin } from 'vite';
import type { FlowCatalog, FlowDeployEntry, FlowDomainMeta, FlowStoryRecord, NomiFlowDocument, StoryStatus } from '../src/lib/flows/types.ts';

const VIRTUAL_ID = 'virtual:nomi-flows';
const RESOLVED_ID = `\0${VIRTUAL_ID}`;
const CAPTURES_INDEX_ID = 'virtual:nomi-flow-captures';
const RESOLVED_CAPTURES_INDEX_ID = `\0${CAPTURES_INDEX_ID}`;
const CAPTURES_STORY_PREFIX = 'virtual:nomi-flow-captures/';
const RESOLVED_CAPTURES_STORY_PREFIX = `\0${CAPTURES_STORY_PREFIX}`;

const SAFE_FLOW_NAME = /^[A-Z]{2,10}-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*\.flow\.json$/;
const REPO_URL = 'https://github.com/triandamai/nomi-v2';

function extractField(text: string, name: string): string {
	const m = text.match(new RegExp(`^- \\*\\*${name}:\\*\\*\\s*(.+)$`, 'm'));
	return m ? m[1].trim() : '';
}

function parseSections(text: string): Record<string, string> {
	const out: Record<string, string> = {};
	for (const part of text.split(/^## /m).slice(1)) {
		const [heading, ...rest] = part.split('\n');
		out[heading.trim()] = rest.join('\n').trim();
	}
	return out;
}

function parseListLines(block: string | undefined): string[] {
	if (!block) return [];
	return block
		.split('\n')
		.map((line) => line.replace(/^\s*(?:[-*]|\d+\.)\s+/, '').trim())
		.filter((line) => line.length > 0 && !/^not designed yet/i.test(line));
}

function parseStateRows(block: string | undefined): { name: string; behaviour: string }[] {
	if (!block) return [];
	const rows: { name: string; behaviour: string }[] = [];
	for (const m of block.matchAll(/^\|\s*\*\*([^*]+)\*\*\s*\|\s*([^|]+)\|/gm)) {
		rows.push({ name: m[1].trim(), behaviour: m[2].trim() });
	}
	return rows;
}

function parseDomains(indexPath: string): FlowDomainMeta[] {
	if (!existsSync(indexPath)) return [];
	const text = readFileSync(indexPath, 'utf8');
	const domains: FlowDomainMeta[] = [];
	for (const m of text.matchAll(/^## ([A-Z]{2,10})(?:\s+—\s+(.+))?$/gm)) {
		domains.push({ id: m[1], title: m[2]?.trim() || m[1] });
	}
	return domains;
}

function safeGit(repoRoot: string, args: string[]): string {
	try {
		return execFileSync('git', args, { cwd: repoRoot, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
	} catch {
		return '';
	}
}

function buildDeploys(repoRoot: string, currentEnv: 'local' | 'staging' | 'production', currentBranch: string, currentSha: string): FlowDeployEntry[] {
	const fromEnv = process.env.FLOWS_DEPLOYS_JSON;
	if (fromEnv) {
		try {
			const parsed = JSON.parse(fromEnv);
			if (Array.isArray(parsed) && parsed.length > 0) return parsed as FlowDeployEntry[];
		} catch {
			/* ignore malformed env */
		}
	}

	const manifestPath = join(repoRoot, 'docs/ux/deploys.json');
	const saved: FlowDeployEntry[] = [];
	if (existsSync(manifestPath)) {
		try {
			const parsed = JSON.parse(readFileSync(manifestPath, 'utf8'));
			if (Array.isArray(parsed)) saved.push(...(parsed as FlowDeployEntry[]));
		} catch {
			/* ignore malformed file */
		}
	}

	const stagingUrl = process.env.PUBLIC_FLOWS_STAGING_URL || 'https://nomi-gallery-staging.nomi.workers.dev/flows';
	const prodUrl = process.env.PUBLIC_FLOWS_PROD_URL || 'https://nomi-gallery.nomi.workers.dev/flows';

	const gitLines = safeGit(repoRoot, ['log', '-n', '10', '--pretty=format:%H%x1f%h%x1f%s%x1f%an%x1f%cI%x1f%D']).split('\n').filter(Boolean);
	const fromGit: FlowDeployEntry[] = gitLines.map((line, index) => {
		const [fullSha, shortSha, subject, author, iso, refs] = line.split('\x1f');
		const prMatch = subject?.match(/#(\d+)/);
		const isProdTag = /\btag:\s*v\d+\.\d+\.\d+(?!-staging)/.test(refs ?? '');
		const isStagingTag = /\btag:\s*v\d+\.\d+\.\d+-staging/.test(refs ?? '');
		const env: FlowDeployEntry['env'] = isProdTag ? 'production' : isStagingTag || index === 0 ? 'staging' : 'branch';
		const branchName = isProdTag ? 'main' : isStagingTag ? currentBranch : currentBranch || 'staging';
		const baseUrl = env === 'production' ? prodUrl : stagingUrl;
		return {
			id: `git-${shortSha}`,
			env,
			branch: branchName,
			sha: shortSha || currentSha,
			title: subject || 'Latest workspace commit',
			author: author || 'team',
			deployedAt: iso || new Date().toISOString(),
			prNumber: prMatch ? Number(prMatch[1]) : undefined,
			commitUrl: fullSha ? `${REPO_URL}/commit/${fullSha}` : undefined,
			runUrl: `${REPO_URL}/actions`,
			url: currentEnv === 'local' ? '/flows' : baseUrl,
			deployedBy: index === 0 ? (currentEnv === 'local' ? 'local dev' : 'github-actions[bot]') : 'github-actions[bot]',
			current: index === 0,
		};
	});

	const merged = [...saved, ...fromGit];
	if (merged.length === 0) {
		merged.push({
			id: 'current-local',
			env: currentEnv === 'production' ? 'production' : 'staging',
			branch: currentBranch || 'main',
			sha: currentSha || 'local',
			title: 'Current workspace flows',
			author: 'team',
			deployedAt: new Date().toISOString(),
			url: '/flows',
			deployedBy: 'local dev',
			current: true,
		});
	}
	return merged;
}

function collectCapturePathsFromFlowJson(flowJson: string | null): string[] {
	if (!flowJson) return [];
	try {
		const doc = JSON.parse(flowJson) as Partial<NomiFlowDocument>;
		if (!Array.isArray(doc.frames)) return [];
		const paths = new Set<string>();
		for (const frame of doc.frames) {
			if (frame?.captures?.dark) paths.add(frame.captures.dark);
			if (frame?.captures?.light) paths.add(frame.captures.light);
		}
		return [...paths].sort();
	} catch {
		return [];
	}
}

function countCapturedFramesInJson(flowJson: string | null): number {
	if (!flowJson) return 0;
	try {
		const doc = JSON.parse(flowJson) as Partial<NomiFlowDocument>;
		if (!Array.isArray(doc.frames)) return 0;
		return doc.frames.filter((f) => Boolean(f?.captures?.dark || f?.captures?.light)).length;
	} catch {
		return 0;
	}
}

function encodeCaptureDataUri(absPath: string): string | null {
	if (!existsSync(absPath)) return null;
	const ext = extname(absPath).toLowerCase();
	const mime = ext === '.png' ? 'image/png' : ext === '.jpg' || ext === '.jpeg' ? 'image/jpeg' : 'image/webp';
	const b64 = readFileSync(absPath).toString('base64');
	return `data:${mime};base64,${b64}`;
}

export function loadFlowCatalog(repoRoot: string): FlowCatalog {
	const uxDir = join(repoRoot, 'docs', 'ux');
	const flowsDir = join(uxDir, 'flows');
	const domains = parseDomains(join(uxDir, 'INDEX.md'));
	const stories: FlowStoryRecord[] = [];

	if (existsSync(flowsDir)) {
		const mdFiles = readdirSync(flowsDir)
			.filter((f) => f.endsWith('.md') && !f.startsWith('_'))
			.sort();
		for (const file of mdFiles) {
			const text = readFileSync(join(flowsDir, file), 'utf8');
			const head = text.match(/^# ([A-Z]+-\d{2}) — (.+)$/m);
			if (!head) continue;
			const id = head[1];
			const title = head[2].trim();
			const slug = file.replace(new RegExp(`^${id}-`), '').replace(/\.md$/, '');
			const status = (extractField(text, 'Status').replace(/`/g, '') || 'proposed') as StoryStatus;
			const domain = extractField(text, 'Domain') || id.split('-')[0];
			const routesField = extractField(text, 'Routes');
			const routes = [...routesField.matchAll(/`(\/[^`]*)`/g)].map((m) => m[1]);
			const previewRaw = extractField(text, 'Preview').replace(/`/g, '');
			const previewUrl = previewRaw && previewRaw !== 'none yet' ? previewRaw : null;
			const prRaw = extractField(text, 'PR').replace(/`/g, '');
			const pr = prRaw && prRaw !== 'none yet' ? prRaw : null;
			const flowField = extractField(text, 'Flow').replace(/`/g, '');
			const defaultFlowRel = `docs/ux/flows/${id}-${slug}.flow.json`;
			const flowRel = flowField && flowField !== 'none yet' ? flowField : existsSync(join(repoRoot, defaultFlowRel)) ? defaultFlowRel : null;
			const flowAbs = flowRel ? join(repoRoot, flowRel) : null;
			const flowJson = flowAbs && existsSync(flowAbs) ? readFileSync(flowAbs, 'utf8') : null;
			const sections = parseSections(text);
			const components = [...(sections.Components ?? '').matchAll(/`(src\/lib\/ui\/[^`]+\.svelte)`/g)].map((m) => m[1]);
			const routeFiles = routes
				.map((r) => {
					const clean = r === '/' ? '' : r.replace(/^\//, '');
					const rel = clean ? `frontend-new/src/routes/${clean}/+page.svelte` : 'frontend-new/src/routes/+page.svelte';
					return existsSync(join(repoRoot, rel)) ? rel : null;
				})
				.filter((p): p is string => p !== null);

			stories.push({
				id,
				slug,
				file,
				domain,
				title,
				status,
				routes,
				routeFiles,
				previewUrl,
				pr,
				flowPath: flowJson ? flowRel : null,
				flowJson,
				capturedFrameCount: countCapturedFramesInJson(flowJson),
				userStory: sections['User story'] ?? '',
				acceptance: parseListLines(sections.Acceptance),
				happyPath: parseListLines(sections['Happy path']),
				states: parseStateRows(sections.States),
				components,
			});
		}
	}

	const appVersion = process.env.APP_VERSION || '';
	const currentEnv: FlowCatalog['currentEnv'] =
		process.env.FLOWS_ENV === 'production' || (/^v\d+\.\d+\.\d+$/.test(appVersion))
			? 'production'
			: process.env.FLOWS_ENV === 'staging' || appVersion.includes('staging')
				? 'staging'
				: 'local';
	const currentBranch = process.env.FLOWS_BRANCH || safeGit(repoRoot, ['rev-parse', '--abbrev-ref', 'HEAD']) || 'local';
	const currentSha = process.env.FLOWS_SHA || safeGit(repoRoot, ['rev-parse', '--short', 'HEAD']) || 'dev';

	return {
		stories,
		domains,
		deploys: buildDeploys(repoRoot, currentEnv, currentBranch, currentSha),
		currentEnv,
		currentBranch,
		currentSha,
		generatedAt: new Date().toISOString(),
	};
}

function linkFlowInStoryMarkdown(mdPath: string, flowRel: string) {
	if (!existsSync(mdPath)) return;
	const text = readFileSync(mdPath, 'utf8');
	if (/^- \*\*Flow:\*\*/m.test(text)) {
		const updated = text.replace(/^- \*\*Flow:\*\*.+$/m, `- **Flow:** \`${flowRel}\``);
		if (updated !== text) writeFileSync(mdPath, updated);
		return;
	}
	const updated = text.replace(/^- \*\*Preview:\*\*.*$/m, (line) => `${line}\n- **Flow:** \`${flowRel}\``);
	if (updated !== text) writeFileSync(mdPath, updated);
}

export function nomiFlows(): Plugin {
	let repoRoot = '';
	let flowsDir = '';

	return {
		name: 'nomi-flows',
		configResolved(config) {
			repoRoot = resolve(config.root, '..');
			flowsDir = join(repoRoot, 'docs', 'ux', 'flows');
		},
		resolveId(source) {
			if (source === VIRTUAL_ID) return RESOLVED_ID;
			if (source === CAPTURES_INDEX_ID) return RESOLVED_CAPTURES_INDEX_ID;
			if (source.startsWith(CAPTURES_STORY_PREFIX)) return `\0${source}`;
		},
		load(loadId) {
			if (loadId === RESOLVED_ID) {
				const indexPath = join(repoRoot, 'docs', 'ux', 'INDEX.md');
				if (existsSync(indexPath)) this.addWatchFile(indexPath);
				if (existsSync(flowsDir)) {
					for (const entry of readdirSync(flowsDir)) {
						if (entry.endsWith('.md') || entry.endsWith('.flow.json')) {
							this.addWatchFile(join(flowsDir, entry));
						}
					}
				}
				const catalog = loadFlowCatalog(repoRoot);
				return `export default ${JSON.stringify(catalog)};\n`;
			}

			if (loadId === RESOLVED_CAPTURES_INDEX_ID) {
				const catalog = loadFlowCatalog(repoRoot);
				const entries: string[] = [];
				for (const story of catalog.stories) {
					const paths = collectCapturePathsFromFlowJson(story.flowJson);
					if (paths.length === 0) continue;
					entries.push(`\t${JSON.stringify(story.id)}: () => import(${JSON.stringify(`${CAPTURES_STORY_PREFIX}${story.id}`)}),`);
				}
				return `export const storyCaptureLoaders = {\n${entries.join('\n')}\n};\n`;
			}

			if (loadId.startsWith(RESOLVED_CAPTURES_STORY_PREFIX)) {
				const storyId = loadId.slice(RESOLVED_CAPTURES_STORY_PREFIX.length);
				const catalog = loadFlowCatalog(repoRoot);
				const story = catalog.stories.find((s) => s.id === storyId);
				const images: Record<string, string> = {};
				const inspect: Record<string, unknown[]> = {};
				if (story) {
					if (story.flowPath) this.addWatchFile(join(repoRoot, story.flowPath));
					for (const rel of collectCapturePathsFromFlowJson(story.flowJson)) {
						const abs = join(repoRoot, rel);
						if (existsSync(abs)) {
							this.addWatchFile(abs);
							const uri = encodeCaptureDataUri(abs);
							if (uri) images[rel] = uri;
						}
						const inspectRel = rel.replace(/\.webp$/, '.inspect.json');
						const inspectAbs = join(repoRoot, inspectRel);
						if (existsSync(inspectAbs)) {
							this.addWatchFile(inspectAbs);
							try {
								const parsed = JSON.parse(readFileSync(inspectAbs, 'utf8'));
								if (Array.isArray(parsed)) inspect[rel] = parsed;
							} catch {
								/* ignore malformed inspect map */
							}
						}
					}
				}
				return `export default ${JSON.stringify({ images, inspect })};\n`;
			}
		},
		hotUpdate({ file }) {
			if (!file.startsWith(join(repoRoot, 'docs', 'ux'))) return;
			for (const [id, mod] of this.environment.moduleGraph.idToModuleMap) {
				if (id === RESOLVED_ID || id === RESOLVED_CAPTURES_INDEX_ID || id.startsWith(RESOLVED_CAPTURES_STORY_PREFIX)) {
					this.environment.moduleGraph.invalidateModule(mod);
				}
			}
		},
		configureServer(server) {
			server.middlewares.use('/__flows/create-story', (req, res, next) => {
				if (req.method !== 'POST') {
					next();
					return;
				}
				let body = '';
				req.on('data', (chunk) => {
					body += chunk;
					if (body.length > 64_000) req.destroy();
				});
				req.on('end', () => {
					res.setHeader('Content-Type', 'application/json');
					try {
						const payload = JSON.parse(body) as { domain?: string; slug?: string; title?: string; route?: string };
						const domain = (payload.domain ?? '').trim().toUpperCase();
						const slug = (payload.slug ?? '').trim().toLowerCase();
						const title = (payload.title ?? '').trim();
						const route = (payload.route ?? '/').trim();
						if (!/^[A-Z]{2,10}$/.test(domain) || !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug) || !title || !route.startsWith('/')) {
							res.statusCode = 400;
							res.end(JSON.stringify({ ok: false, message: 'Provide a valid domain, kebab-case slug, title, and route starting with /.' }));
							return;
						}
						const scaffolder = join(repoRoot, 'scripts', 'new-user-story.mjs');
						execFileSync('node', [scaffolder, domain, slug, title, '--route', route], {
							cwd: repoRoot,
							encoding: 'utf8',
							stdio: ['ignore', 'pipe', 'pipe'],
						});
						const updatedCatalog = loadFlowCatalog(repoRoot);
						const created = updatedCatalog.stories.find((s) => s.domain === domain && s.slug === slug) ?? null;
						const mod = server.moduleGraph.getModuleById(RESOLVED_ID);
						if (mod) server.moduleGraph.invalidateModule(mod);
						res.statusCode = 200;
						res.end(JSON.stringify({ ok: true, story: created, domains: updatedCatalog.domains }));
					} catch {
						res.statusCode = 400;
						res.end(JSON.stringify({ ok: false, message: 'Could not create user story. Check that the slug does not already exist.' }));
					}
				});
			});

			server.middlewares.use('/__flows/save', (req, res, next) => {
				if (req.method !== 'POST') {
					next();
					return;
				}
				let body = '';
				req.on('data', (chunk) => {
					body += chunk;
					if (body.length > 2_000_000) req.destroy();
				});
				req.on('end', () => {
					res.setHeader('Content-Type', 'application/json');
					try {
						const payload = JSON.parse(body) as { file?: string; json?: string };
						const file = payload.file?.trim() ?? '';
						if (!SAFE_FLOW_NAME.test(file)) {
							res.statusCode = 400;
							res.end(JSON.stringify({ ok: false, message: 'Invalid .flow.json filename' }));
							return;
						}
						const parsed = JSON.parse(payload.json ?? '');
						if (!parsed || typeof parsed !== 'object' || parsed.version !== 1 || !Array.isArray(parsed.frames)) {
							res.statusCode = 400;
							res.end(JSON.stringify({ ok: false, message: 'Invalid .flow.json document structure' }));
							return;
						}
						const flowPath = join(flowsDir, file);
						writeFileSync(flowPath, `${JSON.stringify(parsed, null, 2)}\n`, 'utf8');
						const mdPath = join(flowsDir, file.replace(/\.flow\.json$/, '.md'));
						linkFlowInStoryMarkdown(mdPath, `docs/ux/flows/${file}`);
						const mod = server.moduleGraph.getModuleById(RESOLVED_ID);
						if (mod) server.moduleGraph.invalidateModule(mod);
						res.statusCode = 200;
						res.end(JSON.stringify({ ok: true, path: `docs/ux/flows/${file}` }));
					} catch {
						res.statusCode = 400;
						res.end(JSON.stringify({ ok: false, message: 'Could not save .flow.json file' }));
					}
				});
			});
		},
	};
}
