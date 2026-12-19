import { describe, expect, it } from 'vitest';
import {
	buildGolden10DeckFromData,
	buildHumanVsAiDisagreements,
	buildPairwiseDeckFromData,
	buildRejectionCoach,
	buildSingleDeckFromData,
	COACH_HINTS,
	computeGlickoLeaderboard,
	computePaletteSimilarity,
	detectImageMime,
	hexToOklab,
	isLightHex,
	isSafeSlug,
	MOOD_SYNONYMS,
	normalizeIncomingVote,
	pickBrandSystemModules,
	sanitizeExpertId,
	searchSoraReferences,
	SORA_REJECTION_TAGS,
	type SoraReferenceSummary,
	type SoraSearchCandidate,
	type SoraVoteEvent,
} from './sora-labs';

function makeVote(overrides: Partial<SoraVoteEvent> & Pick<SoraVoteEvent, 'event_id'>): SoraVoteEvent {
	return {
		voter_user_id: 1,
		expert_id: 'mario',
		expert_name: 'Mario',
		expert_role: 'founder',
		vote_source: 'human_expert',
		mode: 'pairwise',
		subject_type: 'reference',
		scenario_id: 'golden10',
		pair_id: null,
		winner_id: null,
		loser_id: null,
		candidate_id: null,
		verdict: 'left',
		reason_tags: [],
		comment: '',
		voted_at: '2026-12-19T00:00:00.000Z',
		...overrides,
	};
}

function makeRef(slug: string, overrides: Partial<SoraReferenceSummary> = {}): SoraReferenceSummary {
	return {
		id: `ref:${slug}`,
		slug,
		name: slug.replace(/-/g, ' '),
		title: slug.replace(/-/g, ' '),
		source_url: `https://example.com/${slug}`,
		vertical: 'fintech',
		tier: 'gold',
		mode: 'dark',
		summary: 'Clean editorial layout',
		best_for: 'SaaS dashboards',
		ground_hex: '#0b0f14',
		surface_hex: '#141a22',
		ink_hex: '#f5f7fa',
		accent_hex: '#10b981',
		tags: ['minimal', 'editorial'],
		hero_image_url: `/api/sora-labs/media/${slug}?v=deadbeef`,
		is_golden: false,
		updated_at: '2026-12-19T00:00:00.000Z',
		...overrides,
	};
}

describe('constants', () => {
	it('exports rejection tags and matching coach hints', () => {
		expect(SORA_REJECTION_TAGS).toContain('typography_scale');
		expect(SORA_REJECTION_TAGS).toContain('mobile_fit');
		expect(SORA_REJECTION_TAGS.length).toBe(8);
		for (const tag of SORA_REJECTION_TAGS) {
			expect(typeof COACH_HINTS[tag]).toBe('string');
			expect(COACH_HINTS[tag].length).toBeGreaterThan(10);
		}
	});
});

describe('sanitizeExpertId', () => {
	it('normalizes names and emails into safe lowercase identifiers', () => {
		expect(sanitizeExpertId('  Mario.Prasetyo ')).toBe('mario-prasetyo');
		expect(sanitizeExpertId('trian_dev')).toBe('trian_dev');
		expect(sanitizeExpertId('User+1')).toBe('user-1');
	});

	it('rejects empty or punctuation-only values', () => {
		expect(() => sanitizeExpertId('')).toThrow();
		expect(() => sanitizeExpertId('   ')).toThrow();
		expect(() => sanitizeExpertId('---')).toThrow();
	});
});

describe('isSafeSlug', () => {
	it('allows valid lowercase slugs and rejects path traversal or uppercase', () => {
		expect(isSafeSlug('linear-app')).toBe(true);
		expect(isSafeSlug('stripe_2026')).toBe(true);
		expect(isSafeSlug('a')).toBe(true);
		expect(isSafeSlug('')).toBe(false);
		expect(isSafeSlug('../etc')).toBe(false);
		expect(isSafeSlug('Upper-Case')).toBe(false);
		expect(isSafeSlug('-leading-dash')).toBe(false);
		expect(isSafeSlug('a'.repeat(122))).toBe(false);
	});
});

describe('isLightHex', () => {
	it('classifies light and dark hex colors by relative luminance', () => {
		expect(isLightHex('#ffffff')).toBe(true);
		expect(isLightHex('#fff')).toBe(true);
		expect(isLightHex('#f4f4f5')).toBe(true);
		expect(isLightHex('#0a0a0b')).toBe(false);
		expect(isLightHex('#111')).toBe(false);
		expect(isLightHex(null)).toBe(false);
		expect(isLightHex('not-a-color')).toBe(false);
	});
});

