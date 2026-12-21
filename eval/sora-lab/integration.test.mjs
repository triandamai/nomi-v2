import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { synthesizeBrandSystem, renderTasteCardMarkdown } from '../../scripts/taste_extract_synth.mjs';
import { buildReferenceIndex } from '../../scripts/taste_index.mjs';
import { loadAllVotes, summarizeExpertsForGate } from './expert-votes.mjs';
import { evaluatePromotion } from './gate.mjs';
import { createSoraLabsServer } from './server.mjs';
import { buildExtractArgs, buildSeedBatchArgs, buildServerOptions, buildVerifyArgs } from './cli.mjs';

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, '../..');
const CLI_PATH = path.join(THIS_DIR, 'cli.mjs');

const PNG_1X1 = Buffer.from(
	'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
	'base64',
);

function buildRawDomFixture({ url, title, description, ground, surface, ink, accent, font }) {
	return {
		meta: {
			url,
			finalUrl: url,
			title,
			description,
			lang: 'en',
			capturedAt: '2026-12-18T19:00:00.000Z',
			viewport: { width: 1440, height: 900 },
		},
		rootVars: [
			{ name: '--bg-ground', value: ground },
			{ name: '--bg-surface', value: surface },
			{ name: '--text-ink', value: ink },
			{ name: '--accent', value: accent },
		],
		stylesheetsSummary: {
			keyframes: [{ name: 'fade-in', duration: '240ms', summary: 'opacity 0 -> 1' }],
			transitions: [{ property: 'transform, opacity', duration: '180ms', easing: 'ease-out' }],
			mediaBreakpoints: ['640px', '1024px', '1280px'],
			shadows: ['0 2px 12px rgba(0, 0, 0, 0.25)'],
			backdropFilters: ['blur(12px)'],
			gradients: [],
			borders: ['1px solid rgba(128, 128, 128, 0.16)'],
		},
		paletteClusters: [
			{ hex: ground, rgba: ground, count: 40, role: 'ground', areaRatio: 0.66 },
			{ hex: surface, rgba: surface, count: 24, role: 'surface', areaRatio: 0.20 },
			{ hex: ink, rgba: ink, count: 30, role: 'ink', areaRatio: 0.09 },
			{ hex: accent, rgba: accent, count: 10, role: 'accent', areaRatio: 0.05 },
		],
		typography: {
			titles: [
				{
					tag: 'h1',
					fontFamily: `${font}, Inter, sans-serif`,
					fontSize: '52px',
					fontWeight: '600',
					lineHeight: '58px',
					letterSpacing: '-0.025em',
					color: ink,
					sample: title,
				},
			],
			paragraphs: [
				{
					tag: 'p',
					fontFamily: `${font}, Inter, sans-serif`,
					fontSize: '16px',
					fontWeight: '400',
					lineHeight: '24px',
					letterSpacing: '0em',
					color: ink,
					sample: description,
				},
			],
			labels: [
				{
					tag: 'span',
					fontFamily: 'JetBrains Mono, monospace',
					fontSize: '12px',
					fontWeight: '500',
					lineHeight: '16px',
					letterSpacing: '0.02em',
					color: ink,
					sample: 'SPEC-01',
				},
			],
			other: [],
			openTypeFeatures: ['tnum'],
		},
		buttonProbes: [
			{
				text: 'Get started',
				role: 'primary_cta',
				selector: 'a.cta',
				defaultStyle: {
					backgroundColor: accent,
					color: '#ffffff',
					borderRadius: '8px',
					border: '1px solid transparent',
					padding: '10px 16px',
					boxShadow: 'none',
				},
				hoverStyle: {
					backgroundColor: accent,
					color: '#ffffff',
					borderRadius: '8px',
					border: '1px solid transparent',
					padding: '10px 16px',
					boxShadow: '0 4px 12px rgba(0,0,0,0.2)',
				},
				delta: { boxShadow: true },
			},
		],
		topNavigation: {
			height: 64,
			position: 'sticky',
			background: surface,
			blur: 'blur(12px)',
			border_bottom: '1px solid rgba(128,128,128,0.12)',
			linkCount: 5,
			hasSearch: false,
			hasPrimaryCta: true,
		},
		svgIcons: [{ id: 'icon-1', group: 'nav', viewBox: '0 0 16 16', width: 16, height: 16, pathCount: 2, hash: 'abc' }],
		landmarks: [
			{
				tag: 'header',
				role: 'navigation',
				heading: 'Top Nav',
				copySnippet: 'Product Pricing Docs',
				rect: { x: 0, y: 0, width: 1440, height: 64 },
				layoutMode: 'flex',
				columns: 3,
				bgColor: ground,
			},
			{
				tag: 'section',
				role: 'hero',
				heading: title,
				copySnippet: description,
				rect: { x: 0, y: 64, width: 1440, height: 680 },
				layoutMode: 'flex',
				columns: 1,
				bgColor: ground,
			},
		],
	};
}

