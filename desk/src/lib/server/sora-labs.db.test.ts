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
});