describe('detectImageMime', () => {
	it('detects WebP, PNG, and JPEG from magic bytes', () => {
		const webp = new Uint8Array([0x52, 0x49, 0x46, 0x46, 0x1a, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50]);
		const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x00]);
		const jpg = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, 0x4a, 0x46, 0x49, 0x46, 0x00, 0x01]);
		const bad = new Uint8Array([0x3c, 0x73, 0x76, 0x67, 0x20, 0x78, 0x6d, 0x6c, 0x6e, 0x73, 0x3d, 0x22]);

		expect(detectImageMime(webp)).toBe('image/webp');
		expect(detectImageMime(png)).toBe('image/png');
		expect(detectImageMime(jpg)).toBe('image/jpeg');
		expect(detectImageMime(bad)).toBeNull();
		expect(detectImageMime(new Uint8Array([0x89, 0x50]))).toBeNull();
	});
});

describe('computeGlickoLeaderboard', () => {
	it('ranks pairwise winners above losers and computes confidence intervals', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: 'v1',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:beta',
				verdict: 'left',
				voted_at: '2026-12-19T00:00:01.000Z',
			}),
			makeVote({
				event_id: 'v2',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:beta',
				verdict: 'right',
				voted_at: '2026-12-19T00:00:02.000Z',
			}),
			makeVote({
				event_id: 'v3',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:gamma',
				verdict: 'tie',
				voted_at: '2026-12-19T00:00:03.000Z',
			}),
		];

		const rows = computeGlickoLeaderboard(votes);
		expect(rows).toHaveLength(3);
		expect(rows[0].id).toBe('ref:alpha');
		expect(rows[0].mu).toBeGreaterThan(1500);
		expect(rows[0].wins).toBe(2);
		expect(rows[0].ties).toBe(1);
		expect(rows[0].total_matches).toBe(3);
		expect(rows[0].ci_low).toBeLessThan(rows[0].mu);
		expect(rows[0].ci_high).toBeGreaterThan(rows[0].mu);

		const beta = rows.find((r) => r.id === 'ref:beta')!;
		expect(beta.mu).toBeLessThan(1500);
		expect(beta.losses).toBe(2);
		expect(beta.win_rate).toBe(0);
	});

	it('handles single_swipe super_like, approve, and reject verdicts', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({ event_id: 's1', mode: 'single_swipe', candidate_id: 'ref:star', verdict: 'super_like' }),
			makeVote({ event_id: 's2', mode: 'single_swipe', candidate_id: 'ref:ok', verdict: 'approve' }),
			makeVote({ event_id: 's3', mode: 'single_swipe', candidate_id: 'ref:bad', verdict: 'reject' }),
		];

		const rows = computeGlickoLeaderboard(votes);
		const byId = new Map(rows.map((r) => [r.id, r]));
		expect(byId.get('ref:star')!.mu).toBeGreaterThan(byId.get('ref:ok')!.mu);
		expect(byId.get('ref:ok')!.mu).toBeGreaterThan(byId.get('ref:bad')!.mu);
		expect(byId.get('ref:star')!.super_likes).toBe(1);
		expect(byId.get('ref:ok')!.approvals).toBe(1);
		expect(byId.get('ref:bad')!.rejections).toBe(1);
	});
});

describe('buildRejectionCoach', () => {
	it('aggregates reason tags from rejections and pairwise losses only', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: '1',
				mode: 'single_swipe',
				candidate_id: 'ref:a',
				verdict: 'reject',
				scenario_id: 's1',
				reason_tags: ['color_slop', 'contrast'],
			}),
			makeVote({
				event_id: '2',
				mode: 'pairwise',
				winner_id: 'ref:b',
				loser_id: 'ref:a',
				verdict: 'left',
				scenario_id: 's2',
				reason_tags: ['color_slop', 'custom_issue'],
			}),
			makeVote({
				event_id: '3',
				mode: 'pairwise',
				winner_id: 'ref:b',
				loser_id: 'ref:c',
				verdict: 'tie',
				reason_tags: ['spacing_rhythm'],
			}),
			makeVote({
				event_id: '4',
				mode: 'single_swipe',
				candidate_id: 'ref:d',
				verdict: 'approve',
				reason_tags: ['hierarchy'],
			}),
		];

		const coach = buildRejectionCoach(votes);
		expect(coach.map((c) => c.tag)).toEqual(['color_slop', 'contrast', 'custom_issue']);
		expect(coach[0].count).toBe(2);
		expect(coach[0].share).toBeCloseTo(0.5, 4);
		expect(coach[0].affected_subjects).toEqual(['ref:a']);
		expect(coach[0].scenarios).toEqual(['s1', 's2']);
		expect(coach[0].hint).toBe(COACH_HINTS.color_slop);
		expect(coach[2].hint).toContain('custom_issue');
	});
});

