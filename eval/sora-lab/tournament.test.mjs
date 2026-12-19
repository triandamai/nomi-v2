import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { computeLeaderboard, loadAllVotes } from './expert-votes.mjs';
import {
	buildPods,
	createAgyVisionPairJudge,
	forensicCraftJudge,
	runJudgeCalibrationTest,
	runPodGauntlet,
	runTournament,
	scoreReferenceCraft,
} from './tournament.mjs';

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.join(THIS_DIR, 'cli.mjs');

function makeTempDir(prefix = 'sora-koth-test-') {
	return fs.mkdtempSync(path.join(os.tmpdir(), prefix));
}

function writeSyntheticReference(rootDir, slug, options = {}) {
	const {
		title = `${slug} Studio`,
		vertical = 'Design Tools',
		mode = 'dark',
		ground = '#0e0f12',
		surface = '#16181d',
		ink = '#f3f4f6',
		muted = '#9aa0aa',
		accent = '#d96b27',
		secondary = [
			{ hex: '#1e2128', role: 'surface', area_ratio: 0.2 },
			{ hex: '#d96b27', role: 'accent', area_ratio: 0.04 },
		],
		displayFont = 'Instrument Serif',
		bodyFont = 'Inter',
		monoFont = 'JetBrains Mono',
		displaySize = '64px',
		bodySize = '16px',
		sectionsCount = 10,
		rootVarsCount = 48,
		keyframesCount = 8,
		buttonProbesCount = 6,
		dividersCount = 6,
		shadowsCount = 5,
		heroBytes = 240_000,
		rawTitle = null,
		skipHero = false,
		skipBrandSystem = false,
		skipRawDom = false,
	} = options;

	const refDir = path.join(rootDir, slug);
	const crawlDir = path.join(refDir, 'crawl');
	fs.mkdirSync(crawlDir, { recursive: true });

	if (!skipBrandSystem) {
		const brandSystem = {
			schema_version: 1,
			overview: { slug, title, vertical, mode, archetype: 'editorial' },
			colours: {
				baseline: { ground, surface, ink, muted, accent, mode },
				secondary,
			},
			typography: {
				titles: [
					{ tag: 'h1', font_family: displayFont, font_size: displaySize, font_weight: '500', letter_spacing: '-0.03em' },
					{ tag: 'h2', font_family: displayFont, font_size: '36px', font_weight: '500' },
				],
				paragraphs: [
					{ tag: 'p', font_family: bodyFont, font_size: bodySize, font_weight: '400' },
				],
				labels: monoFont
					? [{ tag: 'code', font_family: monoFont, font_size: '12px', font_weight: '400' }]
					: [],
			},
			elevation: {
				shadows: Array.from({ length: shadowsCount }, (_, i) => `0 ${i + 1}px ${i * 4}px rgba(0,0,0,0.2)`),
			},
			structure: {
				dividers: Array.from({ length: dividersCount }, () => '1px solid rgba(255,255,255,0.08)'),
			},
			motion_design: {
				global_patterns: Array.from({ length: keyframesCount }, (_, i) => ({
					property: i % 2 === 0 ? 'transform' : 'opacity',
					duration: '0.2s',
					easing: 'ease-out',
				})),
			},
			interactions: {
				buttons: Array.from({ length: buttonProbesCount }, (_, i) => ({
					label: `Action ${i + 1}`,
					role: i === 0 ? 'primary_cta' : 'secondary',
				})),
			},
			page_sections: Array.from({ length: sectionsCount }, (_, i) => ({
				index: i + 1,
				tag: 'section',
				role: i === 0 ? 'hero' : 'feature',
				heading: `Section ${i + 1}`,
			})),
		};
		fs.writeFileSync(path.join(refDir, 'brand-system.json'), JSON.stringify(brandSystem, null, 2));
	}

	if (!skipRawDom) {
		const rawDom = {
			meta: {
				url: `https://example.com/${slug}`,
				title: rawTitle ?? title,
				description: `Crafted design system for ${title}`,
			},
			rootVars: Array.from({ length: rootVarsCount }, (_, i) => ({ name: `--tok-${i}`, value: '#fff' })),
			stylesheetsSummary: {
				keyframes: Array.from({ length: keyframesCount }, (_, i) => ({ name: `kf${i}`, ruleCount: 2 })),
			},
			landmarks: Array.from({ length: sectionsCount }, (_, i) => ({ tag: 'section', role: i === 0 ? 'hero' : 'section' })),
			buttonProbes: Array.from({ length: buttonProbesCount }, (_, i) => ({ label: `Btn ${i}` })),
		};
		fs.writeFileSync(path.join(refDir, 'raw-dom.json'), JSON.stringify(rawDom, null, 2));
	}

	if (!skipHero) {
		fs.writeFileSync(path.join(crawlDir, 'hero.png'), Buffer.alloc(heroBytes, 0x7a));
	}

	return { slug, vertical, title, mode, refDir };
}