function writeSynthesizedReference(referencesDir, opts) {
	const refDir = path.join(referencesDir, opts.slug);
	const crawlDir = path.join(refDir, 'crawl');
	fs.mkdirSync(crawlDir, { recursive: true });

	const rawDom = buildRawDomFixture(opts);
	const spec = synthesizeBrandSystem(rawDom, {
		slug: opts.slug,
		archetype: opts.archetype,
		vertical: opts.vertical,
		best_for: opts.best_for,
	});
	const md = renderTasteCardMarkdown(spec);

	fs.writeFileSync(path.join(refDir, 'brand-system.json'), JSON.stringify(spec, null, 2));
	fs.writeFileSync(path.join(refDir, 'taste-card.md'), md);
	fs.writeFileSync(path.join(crawlDir, 'hero.png'), PNG_1X1);
	return spec;
}

describe('sora-lab end-to-end real integration (zero mocks)', () => {
	const cleanups = [];

	afterEach(async () => {
		while (cleanups.length > 0) {
			const fn = cleanups.pop();
			await fn();
		}
	});

	it('serves extracted references, records real votes, updates Glicko-2 leaderboard + coach, and gates promotion', async () => {
		const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-e2e-'));
		const referencesDir = path.join(tmpRoot, 'references');
		const votesDir = path.join(tmpRoot, 'votes');
		const runsDir = path.join(tmpRoot, 'runs');
		const verificationsDir = path.join(tmpRoot, 'verifications');
		fs.mkdirSync(votesDir, { recursive: true });
		fs.mkdirSync(runsDir, { recursive: true });
		fs.mkdirSync(verificationsDir, { recursive: true });

		writeSynthesizedReference(referencesDir, {
			slug: 'obsidian-grid',
			url: 'https://obsidian-grid.example.com',
			title: 'Obsidian Grid Workspace',
			description: 'Precision developer planning workspace with hairline dark borders.',
			ground: '#08090a',
			surface: '#121316',
			ink: '#f7f8f8',
			accent: '#5e6ad2',
			font: 'Inter',
			archetype: 'dark-technical',
			vertical: 'Productivity & SaaS',
			best_for: 'developer tools and issue trackers',
		});

		writeSynthesizedReference(referencesDir, {
			slug: 'warm-ledger',
			url: 'https://warm-ledger.example.com',
			title: 'Warm Ledger Finance',
			description: 'Editorial treasury dashboard on warm paper surfaces.',
			ground: '#faf8f5',
			surface: '#ffffff',
			ink: '#1c1917',
			accent: '#059669',
			font: 'Newsreader',
			archetype: 'light-editorial',
			vertical: 'Fintech & Payments',
			best_for: 'treasury dashboards and billing portals',
		});

		const index = buildReferenceIndex(referencesDir);
		assert.equal(index.count, 2);
		assert.ok(fs.existsSync(path.join(referencesDir, 'index.json')));

		// Create real sora_gen captures for pairwise gate testing
		fs.mkdirSync(path.join(runsDir, 'gen-000/APP-01/captures'), { recursive: true });
		fs.mkdirSync(path.join(runsDir, 'gen-001/APP-01/captures'), { recursive: true });
		fs.writeFileSync(path.join(runsDir, 'gen-000/APP-01/captures/overview.png'), PNG_1X1);
		fs.writeFileSync(path.join(runsDir, 'gen-001/APP-01/captures/overview.png'), PNG_1X1);

		const daemon = createSoraLabsServer({
			repoRoot: REPO_ROOT,
			votesDir,
			referencesDir,
			runsDir,
			verificationsDir,
			port: 0,
			host: '127.0.0.1',
		});
		const addr = await daemon.listen(0, '127.0.0.1');
		cleanups.push(async () => {
			await daemon.close();
			fs.rmSync(tmpRoot, { recursive: true, force: true });
		});

		// 1. GET /api/deck?mode=single&subject=reference returns extracted cards
		const deckRes = await fetch(`${addr.url}/api/deck?mode=single&subject=reference`);
		assert.equal(deckRes.status, 200);
		const deckJson = await deckRes.json();
		assert.equal(deckJson.mode, 'single');
		assert.equal(deckJson.subject, 'reference');
		assert.equal(deckJson.total, 2);
		const slugsInDeck = new Set(deckJson.cards.map((c) => c.scenario_id));
		assert.ok(slugsInDeck.has('obsidian-grid'));
		assert.ok(slugsInDeck.has('warm-ledger'));
		const obsidianCard = deckJson.cards.find((c) => c.scenario_id === 'obsidian-grid');
		assert.equal(obsidianCard.id, 'ref:obsidian-grid');
		assert.equal(obsidianCard.image_url, '/api/media/references/obsidian-grid/crawl/hero.png');

		// 2. GET /api/references?q=... and GET /api/media/... serve matching metadata + real PNG bytes
		const refSearchRes = await fetch(`${addr.url}/api/references?q=obsidian`);
		assert.equal(refSearchRes.status, 200);
		const refSearchJson = await refSearchRes.json();
		assert.equal(refSearchJson.total, 1);
		assert.equal(refSearchJson.references[0].slug, 'obsidian-grid');

		const mediaRes = await fetch(`${addr.url}${obsidianCard.image_url}`);
		assert.equal(mediaRes.status, 200);
		assert.equal(mediaRes.headers.get('content-type'), 'image/png');
		const mediaBytes = Buffer.from(await mediaRes.arrayBuffer());
		assert.deepEqual(mediaBytes, PNG_1X1);

		// 3. POST /api/votes records pairwise & single votes from multiple real experts into <votesDir>/<expert>.votes.jsonl
		const votePayloads = [
			{
				expert_id: 'alice',
				expert_role: 'design_lead',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				scenario_id: 'APP-01',
				winner_id: 'gen-001:APP-01',
				loser_id: 'gen-000:APP-01',
				verdict: 'left',
				reason_tags: ['contrast', 'hierarchy'],
				comment: 'gen-001 fixes contrast on primary buttons',
			},
			{
				expert_id: 'bob',
				expert_role: 'staff_fe',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				scenario_id: 'APP-01',
				winner_id: 'gen-001:APP-01',
				loser_id: 'gen-000:APP-01',
				verdict: 'right',
				reason_tags: ['spacing_rhythm'],
				comment: 'cleaner card padding',
			},
			{
				expert_id: 'carol',
				expert_role: 'product_designer',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				scenario_id: 'APP-01',
				winner_id: 'gen-001:APP-01',
				loser_id: 'gen-000:APP-01',
				verdict: 'left',
				reason_tags: ['contrast'],
			},
			{
				expert_id: 'alice',
				expert_role: 'design_lead',
				mode: 'single_swipe',
				subject_type: 'reference',
				scenario_id: 'obsidian-grid',
				candidate_id: 'ref:obsidian-grid',
				verdict: 'super_like',
				reason_tags: [],
			},
			{
				expert_id: 'bob',
				expert_role: 'staff_fe',
				mode: 'single_swipe',
				subject_type: 'reference',
				scenario_id: 'warm-ledger',
				candidate_id: 'ref:warm-ledger',
				verdict: 'reject',
				reason_tags: ['color_slop'],
			},
		];

		for (const payload of votePayloads) {
			const postRes = await fetch(`${addr.url}/api/votes`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(payload),
			});
			assert.equal(postRes.status, 201);
			const postJson = await postRes.json();
			assert.equal(postJson.ok, true);
			assert.equal(postJson.event.expert_id, payload.expert_id);
		}

		assert.ok(fs.existsSync(path.join(votesDir, 'alice.votes.jsonl')));
		assert.ok(fs.existsSync(path.join(votesDir, 'bob.votes.jsonl')));
		assert.ok(fs.existsSync(path.join(votesDir, 'carol.votes.jsonl')));

		// 4. GET /api/leaderboard reflects real Glicko-2 mu/tier + Rejection-Tag Coach hints
		const lbRes = await fetch(`${addr.url}/api/leaderboard`);
		assert.equal(lbRes.status, 200);
		const lbJson = await lbRes.json();
		assert.equal(lbJson.total_votes, 5);
		assert.equal(lbJson.experts.length, 3);

		const gen001Row = lbJson.rankings.find((r) => r.id === 'gen-001:APP-01');
		const gen000Row = lbJson.rankings.find((r) => r.id === 'gen-000:APP-01');
		assert.ok(gen001Row && gen000Row);
		assert.ok(gen001Row.mu > 1500);
		assert.ok(gen000Row.mu < 1500);
		assert.ok(gen001Row.mu > gen000Row.mu);
		assert.equal(gen001Row.tier, 'strong');
		assert.equal(gen000Row.tier, 'discovery');

		assert.ok(Array.isArray(lbJson.coach_digest) && lbJson.coach_digest.length >= 2);
		const contrastHint = lbJson.coach_digest.find((d) => d.tag === 'contrast');
		assert.ok(contrastHint);
		assert.equal(contrastHint.count, 2);
		assert.ok(contrastHint.affected_subjects.includes('gen-000:APP-01'));
		assert.match(contrastHint.hint, /WCAG AA/i);

		const colorSlopHint = lbJson.coach_digest.find((d) => d.tag === 'color_slop');
		assert.ok(colorSlopHint);
		assert.ok(colorSlopHint.affected_subjects.includes('ref:warm-ledger'));

		// 5. evaluatePromotion passes vs fails cleanly based on real summarizeExpertsForGate output
		const allVotes = loadAllVotes(votesDir);
		const passingExpertSummary = summarizeExpertsForGate(allVotes, 'gen-000:APP-01', 'gen-001:APP-01', {
			minExpertVotes: 3,
		});
		assert.equal(passingExpertSummary.passed, true);
		assert.equal(passingExpertSummary.totalVotes, 3);
		assert.ok(passingExpertSummary.candidate.mu > passingExpertSummary.baseline.mu);

		const baseEvalArgs = {
			baseline: { trainMean: 18.0, holdoutMean: 18.0, zeroDiagRate: 0.9, zeroWeedRate: 1.0 },
			candidate: { trainMean: 18.7, holdoutMean: 18.2, zeroDiagRate: 0.95, zeroWeedRate: 1.0, tokenRatio: 1.01 },
			blindSummary: { winRate: 0.75 },
			staticGatesOk: true,
			budget: { passed: true },
		};

		const keepDecision = evaluatePromotion({
			...baseEvalArgs,
			expertSummary: passingExpertSummary,
			minExpertVotes: 3,
		});
		assert.equal(keepDecision.decision, 'KEEP');
		assert.equal(keepDecision.passed, true);
		assert.equal(keepDecision.checks.teamExperts, true);

		// Insufficient votes fails Rule 6
		const quorumFailSummary = summarizeExpertsForGate(allVotes, 'gen-000:APP-01', 'gen-001:APP-01', {
			minExpertVotes: 5,
		});
		assert.equal(quorumFailSummary.passed, false);
		const revertQuorum = evaluatePromotion({
			...baseEvalArgs,
			expertSummary: quorumFailSummary,
			minExpertVotes: 5,
		});
		assert.equal(revertQuorum.decision, 'REVERT');
		assert.equal(revertQuorum.passed, false);
		assert.equal(revertQuorum.checks.teamExperts, false);
		assert.ok(revertQuorum.reasons.some((r) => /Rule 6 failed/i.test(r)));

		// Candidate worse than baseline fails Rule 6 (compare swapped roles: gen-001 as baseline, gen-000 as candidate)
		const ratingFailSummary = summarizeExpertsForGate(allVotes, 'gen-001:APP-01', 'gen-000:APP-01', {
			minExpertVotes: 3,
		});
		assert.equal(ratingFailSummary.passed, false);
		const revertRating = evaluatePromotion({
			...baseEvalArgs,
			expertSummary: ratingFailSummary,
			minExpertVotes: 3,
		});
		assert.equal(revertRating.decision, 'REVERT');
		assert.equal(revertRating.passed, false);
		assert.equal(revertRating.checks.teamExperts, false);
		assert.ok(revertRating.reasons.some((r) => /Rule 6 failed/i.test(r)));
	});

	it('cli.mjs supports votes, verify, and server flag forwarding cleanly', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-cli-new-'));
		cleanups.push(async () => {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		});

		const votesDir = path.join(tmpDir, 'votes');
		const refsDir = path.join(tmpDir, 'refs');
		const verifyOut = path.join(tmpDir, 'verify-report.json');

		// Test `votes record`, `votes leaderboard`, and `votes coach`
		const recOut = execFileSync(
			process.execPath,
			[
				CLI_PATH,
				'votes',
				'record',
				'--votes-dir',
				votesDir,
				'--expert-id',
				'dana',
				'--mode',
				'pairwise',
				'--subject-type',
				'sora_gen',
				'--scenario-id',
				'APP-02',
				'--winner-id',
				'gen-002:APP-02',
				'--loser-id',
				'gen-001:APP-02',
				'--verdict',
				'left',
				'--reason-tags',
				'typography_scale,contrast',
				'--json',
			],
			{ encoding: 'utf8' },
		);
		const recorded = JSON.parse(recOut);
		assert.equal(recorded.expert_id, 'dana');
		assert.equal(recorded.winner_id, 'gen-002:APP-02');
		assert.deepEqual(recorded.reason_tags, ['typography_scale', 'contrast']);

		const lbOut = JSON.parse(
			execFileSync(
				process.execPath,
				[CLI_PATH, 'votes', 'leaderboard', '--votes-dir', votesDir, '--json'],
				{ encoding: 'utf8' },
			),
		);
		assert.equal(lbOut.length, 2);
		assert.equal(lbOut[0].id, 'gen-002:APP-02');

		const coachOut = JSON.parse(
			execFileSync(
				process.execPath,
				[CLI_PATH, 'votes', 'coach', '--votes-dir', votesDir, '--json'],
				{ encoding: 'utf8' },
			),
		);
		assert.equal(coachOut.length, 2);
		assert.ok(coachOut.some((c) => c.tag === 'typography_scale'));

		// Test `verify` subcommand delegating to scripts/taste_verify.mjs
		const verifyRefPath = path.join(tmpDir, 'verify-ref.json');
		const verifyCandPenPath = path.join(tmpDir, 'verify-cand.pen');
		fs.writeFileSync(
			verifyRefPath,
			JSON.stringify({
				meta: { name: 'ref-a', source: 'https://ref-a.example.com' },
				colours: {
					palette: [
						{ name: 'ground', hex: '#FAF8F5', role: 'ground' },
						{ name: 'surface', hex: '#FFFFFF', role: 'surface' },
						{ name: 'ink', hex: '#141413', role: 'ink' },
						{ name: 'accent', hex: '#635BFF', role: 'accent' },
					],
				},
				typography: {
					fonts: [
						{ family: 'Inter', role: 'display', weights: [600] },
						{ family: 'Inter', role: 'body', weights: [400] },
					],
					scale: [
						{ fontSize: 48, lineHeight: 1.1, fontWeight: 600, role: 'display' },
						{ fontSize: 16, lineHeight: 1.5, fontWeight: 400, role: 'body' },
					],
					scaleRatio: 3.0,
				},
				layout: { widths: [1280], gaps: [16, 24], paddings: [24], directions: ['vertical'] },
				surfaces: { radii: [12], borders: [{ thickness: 1, fill: '#E6E2DC' }], gradients: [] },
				elevation: { shadows: [{ offset: { x: 0, y: 4 }, blur: 12, spread: 0, color: '#00000014' }] },
				components: { buttons: [{ height: 44, cornerRadius: 12, paddingX: 20 }], cards: [{ cornerRadius: 12, padding: 24 }] },
			}),
		);
		fs.writeFileSync(
			verifyCandPenPath,
			JSON.stringify({
				version: '1.0',
				variables: {
					'color-ground': { type: 'color', value: '#FAF8F5' },
					'color-surface': { type: 'color', value: '#FFFFFF' },
					'color-ink': { type: 'color', value: '#141413' },
					'color-accent': { type: 'color', value: '#635BFF' },
					'font-display': { type: 'string', value: 'Inter' },
					'font-body': { type: 'string', value: 'Inter' },
				},
				children: [
					{
						id: 'home',
						type: 'frame',
						width: 1280,
						height: 800,
						layout: 'vertical',
						padding: 24,
						gap: 16,
						fill: '$color-ground',
						children: [
							{ id: 'h1', type: 'text', content: 'Title', fontFamily: '$font-display', fontSize: 48, lineHeight: 1.1, fontWeight: 600, fill: '$color-ink' },
							{ id: 'p', type: 'text', content: 'Body', fontFamily: '$font-body', fontSize: 16, lineHeight: 1.5, fontWeight: 400, fill: '$color-ink' },
						],
					},
				],
			}),
		);

		const verifyStdout = execFileSync(
			process.execPath,
			[
				CLI_PATH,
				'verify',
				'--reference',
				verifyRefPath,
				'--candidate',
				verifyCandPenPath,
				'--mode',
				'clone',
				'--out',
				verifyOut,
			],
			{ encoding: 'utf8' },
		);
		const verifyReport = JSON.parse(verifyStdout);
		assert.equal(verifyReport.mode, 'clone');
		assert.ok(typeof verifyReport.overall_aligned_pct === 'number');
		assert.ok(fs.existsSync(verifyOut));

		// Test server, extract, verify, and seed-batch flag forwarding helpers
		const serverOpts = buildServerOptions({
			port: '4399',
			lan: true,
			pin: '2468',
			'captures-dir': '/tmp/cap1,/tmp/cap2',
			'votes-dir': votesDir,
			'references-dir': refsDir,
			'runs-dir': path.join(tmpDir, 'runs'),
		});
		assert.equal(serverOpts.port, 4399);
		assert.equal(serverOpts.host, '0.0.0.0');
		assert.equal(serverOpts.pin, '2468');
		assert.deepEqual(serverOpts.captureDirs, ['/tmp/cap1', '/tmp/cap2']);
		assert.equal(serverOpts.votesDir, path.resolve(votesDir));
		assert.equal(serverOpts.referencesDir, path.resolve(refsDir));
		assert.equal(serverOpts.runsDir, path.resolve(path.join(tmpDir, 'runs')));

		const extractOnline = buildExtractArgs({
			url: 'https://example.com',
			out: path.join(tmpDir, 'ext'),
			'llm-url': 'http://127.0.0.1:4321/v1',
		});
		assert.deepEqual(extractOnline.crawlArgs, ['--url', 'https://example.com', '--out', path.join(tmpDir, 'ext')]);
		assert.deepEqual(extractOnline.synthArgs, [
			'--raw',
			path.join(tmpDir, 'ext', 'raw-dom.json'),
			'--out',
			path.join(tmpDir, 'ext'),
			'--llm-url',
			'http://127.0.0.1:4321/v1',
		]);

		const extractOffline = buildExtractArgs({
			url: 'https://example.com',
			out: path.join(tmpDir, 'ext'),
			'llm-url': 'http://127.0.0.1:4321/v1',
			offline: true,
		});
		assert.equal(extractOffline.synthArgs.includes('--llm-url'), false);

		const verifyArgs = buildVerifyArgs({
			reference: verifyRefPath,
			candidate: verifyCandPenPath,
			mode: 'inspired_layout',
			out: verifyOut,
			'llm-url': 'http://127.0.0.1:4321/v1',
		});
		assert.deepEqual(verifyArgs, [
			'--reference',
			verifyRefPath,
			'--candidate',
			verifyCandPenPath,
			'--mode',
			'inspired_layout',
			'--out',
			verifyOut,
			'--llm-url',
			'http://127.0.0.1:4321/v1',
		]);

		const batchArgs = buildSeedBatchArgs({
			'calibrate-5': true,
			limit: '5',
			concurrency: '2',
			out: refsDir,
			'offline-synth': true,
			resume: true,
		});
		assert.deepEqual(batchArgs, [
			'--calibrate-5',
			'--offline-synth',
			'--resume',
			'--limit',
			'5',
			'--concurrency',
			'2',
			'--out',
			refsDir,
		]);
	});
});