describe('buildHumanVsAiDisagreements', () => {
	it('detects majority human expert disagreements against ai_judge votes', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: 'h1',
				vote_source: 'human_expert',
				expert_id: 'mario',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:human-fav',
				loser_id: 'ref:ai-fav',
				verdict: 'left',
				reason_tags: ['hierarchy'],
			}),
			makeVote({
				event_id: 'h2',
				vote_source: 'human_expert',
				expert_id: 'trian',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:human-fav',
				loser_id: 'ref:ai-fav',
				verdict: 'left',
			}),
			makeVote({
				event_id: 'h3',
				vote_source: 'human_expert',
				expert_id: 'brama',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:ai-fav',
				loser_id: 'ref:human-fav',
				verdict: 'right',
			}),
			makeVote({
				event_id: 'ai1',
				vote_source: 'ai_judge',
				expert_id: 'forensic',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:ai-fav',
				loser_id: 'ref:human-fav',
				verdict: 'right',
			}),
			makeVote({
				event_id: 'h4',
				vote_source: 'human_expert',
				expert_id: 'mario',
				pair_id: 'p2',
				scenario_id: 'sc2',
				winner_id: 'ref:same',
				loser_id: 'ref:other',
				verdict: 'left',
			}),
			makeVote({
				event_id: 'ai2',
				vote_source: 'ai_judge',
				expert_id: 'forensic',
				pair_id: 'p2',
				scenario_id: 'sc2',
				winner_id: 'ref:same',
				loser_id: 'ref:other',
				verdict: 'left',
			}),
		];

		const items = buildHumanVsAiDisagreements(votes);
		expect(items).toHaveLength(1);
		expect(items[0].expert_winner).toBe('ref:human-fav');
		expect(items[0].llm_winner).toBe('ref:ai-fav');
		expect(items[0].expert_votes.winner_votes).toBe(2);
		expect(items[0].top_reasons).toEqual(['hierarchy']);
	});
});

describe('normalizeIncomingVote', () => {
	const actor = {
		userId: 7,
		expertId: 'mario',
		expertName: 'Mario',
		expertRole: 'admin',
		voteSource: 'human_expert' as const,
	};

	it('normalizes duel/prefer_left aliases and overrides spoofed actor fields', () => {
		const event = normalizeIncomingVote(
			{
				mode: 'duel',
				verdict: 'prefer_left',
				left_id: 'ref:alpha',
				right_id: 'ref:beta',
				pair_id: 'koth-alpha-vs-beta',
				scenario_id: 'golden10',
				expert_id: 'spoofed',
				vote_source: 'ai_judge',
				reason_tags: ['contrast', 'contrast', '  '],
				comment: 'Better typography',
			},
			actor,
		);

		expect(event.mode).toBe('pairwise');
		expect(event.verdict).toBe('left');
		expect(event.winner_id).toBe('ref:alpha');
		expect(event.loser_id).toBe('ref:beta');
		expect(event.pair_id).toBe('koth-alpha-vs-beta');
		expect(event.expert_id).toBe('mario');
		expect(event.vote_source).toBe('human_expert');
		expect(event.voter_user_id).toBe(7);
		expect(event.reason_tags).toEqual(['contrast']);
		expect(event.event_id.length).toBeGreaterThan(8);
	});

	it('normalizes triage/target_id single swipe payloads', () => {
		const event = normalizeIncomingVote(
			{
				mode: 'triage',
				verdict: 'super_like',
				target_id: 'ref:linear',
			},
			actor,
		);
		expect(event.mode).toBe('single_swipe');
		expect(event.candidate_id).toBe('ref:linear');
		expect(event.verdict).toBe('super_like');
	});

	it('throws on invalid vote payloads', () => {
		expect(() => normalizeIncomingVote({ mode: 'pairwise', verdict: 'left' }, actor)).toThrow();
		expect(() => normalizeIncomingVote({ mode: 'single_swipe', candidate_id: 'ref:a', verdict: 'tie' }, actor)).toThrow();
	});
});