function makeSlopOptions(overrides = {}) {
	return {
		title: 'Download this system',
		rawTitle: 'Just a moment... Verify cookie preferences',
		ground: '#1f2024',
		surface: '#232428',
		ink: '#3a3b42',
		muted: '#2f3036',
		accent: '#ff00ff',
		secondary: [
			{ hex: '#ff00ff', role: 'ink', area_ratio: 0.15 },
			{ hex: '#00ffff', role: 'ink', area_ratio: 0.15 },
			{ hex: '#ffff00', role: 'ink', area_ratio: 0.12 },
			{ hex: '#00ff00', role: 'ink', area_ratio: 0.12 },
			{ hex: '#ff2200', role: 'ink', area_ratio: 0.12 },
			{ hex: '#8800ff', role: 'ink', area_ratio: 0.12 },
		],
		displayFont: 'Arial',
		bodyFont: 'Arial',
		monoFont: '',
		displaySize: '18px',
		bodySize: '16px',
		sectionsCount: 1,
		rootVarsCount: 2,
		keyframesCount: 0,
		buttonProbesCount: 0,
		dividersCount: 0,
		shadowsCount: 0,
		heroBytes: 4_000,
		...overrides,
	};
}

describe('buildPods', () => {
	it('partitions entries deterministically with vertical stratification and zero drops or duplicates', () => {
		const verticals = ['SaaS', 'Fintech', 'Editorial', 'E-commerce', 'AI'];
		const entries = Array.from({ length: 42 }, (_, i) => ({
			slug: `site-${String(i).padStart(2, '0')}`,
			vertical: verticals[i % verticals.length],
		}));

		const podsA = buildPods(entries, { podSize: 10, seed: 20261219 });
		const podsB = buildPods(entries, { podSize: 10, seed: 20261219 });
		assert.deepEqual(podsA, podsB);

		const flat = podsA.flat();
		assert.equal(flat.length, 42);
		assert.equal(new Set(flat.map((e) => e.slug)).size, 42);

		assert.equal(podsA.length, 4);
		for (const pod of podsA) {
			assert.ok(pod.length >= 10 && pod.length <= 11, `unexpected pod length ${pod.length}`);
			const podVerticals = new Set(pod.map((e) => e.vertical));
			assert.ok(podVerticals.size >= 3, `expected vertical stratification in pod, got ${podVerticals.size}`);
		}
	});

	it('keeps a large trailing remainder as its own pod', () => {
		const entries = Array.from({ length: 26 }, (_, i) => ({
			slug: `item-${i}`,
			vertical: i % 2 === 0 ? 'Alpha' : 'Beta',
		}));
		const pods = buildPods(entries, { podSize: 10, seed: 7 });
		assert.equal(pods.length, 3);
		assert.deepEqual(pods.map((p) => p.length), [10, 10, 6]);
		assert.equal(new Set(pods.flat().map((e) => e.slug)).size, 26);
	});

	it('handles empty and single-pod inputs cleanly', () => {
		assert.deepEqual(buildPods([], { podSize: 10 }), []);
		const small = [{ slug: 'a', vertical: 'X' }, { slug: 'b', vertical: 'Y' }];
		const pods = buildPods(small, { podSize: 10, seed: 1 });
		assert.equal(pods.length, 1);
		assert.equal(pods[0].length, 2);
	});
});

