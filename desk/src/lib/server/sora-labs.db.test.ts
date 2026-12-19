import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import type { User } from '$lib/domain/types';
import { closeDb, ensureReady, sql } from './db';
import {
	getSoraDeck,
	getSoraHealth,
	getSoraLeaderboard,
	getSoraReferenceDetail,
	getSoraReferenceHero,
	getSoraTournament,
	getSyncManifest,
	importSoraVotes,
	listSoraReferences,
	recordSoraVote,
	searchSoraMoodboard,
	SoraLabsError,
	upsertSoraReference,
	upsertSoraTournament,
} from './sora-labs-repo';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const run = DB_URL ? describe : describe.skip;

const TINY_WEBP = Buffer.from([
	0x52, 0x49, 0x46, 0x46, 0x1a, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50, 0x38, 0x20, 0x0e, 0x00, 0x00, 0x00,
	0x30, 0x01, 0x00, 0x9d, 0x01, 0x2a, 0x01, 0x00, 0x01, 0x00, 0x01, 0x40, 0x25, 0xa4,
]);

run('sora-labs-repo against Postgres', () => {
	let mario: User;

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();

		const [u] = await sql()`
			INSERT INTO users (email, name, password_hash, role, must_reset)
			VALUES ('mario@nomi.build', 'Mario', 'scrypt$stub$stub', 'admin', false)
			RETURNING id, email, name, role, member_id, must_reset`;
		mario = {
			id: Number(u.id),
			email: String(u.email),
			name: String(u.name),
			role: 'admin',
			memberId: u.member_id ? Number(u.member_id) : null,
			mustReset: false,
			isFounder: true,
			canEditWiki: true,
		};
	});

	afterAll(async () => {
		await closeDb();
	});

	it('upserts references, stores/preserves WebP hero bytes, and serves manifest', async () => {
		const first = await upsertSoraReference(
			{
				slug: 'linear-app',
				title: 'Linear',
				vertical: 'devtools',
				tier: 'gold',
				mode: 'dark',
				hero_base64: `data:image/webp;base64,${TINY_WEBP.toString('base64')}`,
				tags: ['minimal'],
			},
			mario.id,
		);
		expect(first.hero_sha256).toBeTruthy();

		const second = await upsertSoraReference(
			{
				slug: 'linear-app',
				title: 'Linear Updated',
				vertical: 'devtools',
				tier: 'gold',
				mode: 'dark',
				tags: ['minimal', 'keyboard'],
			},
			mario.id,
		);
		expect(second.hero_sha256).toBe(first.hero_sha256);

		const hero = await getSoraReferenceHero('linear-app');
		expect(hero?.mimeType).toBe('image/webp');
		expect(hero?.sha256).toBe(first.hero_sha256);

		const detail = await getSoraReferenceDetail('linear-app');
		expect(detail?.normalized_brand_system.hero_image_url).toContain('/api/sora-labs/media/linear-app?v=');

		const list = await listSoraReferences({ vertical: 'devtools' });
		expect(list.total).toBe(1);

		const manifest = await getSyncManifest();
		expect(manifest.references['linear-app'].hero_sha256).toBe(first.hero_sha256);

		await expect(
			upsertSoraReference(
				{ slug: 'bad-img', title: 'Bad', hero_base64: Buffer.from('<svg></svg>').toString('base64') },
				mario.id,
			),
		).rejects.toBeInstanceOf(SoraLabsError);
	});

	it('upserts tournament, imports historical votes, records human votes, and builds decks/leaderboard', async () => {
		await upsertSoraReference({ slug: 'stripe-com', title: 'Stripe', vertical: 'fintech', tier: 'gold', mode: 'light' }, mario.id);
		const tour = await upsertSoraTournament(
			{
				tournament_id: 'tour-001',
				judge_mode: 'forensic',
				total_candidates: 2,
				champion: { slug: 'linear-app', title: 'Linear' },
				golden_winners: [
					{ rank: 1, slug: 'linear-app', title: 'Linear', score: 9.5 },
					{ rank: 2, slug: 'stripe-com', title: 'Stripe', score: 9.2 },
				],
			},
			mario.id,
		);
		expect(tour.golden_count).toBe(2);

		const imported = await importSoraVotes(
			[
				{
					event_id: 'ai-ev-1',
					vote_source: 'ai_judge',
					expert_id: 'forensic',
					mode: 'pairwise',
					pair_id: 'koth-linear-app-vs-stripe-com',
					scenario_id: 'golden10',
					winner_id: 'ref:stripe-com',
					loser_id: 'ref:linear-app',
					verdict: 'right',
				},
			],
			mario,
		);
		expect(imported.imported).toBe(1);

		const recorded = await recordSoraVote(
			{
				event_id: 'human-ev-1',
				vote_source: 'ai_judge',
				mode: 'duel',
				pair_id: 'koth-linear-app-vs-stripe-com',
				scenario_id: 'golden10',
				left_id: 'ref:linear-app',
				right_id: 'ref:stripe-com',
				verdict: 'prefer_left',
				reason_tags: ['hierarchy'],
			},
			mario,
		);
		expect(recorded.event.vote_source).toBe('human_expert');
		expect(recorded.inserted).toBe(true);

		const lb = await getSoraLeaderboard('all');
		expect(lb.human_expert_votes).toBe(1);
		expect(lb.ai_judge_votes).toBe(1);
		expect(lb.disagreements).toHaveLength(1);

		const tournament = await getSoraTournament();
		expect(tournament.human_champion?.id).toBe('ref:linear-app');

		const deckFiltered = await getSoraDeck({ mode: 'golden10', reset: false, user: mario });
		expect(deckFiltered.pairs).toHaveLength(0);

		const deckReset = await getSoraDeck({ mode: 'golden10', reset: true, user: mario });
		expect(deckReset.pairs).toHaveLength(1);

		const health = await getSoraHealth();
		expect(health.references_count).toBe(2);
		expect(health.human_votes_count).toBe(1);
		expect(health.ai_votes_count).toBe(1);
	});

	it('stores v2 brand_system fields + spec_sha256, slices modules cleanly, and searches live moodboard', async () => {
		const v2BrandSystem = {
			schema_version: 2,
			llm_enriched: true,
			vision_model: 'gemini-2.5-pro',
			profile: { style_primary: 'obsidian-gpu', mood: ['dark', 'technical'] },
			data_display: { charts: ['sparkline'] },
			colours: {
				baseline: { ground: '#090b10', surface: '#12161f', ink: '#f5f7fa', accent: '#3b82f6' },
				baseline_families: { neutral: ['#090b10', '#12161f'], accent: ['#3b82f6'] },
			},
			typography: {
				display: 'Neue Haas Grotesk',
				body: 'Inter',
				mono: 'Berkeley Mono',
				families: ['Neue Haas Grotesk', 'Inter', 'Berkeley Mono'],
			},
			surfaces: { gradient_cards: [{ name: 'hero-glow' }] },
			elevation: { shadow_cards: [{ name: 'elevated-card' }] },
			interactions: { buttons: [{ label: 'Launch Engine', role: 'primary' }] },
			icons: { families: ['lucide'] },
			page_sections: [{ index: 1, tag: 'section', role: 'hero', heading: 'GPU Runtime' }],
			media: { logos: { header_logotype_svg: '<svg></svg>' } },
		};

		await upsertSoraReference(
			{
				slug: 'playcanvas',
				name: 'PlayCanvas',
				title: 'PlayCanvas',
				source_url: 'https://playcanvas.com',
				vertical: 'devtools',
				tier: 'gold',
				mode: 'dark',
				summary: 'WebGL GPU engine',
				ground_hex: '#090b10',
				accent_hex: '#3b82f6',
				tags: ['gpu', 'webgl', 'dark'],
				spec_sha256: 'abc123def456',
				brand_system: v2BrandSystem,
			},
			mario.id,
		);

		const full = await getSoraReferenceDetail('playcanvas');
		expect(full?.metadata?.spec_sha256).toBe('abc123def456');
		expect(full?.brand_system.profile).toEqual(v2BrandSystem.profile);
		expect(full?.brand_system.data_display).toEqual(v2BrandSystem.data_display);
		expect(full?.brand_system.surfaces).toEqual(v2BrandSystem.surfaces);
		expect(full?.brand_system.elevation).toEqual(v2BrandSystem.elevation);
		expect(full?.brand_system.interactions).toEqual(v2BrandSystem.interactions);
		expect(full?.brand_system.icons).toEqual(v2BrandSystem.icons);
		expect(full?.brand_system.page_sections).toEqual(v2BrandSystem.page_sections);
		expect(full?.brand_system.media).toEqual(v2BrandSystem.media);
		expect(full?.normalized_brand_system.profile).toEqual(v2BrandSystem.profile);
		expect(full?.normalized_brand_system.data_display).toEqual(v2BrandSystem.data_display);

		const sliced = await getSoraReferenceDetail('playcanvas', { modules: ['colors', 'assets'] });
		expect(sliced?.brand_system.schema_version).toBe(2);
		expect(sliced?.brand_system.colours).toEqual(v2BrandSystem.colours);
		expect(sliced?.brand_system.media).toEqual(v2BrandSystem.media);
		expect(sliced?.brand_system.surfaces).toBeUndefined();

		const search = await searchSoraMoodboard({
			prompt: 'obsidian gpu devtools',
			mode: 'dark',
			limit: 5,
		});
		expect(search.results[0].slug).toBe('playcanvas');
		expect(search.results[0].brand_name).toBe('PlayCanvas');
		expect(search.results[0].display_font).toBe('Neue Haas Grotesk');
		expect(search.results[0].schema_version).toBe(2);
		expect(search.results[0].llm_enriched).toBe(true);
	});

	it('extracts v2 typography.highlights, brand_identity keywords, style_classification, and executive_synthesis in search', async () => {
		await upsertSoraReference(
			{
				slug: 'v2-real-shape-engine',
				name: 'RealShape',
				title: 'RealShape',
				source_url: 'https://realshape.example',
				vertical: 'devtools',
				tier: 'gold',
				mode: 'dark',
				summary: '',
				ground_hex: '#20292b',
				accent_hex: '#f16726',
				tags: ['3d'],
				brand_system: {
					schema_version: 2,
					llm_enriched: true,
					profile: {
						brand_name: 'RealShape',
						industry: 'WebGL 3D Graphics',
					},
					brand_identity: {
						keywords: ['Gaussian Splatting', 'WebGPU'],
						executive_synthesis: 'Dark slate developer platform with interactive 3D viewport.',
						style_classification: {
							primary: 'Dark Technical Developer Platform',
						},
					},
					typography: {
						highlights: {
							display_font: 'Proxima Nova',
							body_font: 'Proxima Nova',
							mono_font: 'SF Mono',
						},
						titles: [{ font_family: 'Proxima Nova' }],
					},
					page_sections: [{ index: 1, role: 'hero' }],
				},
			},
			mario.id,
		);

		const search = await searchSoraMoodboard({
			prompt: 'gaussian splatting webgpu',
			mode: 'dark',
			limit: 5,
		});
		const match = search.results.find((r) => r.slug === 'v2-real-shape-engine');
		expect(match).toBeDefined();
		expect(match?.display_font).toBe('Proxima Nova');
		expect(match?.body_font).toBe('Proxima Nova');
		expect(match?.mono_font).toBe('SF Mono');
		expect(match?.style_primary).toBe('Dark Technical Developer Platform');
		expect(match?.why_it_matches).toContain('Proxima Nova');
		expect(match?.why_it_matches.toLowerCase()).toContain('webgpu');
		expect(search.matched_count).toBeGreaterThanOrEqual(1);

		const synthSearch = await searchSoraMoodboard({
			prompt: 'interactive viewport slate',
			mode: 'dark',
			limit: 5,
		});
		expect(synthSearch.results.some((r) => r.slug === 'v2-real-shape-engine')).toBe(true);
		expect(synthSearch.matched_count).toBeGreaterThanOrEqual(1);
	});
});