describe('deck builders', () => {
	const refs = [makeRef('alpha'), makeRef('beta'), makeRef('gamma')];

	it('builds golden10 deck with KOTH pairs and respects votedPairKeys/reset', () => {
		const empty = buildGolden10DeckFromData(null, refs, new Set(), false);
		expect(empty.has_tournament).toBe(false);
		expect(empty.pairs).toHaveLength(0);

		const tournament = {
			golden_winners: [
				{ rank: 1, slug: 'alpha', title: 'Alpha', score: 9.4 },
				{ rank: 2, slug: 'beta', title: 'Beta', score: 9.1 },
				{ rank: 3, slug: 'gamma', title: 'Gamma', score: 8.8 },
			],
		};
		const voted = new Set(['koth-alpha-vs-beta']);
		const filtered = buildGolden10DeckFromData(tournament, refs, voted, false);
		expect(filtered.has_tournament).toBe(true);
		expect(filtered.cards).toHaveLength(3);
		expect(filtered.pairs).toHaveLength(1);
		expect(filtered.pairs[0].right.slug).toBe('gamma');
		expect(filtered.champion?.slug).toBe('alpha');

		const resetDeck = buildGolden10DeckFromData(tournament, refs, voted, true);
		expect(resetDeck.pairs).toHaveLength(2);
	});

	it('builds pairwise deck skipping already voted pairs', () => {
		const voted = new Set(['ref:alpha||ref:beta']);
		const deck = buildPairwiseDeckFromData(refs, voted, 10);
		expect(deck.mode).toBe('pairwise');
		expect(deck.pairs).toHaveLength(2);
		expect(deck.remaining).toBe(2);
	});

	it('builds single deck skipping already voted candidates', () => {
		const voted = new Set(['ref:alpha']);
		const deck = buildSingleDeckFromData(refs, voted, 10);
		expect(deck.mode).toBe('single');
		expect(deck.cards.map((c) => c.slug)).toEqual(['beta', 'gamma']);
		expect(deck.remaining).toBe(2);
	});
});

describe('MOOD_SYNONYMS & OKLab color math', () => {
	it('exports core mood synonym families', () => {
		expect(MOOD_SYNONYMS.fun).toContain('playful');
		expect(MOOD_SYNONYMS.dark).toContain('obsidian');
		expect(MOOD_SYNONYMS.minimal).toContain('quiet');
		expect(MOOD_SYNONYMS.editorial).toContain('serif');
		expect(MOOD_SYNONYMS.terminal).toContain('gpu');
		expect(MOOD_SYNONYMS.fintech).toContain('payments');
		expect(MOOD_SYNONYMS.ai).toContain('copilot');
		expect(MOOD_SYNONYMS.glass).toContain('frosted');
		expect(MOOD_SYNONYMS.bento).toContain('modular');
		expect(MOOD_SYNONYMS.brutalist).toContain('bold');
	});

	it('converts hex strings accurately to OKLab', () => {
		const black = hexToOklab('#000000');
		const white = hexToOklab('#ffffff');
		const green = hexToOklab('#10b981');
		const shorthand = hexToOklab('#fff');

		expect(black.L).toBeCloseTo(0, 3);
		expect(white.L).toBeCloseTo(1, 3);
		expect(white.a).toBeCloseTo(0, 3);
		expect(white.b).toBeCloseTo(0, 3);
		expect(shorthand.L).toBeCloseTo(1, 3);
		expect(green.L).toBeGreaterThan(0.5);
		expect(green.a).toBeLessThan(0);
	});

	it('computes normalized OKLab palette similarity in [0, 1]', () => {
		expect(computePaletteSimilarity('#10b981', '#10b981')).toBeCloseTo(1, 4);
		expect(computePaletteSimilarity('#10b981', '#14b881')).toBeGreaterThan(0.85);
		expect(computePaletteSimilarity('#000000', '#ffffff')).toBeLessThan(0.15);
		expect(computePaletteSimilarity(null, '#10b981')).toBe(0);
		expect(computePaletteSimilarity('invalid', '#10b981')).toBe(0);
	});
});

