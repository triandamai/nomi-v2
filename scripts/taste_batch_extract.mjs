#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { crawlUrl } from './taste_extract_crawl.mjs';
import { synthesizeBrandSystem, enrichWithLlm, renderTasteCardMarkdown, parseCliArgs } from './taste_extract_synth.mjs';
import { buildReferenceIndex } from './taste_index.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..');
const DEFAULT_SEEDS_PATH = path.join(REPO_ROOT, 'eval', 'sora-lab', 'reference-seeds-100.json');
const DEFAULT_OUT_DIR = path.join(REPO_ROOT, '.sora-lab', 'references');

function isCompletedSeed(seedOutDir) {
	return (
		fs.existsSync(path.join(seedOutDir, 'brand-system.json')) &&
		fs.existsSync(path.join(seedOutDir, 'taste-card.md'))
	);
}

async function processSingleSeed(seed, outDir, options, crawlFn) {
	const seedDir = path.join(outDir, seed.slug);
	if (options.resume && isCompletedSeed(seedDir)) {
		return { slug: seed.slug, url: seed.url, status: 'resumed' };
	}

	fs.mkdirSync(seedDir, { recursive: true });
	const crawlRes = await crawlFn(seed.url, seedDir, {
		allowLocal: Boolean(options.allowLocal),
		timeoutMs: options.timeoutMs || 25000,
	});

	if (!crawlRes || !crawlRes.ok) {
		return {
			slug: seed.slug,
			url: seed.url,
			status: crawlRes?.status === 'blocked_challenge' ? 'blocked' : 'failed',
			reason: crawlRes?.reason || 'crawl failed',
		};
	}

	let spec = synthesizeBrandSystem(crawlRes.rawDom, {
		slug: seed.slug,
		archetype: seed.archetype,
		vertical: seed.vertical,
		best_for: seed.best_for,
	});

	if (!options.offlineSynth && options.llmUrl) {
		spec = await enrichWithLlm(spec, crawlRes.rawDom, crawlRes.screenshots || {}, options.llmUrl);
	}

	const cardMd = renderTasteCardMarkdown(spec);
	fs.writeFileSync(path.join(seedDir, 'brand-system.json'), JSON.stringify(spec, null, 2));
	fs.writeFileSync(path.join(seedDir, 'taste-card.md'), cardMd);

	return {
		slug: seed.slug,
		url: seed.url,
		status: 'ok',
		llm_enriched: Boolean(spec.llm_enriched),
	};
}

/**
 * Run batch crawl + 13-module synthesis across primary seeds with reserve fallback and index rebuild.
 */
export async function runBatchExtract(options = {}, deps = {}) {
	const seedsPath = path.resolve(options.seeds || DEFAULT_SEEDS_PATH);
	const outDir = path.resolve(options.out || DEFAULT_OUT_DIR);
	const concurrency = Math.max(1, Number(options.concurrency || 4));
	const crawlFn = deps.crawlFn || crawlUrl;

	const manifest = JSON.parse(fs.readFileSync(seedsPath, 'utf8'));
	let queue = Array.isArray(manifest.primary) ? [...manifest.primary] : [];
	if (options.calibrate5) {
		queue = queue.filter((s) => s.calibrate5 === true);
	}
	if (options.limit && Number(options.limit) > 0) {
		queue = queue.slice(0, Number(options.limit));
	}

	const reservePool = Array.isArray(manifest.reserve) ? [...manifest.reserve] : [];
	fs.mkdirSync(outDir, { recursive: true });

	const summary = {
		version: 1,
		startedAt: new Date().toISOString(),
		seedsPath,
		outDir,
		requested: queue.length,
		succeeded: 0,
		resumed: 0,
		blocked: 0,
		failed: 0,
		swapped_from_reserve: 0,
		results: [],
	};

	const pending = [...queue];

	async function worker() {
		while (pending.length > 0) {
			const seed = pending.shift();
			if (!seed) break;
			const outcome = await processSingleSeed(seed, outDir, options, crawlFn);
			summary.results.push(outcome);

			if (outcome.status === 'ok') {
				summary.succeeded += 1;
			} else if (outcome.status === 'resumed') {
				summary.resumed += 1;
			} else {
				if (outcome.status === 'blocked') summary.blocked += 1;
				else summary.failed += 1;

				const replacement = reservePool.shift();
				if (replacement) {
					summary.swapped_from_reserve += 1;
					pending.push(replacement);
				}
			}
		}
	}

	const workerCount = Math.min(concurrency, Math.max(1, pending.length));
	await Promise.all(Array.from({ length: workerCount }, () => worker()));

	summary.finishedAt = new Date().toISOString();
	const index = buildReferenceIndex(outDir);
	summary.indexCount = index.count;

	fs.writeFileSync(path.join(outDir, 'batch-report.json'), JSON.stringify(summary, null, 2));
	return summary;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
	const args = parseCliArgs(process.argv.slice(2));
	const report = await runBatchExtract({
		seeds: args.seeds ? String(args.seeds) : undefined,
		out: args.out ? String(args.out) : undefined,
		calibrate5: Boolean(args['calibrate-5']),
		limit: args.limit ? Number(args.limit) : undefined,
		concurrency: args.concurrency ? Number(args.concurrency) : 4,
		offlineSynth: Boolean(args['offline-synth']),
		llmUrl: args['llm-url'] ? String(args['llm-url']) : undefined,
		resume: Boolean(args.resume),
		allowLocal: Boolean(args['allow-local']),
		timeoutMs: args['timeout-ms'] ? Number(args['timeout-ms']) : 25000,
	});
	console.log(JSON.stringify({
		ok: true,
		requested: report.requested,
		succeeded: report.succeeded,
		resumed: report.resumed,
		blocked: report.blocked,
		failed: report.failed,
		swapped_from_reserve: report.swapped_from_reserve,
		indexCount: report.indexCount,
	}, null, 2));
}
