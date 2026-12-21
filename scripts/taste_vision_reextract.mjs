#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { crawlUrl } from './taste_extract_crawl.mjs';
import {
	synthesizeBrandSystem,
	enrichWithVisionAgy,
	renderTasteCardMarkdown,
	parseCliArgs,
} from './taste_extract_synth.mjs';
import { buildReferenceIndex } from './taste_index.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..');

function loadSeedLookup(repoRoot = REPO_ROOT) {
	const map = new Map();
	const seedFiles = [
		path.join(repoRoot, 'eval', 'sora-lab', 'reference-seeds-100.json'),
		path.join(repoRoot, 'eval', 'sora-lab', 'reference-seeds-300-global.json'),
	];
	for (const file of seedFiles) {
		if (!fs.existsSync(file)) continue;
		try {
			const data = JSON.parse(fs.readFileSync(file, 'utf8'));
			for (const entry of [...(data.primary || []), ...(data.reserve || [])]) {
				if (entry?.slug && entry?.url) map.set(entry.slug, entry);
			}
		} catch {
			// Ignore malformed seed file
		}
	}
	return map;
}

function readJsonSafe(filePath) {
	if (!fs.existsSync(filePath)) return null;
	try {
		return JSON.parse(fs.readFileSync(filePath, 'utf8'));
	} catch {
		return null;
	}
}

function writeProgress(progressPath, state) {
	fs.mkdirSync(path.dirname(progressPath), { recursive: true });
	fs.writeFileSync(progressPath, JSON.stringify(state, null, 2));
}

function shouldSkipResumed(specPath) {
	const existing = readJsonSafe(specPath);
	return Boolean(existing && Number(existing.schema_version) >= 2 && existing.llm_enriched === true);
}

async function processSlug(slug, refsDir, seedLookup, opts, deps) {
	const slugDir = path.join(refsDir, slug);
	const rawDomPath = path.join(slugDir, 'raw-dom.json');
	const specPath = path.join(slugDir, 'brand-system.json');
	const cardPath = path.join(slugDir, 'taste-card.md');
	const screenshots = {
		hero: path.join(slugDir, 'crawl', 'hero.png'),
		full: path.join(slugDir, 'crawl', 'full.jpg'),
		mobile: path.join(slugDir, 'crawl', 'mobile.png'),
	};

	if (opts.resume && shouldSkipResumed(specPath)) {
		return { slug, status: 'skipped', reason: 'already_v2_enriched' };
	}

	const existingRaw = readJsonSafe(rawDomPath);
	const existingSpec = readJsonSafe(specPath);
	const seedInfo = seedLookup.get(slug) || {};
	const targetUrl = existingRaw?.meta?.url || existingRaw?.meta?.finalUrl || seedInfo.url || null;

	let rawDom = existingRaw;
	let crawlFallback = false;
	let crawlNote = null;

	if (opts.stage === 'crawl' || opts.stage === 'all') {
		if (targetUrl) {
			const stageDir = fs.mkdtempSync(path.join(slugDir, '.crawl-tmp-'));
			try {
				const crawlRes = await deps.crawlFn(targetUrl, stageDir, { timeoutMs: opts.timeoutMs || 25000 });
				if (crawlRes?.ok && crawlRes.rawDom) {
					const dstCrawl = path.join(slugDir, 'crawl');
					fs.mkdirSync(dstCrawl, { recursive: true });
					for (const name of ['hero.png', 'full.jpg', 'mobile.png']) {
						const srcFile = path.join(stageDir, 'crawl', name);
						if (fs.existsSync(srcFile)) fs.copyFileSync(srcFile, path.join(dstCrawl, name));
					}
					rawDom = crawlRes.rawDom;
					fs.writeFileSync(rawDomPath, JSON.stringify(rawDom, null, 2));
				} else {
					crawlFallback = true;
					crawlNote = crawlRes?.reason || crawlRes?.status || 'crawl_failed';
				}
			} catch (err) {
				crawlFallback = true;
				crawlNote = err?.message || String(err);
			} finally {
				fs.rmSync(stageDir, { recursive: true, force: true });
			}
		} else {
			crawlFallback = true;
			crawlNote = 'no_source_url';
		}
	}

	if (opts.stage === 'crawl') {
		return {
			slug,
			status: crawlFallback ? 'crawl_fallback' : 'ok',
			crawl_fallback: crawlFallback,
			reason: crawlNote,
		};
	}

	if (!rawDom) {
		return { slug, status: 'failed', crawl_fallback: crawlFallback, reason: 'missing_raw_dom' };
	}

	let spec = synthesizeBrandSystem(rawDom, {
		slug,
		archetype: existingSpec?.overview?.archetype || seedInfo.archetype,
		vertical: existingSpec?.overview?.vertical || seedInfo.vertical,
		best_for: existingSpec?.overview?.best_for || seedInfo.best_for,
		anonymize: opts.anonymize === true,
	});

	spec = await deps.visionFn(spec, rawDom, screenshots, {
		model: opts.model,
		timeoutMs: opts.visionTimeoutMs || 90000,
		anonymize: opts.anonymize === true,
	});

	fs.writeFileSync(specPath, JSON.stringify(spec, null, 2));
	fs.writeFileSync(cardPath, renderTasteCardMarkdown(spec, { anonymize: opts.anonymize === true }));

	return {
		slug,
		status: spec.llm_enriched ? 'ok' : 'synth_only',
		crawl_fallback: crawlFallback,
		crawl_note: crawlNote,
		llm_enriched: Boolean(spec.llm_enriched),
		vision_model: spec.vision_model || null,
		vision_error: spec.vision_error || null,
	};
}