describe('pickBrandSystemModules', () => {
	const fullSpec = {
		schema_version: 2,
		llm_enriched: true,
		vision_model: 'gemini-2.5-pro',
		profile: { style_primary: 'obsidian-precision' },
		colours: { baseline: { ground: '#0a0a0c' }, baseline_families: { neutral: ['#0a0a0c'] } },
		typography: { display: 'Inter', body: 'Inter', mono: 'JetBrains Mono' },
		surfaces: { gradient_cards: [{ name: 'hero' }] },
		elevation: { shadow_cards: [{ name: 'card' }] },
		interactions: { buttons: [{ label: 'Deploy' }] },
		icons: { families: ['lucide'] },
		page_sections: [{ index: 1, role: 'hero' }],
		media: { logos: { header_logotype_svg: '<svg/>' } },
	};

	it('returns full brandSystem when modules are omitted, empty, or all', () => {
		expect(pickBrandSystemModules(fullSpec)).toBe(fullSpec);
		expect(pickBrandSystemModules(fullSpec, [])).toBe(fullSpec);
		expect(pickBrandSystemModules(fullSpec, ['all'])).toBe(fullSpec);
	});

	it('slices requested modules with alias normalization and metadata preserved', () => {
		const sliced = pickBrandSystemModules(fullSpec, ['colors', 'assets', 'sections', 'typography']);
		expect(sliced.schema_version).toBe(2);
		expect(sliced.llm_enriched).toBe(true);
		expect(sliced.vision_model).toBe('gemini-2.5-pro');
		expect(sliced.colours).toEqual(fullSpec.colours);
		expect(sliced.media).toEqual(fullSpec.media);
		expect(sliced.page_sections).toEqual(fullSpec.page_sections);
		expect(sliced.typography).toEqual(fullSpec.typography);
		expect(sliced.surfaces).toBeUndefined();
		expect(sliced.interactions).toBeUndefined();
	});
});