describe('scoreReferenceCraft & forensicCraftJudge', () => {
	it('scores rich high-contrast craft significantly above slop and missing files gracefully', () => {
		const tmp = makeTempDir();
		try {
			const craft = writeSyntheticReference(tmp, 'craft-hero');
			const slop = writeSyntheticReference(tmp, 'slop-site', makeSlopOptions());
			const missing = { slug: 'ghost-site', refDir: path.join(tmp, 'does-not-exist') };

			const craftRes = scoreReferenceCraft(craft, craft.refDir);
			const slopRes = scoreReferenceCraft(slop, slop.refDir);
			const missingRes = scoreReferenceCraft(missing, missing.refDir);

			assert.ok(craftRes.score >= 70, `expected craft score >= 70, got ${craftRes.score}`);
			assert.ok(slopRes.score <= 40, `expected slop score <= 40, got ${slopRes.score}`);
			assert.ok(craftRes.score > slopRes.score + 30);
			assert.ok(missingRes.score >= 0 && missingRes.score < slopRes.score + 20);
			assert.equal(typeof craftRes.rationale, 'string');
			assert.ok(craftRes.breakdown.typography > slopRes.breakdown.typography);
			assert.ok(craftRes.breakdown.contrast > slopRes.breakdown.contrast);
			assert.ok(craftRes.breakdown.hero > slopRes.breakdown.hero);
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});

	it('is 100% position-swap invariant including exact ties', () => {
		const tmp = makeTempDir();
		try {
			const a = writeSyntheticReference(tmp, 'alpha-site');
			const b = writeSyntheticReference(tmp, 'beta-site');
			const slop = writeSyntheticReference(tmp, 'gamma-slop', makeSlopOptions());

			const ab = forensicCraftJudge(a, b, { referencesDir: tmp });
			const ba = forensicCraftJudge(b, a, { referencesDir: tmp });
			assert.equal(ab.winnerSlug, ba.winnerSlug);
			assert.equal(ab.loserSlug, ba.loserSlug);
			assert.equal(ab.judgeBackend, 'forensic');
			assert.equal(ab.scoreLeft, ba.scoreRight);
			assert.equal(ab.scoreRight, ba.scoreLeft);

			const as = forensicCraftJudge(a, slop, { referencesDir: tmp });
			const sa = forensicCraftJudge(slop, a, { referencesDir: tmp });
			assert.equal(as.winnerSlug, 'alpha-site');
			assert.equal(sa.winnerSlug, 'alpha-site');
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});

describe('runPodGauntlet', () => {
	it('tracks winner-stays-on streaks, dethroning, alternating sides, and logs immutable pairwise votes', async () => {
		const tmp = makeTempDir();
		const votesDir = path.join(tmp, 'votes');
		try {
			const rank = new Map([
				['s1', 40],
				['s2', 60],
				['s3', 50],
				['s4', 90],
				['s5', 80],
			]);
			const sidesSeen = [];
			const judgeFn = (left, right) => {
				sidesSeen.push([left.slug, right.slug]);
				const sl = rank.get(left.slug);
				const sr = rank.get(right.slug);
				const winner = sl >= sr ? left : right;
				const loser = winner === left ? right : left;
				return {
					winnerSlug: winner.slug,
					loserSlug: loser.slug,
					scoreLeft: sl,
					scoreRight: sr,
					rationale: `${winner.slug} outranks ${loser.slug}`,
					judgeBackend: 'forensic',
				};
			};

			const pod = ['s1', 's2', 's3', 's4', 's5'].map((slug) => ({ slug }));
			const result = await runPodGauntlet(pod, judgeFn, {
				stage: 'pod_gauntlet',
				podId: 's1-pod-01',
				votesDir,
				expertId: 'ai-judge-koth',
			});

			assert.equal(result.pod_id, 's1-pod-01');
			assert.deepEqual(result.entries, ['s1', 's2', 's3', 's4', 's5']);
			assert.equal(result.champion, 's4');
			assert.equal(result.matches.length, 4);

			assert.equal(result.matches[0].winner_slug, 's2');
			assert.equal(result.matches[0].dethroned, true);
			assert.equal(result.matches[0].streak, 1);

			assert.equal(result.matches[1].winner_slug, 's2');
			assert.equal(result.matches[1].dethroned, false);
			assert.equal(result.matches[1].streak, 2);

			assert.equal(result.matches[2].winner_slug, 's4');
			assert.equal(result.matches[2].dethroned, true);
			assert.equal(result.matches[2].streak, 1);

			assert.equal(result.matches[3].winner_slug, 's4');
			assert.equal(result.matches[3].dethroned, false);
			assert.equal(result.matches[3].streak, 2);

			assert.equal(sidesSeen[0][0], 's2');
			assert.equal(sidesSeen[1][0], 's2');
			assert.equal(sidesSeen[2][0], 's4');
			assert.equal(sidesSeen[3][0], 's4');

			const votes = loadAllVotes(votesDir);
			assert.equal(votes.length, 4);
			assert.equal(votes[0].expert_id, 'ai-judge-koth');
			assert.equal(votes[0].expert_role, 'ai_judge');
			assert.equal(votes[0].mode, 'pairwise');
			assert.equal(votes[0].subject_type, 'reference');
			assert.equal(votes[0].scenario_id, 'pod_gauntlet:s1-pod-01:m1');
			assert.equal(votes[0].verdict, 'left');
			assert.equal(votes[1].verdict, 'left');
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});

describe('runTournament & resume', () => {
	it('runs 3-stage King-of-the-Hill producing exact golden finalists, ranked champion, votes, and calibration', async () => {
		const tmp = makeTempDir();
		const refsDir = path.join(tmp, 'refs');
		const votesDir = path.join(tmp, 'votes');
		const outDir = path.join(tmp, 'out');
		fs.mkdirSync(refsDir, { recursive: true });

		try {
			const verticals = ['SaaS', 'Fintech', 'Editorial', 'AI', 'Commerce'];
			for (let i = 0; i < 35; i++) {
				const slug = `ref-${String(i).padStart(2, '0')}`;
				const isElite = i === 0;
				const isSlop = i % 7 === 6;
				writeSyntheticReference(
					refsDir,
					slug,
					isSlop
						? makeSlopOptions({ vertical: verticals[i % verticals.length] })
						: {
								vertical: verticals[i % verticals.length],
								heroBytes: isElite ? 600_000 : 120_000 + i * 8_000,
								displaySize: isElite ? '76px' : `${34 + (i % 24)}px`,
								sectionsCount: isElite ? 14 : 4 + (i % 8),
								keyframesCount: isElite ? 12 : i % 6,
								rootVarsCount: isElite ? 90 : 15 + i,
							},
				);
			}

			const run = await runTournament({
				referencesDir: refsDir,
				votesDir,
				outDir,
				podSize: 5,
				finalists: 4,
				seed: 20261219,
				judge: 'forensic',
			});

			assert.equal(run.version, 1);
			assert.match(run.run_id, /^koth-/);
			assert.equal(run.judge_backend, 'forensic');
			assert.equal(run.pod_size, 5);
			assert.equal(run.finalists_target, 4);
			assert.equal(run.total_entries, 35);
			assert.equal(run.stages.length, 3);
			assert.equal(run.stages[0].stage, 'pod_gauntlet');
			assert.equal(run.stages[0].pods.length, 7);
			assert.equal(run.stages[1].stage, 'golden_finals');
			assert.equal(run.stages[1].pods.length, 4);
			assert.equal(run.stages[2].stage, 'golden_crown');
			assert.equal(run.stages[2].pods.length, 1);

			assert.equal(run.golden_winners.length, 4);
			assert.deepEqual(run.golden_winners.map((w) => w.rank), [1, 2, 3, 4]);
			assert.equal(new Set(run.golden_winners.map((w) => w.slug)).size, 4);
			assert.equal(run.champion.slug, run.golden_winners[0].slug);
			assert.equal(run.champion.slug, run.stages[2].pods[0].champion);
			assert.equal(run.champion.hero_image_url, `/api/media/references/${run.champion.slug}/crawl/hero.png`);
			assert.match(run.champion.ground_hex, /^#/);
			assert.match(run.champion.accent_hex, /^#/);
			assert.equal(run.calibration.passed, true);
			assert.equal(run.calibration.swap_consistency, 1);
			assert.equal(run.calibration.craft_vs_slop, 1);
			assert.equal(run.calibration.glicko_converged, true);

			assert.ok(fs.existsSync(path.join(outDir, 'latest.json')));
			assert.ok(fs.existsSync(path.join(outDir, `${run.run_id}.json`)));

			const votes = loadAllVotes(votesDir);
			assert.ok(votes.length > 0);
			const board = computeLeaderboard(votes);
			assert.ok(board.length > 0);

			const resumed = await runTournament({
				referencesDir: refsDir,
				outDir,
				podSize: 5,
				finalists: 4,
				seed: 20261219,
				judge: 'forensic',
				resume: true,
			});
			assert.equal(resumed.champion.slug, run.champion.slug);
			assert.deepEqual(
				resumed.golden_winners.map((w) => w.slug),
				run.golden_winners.map((w) => w.slug),
			);
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});

describe('runJudgeCalibrationTest', () => {
	it('passes swap invariance, craft-vs-slop, and Glicko-2 convergence checks', async () => {
		const tmp = makeTempDir();
		try {
			for (let i = 0; i < 6; i++) {
				writeSyntheticReference(tmp, `sample-${i}`, {
					heroBytes: 100_000 + i * 50_000,
					displaySize: `${32 + i * 6}px`,
					sectionsCount: 3 + i * 2,
				});
			}

			const cal = await runJudgeCalibrationTest({ referencesDir: tmp });
			assert.equal(cal.passed, true);
			assert.equal(cal.swap_consistency, 1);
			assert.equal(cal.craft_vs_slop, 1);
			assert.equal(cal.glicko_converged, true);
			assert.ok(cal.details.golden_mean_mu > cal.details.eliminated_mean_mu);
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});

describe('createAgyVisionPairJudge', () => {
	it('throws a clear error when agy binary is unavailable instead of faking a judgment', async () => {
		const tmp = makeTempDir();
		try {
			const a = writeSyntheticReference(tmp, 'a-site');
			const b = writeSyntheticReference(tmp, 'b-site');
			const judge = createAgyVisionPairJudge({
				agyBin: '/nonexistent/agy-binary-for-test',
				model: 'gemini-2.5-pro',
				referencesDir: tmp,
			});
			await assert.rejects(() => judge(a, b), /agy/i);
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});

describe('CLI tournament & judge-test subcommands', () => {
	it('executes judge-test and tournament via cli.mjs', () => {
		const tmp = makeTempDir();
		const refsDir = path.join(tmp, 'refs');
		const outDir = path.join(tmp, 'out');
		const votesDir = path.join(tmp, 'votes');
		fs.mkdirSync(refsDir, { recursive: true });
		try {
			for (let i = 0; i < 12; i++) {
				writeSyntheticReference(refsDir, `cli-ref-${String(i).padStart(2, '0')}`, {
					vertical: i % 2 === 0 ? 'SaaS' : 'Editorial',
					heroBytes: 100_000 + i * 20_000,
					displaySize: `${28 + i * 3}px`,
				});
			}

			const calOut = execFileSync(
				process.execPath,
				[CLI_PATH, 'judge-test', '--references-dir', refsDir, '--judge', 'forensic', '--json'],
				{ encoding: 'utf8' },
			);
			const cal = JSON.parse(calOut);
			assert.equal(cal.passed, true);

			const tourOut = execFileSync(
				process.execPath,
				[
					CLI_PATH,
					'tournament',
					'--references-dir', refsDir,
					'--votes-dir', votesDir,
					'--out-dir', outDir,
					'--pod-size', '4',
					'--finalists', '3',
					'--seed', '42',
					'--judge', 'forensic',
					'--expert-id', 'ai-judge-koth',
					'--json',
				],
				{ encoding: 'utf8' },
			);
			const tour = JSON.parse(tourOut);
			assert.equal(tour.total_entries, 12);
			assert.equal(tour.golden_winners.length, 3);
			assert.ok(fs.existsSync(path.join(outDir, 'latest.json')));
		} finally {
			fs.rmSync(tmp, { recursive: true, force: true });
		}
	});
});