/**
 * Run resumable parallel v2 re-crawl + vision synthesis over a references directory with zero data loss on crawl failures.
 */
export async function runVisionReextract(options = {}, deps = {}) {
	const refsDir = path.resolve(options.referencesDir || path.join(REPO_ROOT, '.sora-lab', 'references'));
	const stage = options.stage || 'all';
	const concurrency = Math.max(1, Number(options.concurrency) || 6);
	const model = options.model || 'gemini-4-hydrogen-low';
	const resume = Boolean(options.resume);
	const progressPath = path.resolve(
		options.progressPath || path.join(REPO_ROOT, '.sora-lab', 'reextract-v2-progress.json'),
	);

	const effectiveDeps = {
		crawlFn: deps.crawlFn || crawlUrl,
		visionFn: deps.visionFn || enrichWithVisionAgy,
	};

	const seedLookup = loadSeedLookup(REPO_ROOT);
	let slugs = [];
	if (Array.isArray(options.slugs) && options.slugs.length > 0) {
		slugs = options.slugs;
	} else if (fs.existsSync(refsDir)) {
		slugs = fs.readdirSync(refsDir, { withFileTypes: true })
			.filter((d) => d.isDirectory() && !d.name.startsWith('.'))
			.map((d) => d.name)
			.sort();
	}
	if (options.limit && Number(options.limit) > 0) {
		slugs = slugs.slice(0, Number(options.limit));
	}

	const report = {
		started_at: new Date().toISOString(),
		updated_at: new Date().toISOString(),
		references_dir: refsDir,
		stage,
		model,
		total: slugs.length,
		completed: 0,
		succeeded: 0,
		synth_only: 0,
		skipped: 0,
		failed: 0,
		crawl_fallbacks: 0,
		results: {},
	};

	let cursor = 0;
	const worker = async () => {
		while (cursor < slugs.length) {
			const idx = cursor;
			cursor += 1;
			const slug = slugs[idx];
			const outcome = await processSlug(slug, refsDir, seedLookup, {
				stage,
				resume,
				model,
				anonymize: options.anonymize === true,
				timeoutMs: options.timeoutMs,
				visionTimeoutMs: options.visionTimeoutMs,
			}, effectiveDeps);

			report.completed += 1;
			report.updated_at = new Date().toISOString();
			report.results[slug] = outcome;
			if (outcome.crawl_fallback) report.crawl_fallbacks += 1;
			if (outcome.status === 'skipped') report.skipped += 1;
			else if (outcome.status === 'ok') report.succeeded += 1;
			else if (outcome.status === 'synth_only') report.synth_only += 1;
			else report.failed += 1;

			writeProgress(progressPath, report);
		}
	};

	await Promise.all(Array.from({ length: Math.min(concurrency, Math.max(1, slugs.length)) }, worker));

	if (options.rebuildIndex) {
		const idx = buildReferenceIndex(refsDir);
		report.index_count = idx.count;
		report.index_version = idx.version;
	}
	report.finished_at = new Date().toISOString();
	writeProgress(progressPath, report);
	return report;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
	const args = parseCliArgs(process.argv.slice(2));
	const referencesDir = args['references-dir']
		? path.resolve(String(args['references-dir']))
		: path.join(REPO_ROOT, '.sora-lab', 'references');
	const slugs = args.slugs
		? String(args.slugs).split(',').map((s) => s.trim()).filter(Boolean)
		: undefined;

	const report = await runVisionReextract({
		referencesDir,
		stage: args.stage ? String(args.stage) : 'all',
		slugs,
		limit: args.limit ? Number(args.limit) : undefined,
		concurrency: args.concurrency ? Number(args.concurrency) : 6,
		resume: Boolean(args.resume),
		model: args.model ? String(args.model) : 'gemini-4-hydrogen-low',
		rebuildIndex: Boolean(args['rebuild-index']),
		anonymize: Boolean(args.anonymize),
		progressPath: args.progress ? path.resolve(String(args.progress)) : undefined,
	});
	console.log(JSON.stringify({
		ok: report.failed === 0,
		total: report.total,
		succeeded: report.succeeded,
		synth_only: report.synth_only,
		skipped: report.skipped,
		failed: report.failed,
		crawl_fallbacks: report.crawl_fallbacks,
		index_count: report.index_count ?? null,
	}, null, 2));
	if (report.failed > 0 && report.succeeded === 0 && report.synth_only === 0) process.exit(1);
}