describe('searchSoraReferences', () => {
	const candidates: SoraSearchCandidate[] = [
		{
			slug: 'playcanvas',
			brand_name: 'PlayCanvas',
			title: 'PlayCanvas',
			source_url: 'https://playcanvas.com',
			mode: 'dark',
			vertical: 'devtools',
			style_primary: 'gpu-terminal',
			display_font: 'Neue Haas Grotesk',
			body_font: 'Inter',
			mono_font: 'Berkeley Mono',
			ground_hex: '#090b10',
			accent_hex: '#3b82f6',
			palette_5: ['#090b10', '#111827', '#1f2937', '#f3f4f6', '#3b82f6'],
			summary: 'WebGL GPU engine developer platform',
			best_for: 'Interactive 3D devtools',
			tags: ['gpu', 'webgl', 'developer', 'dark'],
			human_mu: 1640,
			is_golden: true,
			schema_version: 2,
			llm_enriched: true,
			hero_image_url: '/api/sora-labs/media/playcanvas?v=11111111',
		},
		{
			slug: 'linear-app',
			brand_name: 'Linear',
			title: 'Linear',
			source_url: 'https://linear.app',
			mode: 'dark',
			vertical: 'devtools',
			style_primary: 'obsidian-minimal',
			display_font: 'Linear Display',
			body_font: 'Inter',
			mono_font: 'JetBrains Mono',
			ground_hex: '#08090a',
			accent_hex: '#5e6ad2',
			palette_5: ['#08090a', '#121316', '#23252a', '#f7f8f8', '#5e6ad2'],
			summary: 'Calm precision issue tracker',
			best_for: 'Software engineering workspaces',
			tags: ['minimal', 'dark', 'keyboard', 'developer'],
			human_mu: 1690,
			is_golden: true,
			schema_version: 2,
			llm_enriched: true,
			hero_image_url: '/api/sora-labs/media/linear-app?v=22222222',
		},
		{
			slug: 'raycast-app',
			brand_name: 'Raycast',
			title: 'Raycast',
			source_url: 'https://raycast.com',
			mode: 'dark',
			vertical: 'devtools',
			style_primary: 'obsidian-glass',
			display_font: 'Inter',
			body_font: 'Inter',
			mono_font: 'JetBrains Mono',
			ground_hex: '#07080a',
			accent_hex: '#ff6363',
			palette_5: ['#07080a', '#14151a', '#262730', '#ffffff', '#ff6363'],
			summary: 'Fast launcher for developers with frosted panels',
			best_for: 'Productivity CLI tools',
			tags: ['terminal', 'frosted', 'dark', 'developer'],
			ai_mu: 1580,
			is_golden: false,
			schema_version: 2,
			llm_enriched: false,
			hero_image_url: '/api/sora-labs/media/raycast-app?v=33333333',
		},
		{
			slug: 'duolingo-fun',
			brand_name: 'Duolingo',
			title: 'Duolingo',
			source_url: 'https://duolingo.com',
			mode: 'light',
			vertical: 'edtech',
			style_primary: 'playful-mascot',
			display_font: 'Feather Bold',
			body_font: 'DIN Round',
			mono_font: '',
			ground_hex: '#ffffff',
			accent_hex: '#58cc02',
			palette_5: ['#ffffff', '#f7f7f7', '#e5e5e5', '#3c3c3c', '#58cc02'],
			summary: 'Whimsical mascot-led language learning',
			best_for: 'Consumer habit apps',
			tags: ['playful', 'mascot', 'light'],
			human_mu: 1540,
			is_golden: false,
			schema_version: 1,
			llm_enriched: false,
			hero_image_url: '/api/sora-labs/media/duolingo-fun?v=44444444',
		},
		{
			slug: 'anthropic-editorial',
			brand_name: 'Anthropic',
			title: 'Anthropic',
			source_url: 'https://anthropic.com',
			mode: 'light',
			vertical: 'ai',
			style_primary: 'warm-editorial',
			display_font: 'Styrene A',
			body_font: 'Tiempos Text',
			mono_font: 'JetBrains Mono',
			ground_hex: '#faf9f5',
			accent_hex: '#d97757',
			palette_5: ['#faf9f5', '#f0eee6', '#d6d3c9', '#141413', '#d97757'],
			summary: 'Warm paper magazine typography for AI research',
			best_for: 'Editorial AI portals',
			tags: ['serif', 'warm', 'ai', 'magazine'],
			human_mu: 1620,
			is_golden: true,
			schema_version: 2,
			llm_enriched: true,
			hero_image_url: '/api/sora-labs/media/anthropic-editorial?v=55555555',
		},
	];

	it('ranks dark GPU/developer matches first, preserves real brand names and raw fonts, and picks discovery neighbor', () => {
		const res = searchSoraReferences(candidates, 'dark gpu infra developer', {
			mode: 'dark',
			limit: 2,
			includeDiscovery: true,
		});

		expect(res.total_indexed).toBe(5);
		expect(res.matched_count).toBeGreaterThanOrEqual(2);
		expect(res.results).toHaveLength(2);
		expect(res.results[0].slug).toBe('playcanvas');
		expect(res.results[0].brand_name).toBe('PlayCanvas');
		expect(res.results[0].display_font).toBe('Neue Haas Grotesk');
		expect(res.results[0].mono_font).toBe('Berkeley Mono');
		expect(res.results[0].why_it_matches.length).toBeGreaterThan(5);
		expect(res.results[0].similar_slugs.length).toBeGreaterThan(0);
		expect(res.results[0].similar_slugs).not.toContain('playcanvas');
		expect(res.discovery).not.toBeNull();
		expect(res.discovery?.match_tier).toBe('discovery');
		expect(['playcanvas', res.results[1].slug]).not.toContain(res.discovery!.slug);
		expect(res.groups.discovery).toHaveLength(1);
	});

	it('expands mood synonyms for whimsical and editorial queries', () => {
		const playful = searchSoraReferences(candidates, 'whimsical fun learning', { limit: 3 });
		expect(playful.results[0].slug).toBe('duolingo-fun');
		expect(playful.results[0].brand_name).toBe('Duolingo');
		expect(playful.results[0].display_font).toBe('Feather Bold');

		const editorial = searchSoraReferences(candidates, 'warm magazine serif llm', { limit: 3 });
		expect(editorial.results[0].slug).toBe('anthropic-editorial');
		expect(editorial.results[0].body_font).toBe('Tiempos Text');
	});

	it('supports similarTo Style-Graph traversal excluding anchor slug', () => {
		const res = searchSoraReferences(candidates, '', {
			similarTo: 'linear-app',
			limit: 3,
			includeDiscovery: false,
		});

		expect(res.results.map((r) => r.slug)).not.toContain('linear-app');
		expect(res.results[0].mode).toBe('dark');
		expect(res.discovery).toBeNull();
		expect(res.groups.discovery).toEqual([]);
	});

	it('prioritizes human_mu over is_golden over ai_mu and rewards OKLab targetColor match', () => {
		const greenMatch = searchSoraReferences(candidates, '', {
			targetColor: '#58cc02',
			limit: 5,
			includeDiscovery: false,
		});
		expect(greenMatch.results[0].slug).toBe('duolingo-fun');
	});
});
