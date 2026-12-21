import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, it } from 'node:test';
import { createSoraLabsServer, parseServerArgs, validateExternalUrl } from './server.mjs';

const PNG_1X1 = Buffer.from(
	'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
	'base64',
);

function makeTempFixtures() {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-server-test-'));
	const runsDir = path.join(root, '.sora-lab/runs');
	const referencesDir = path.join(root, '.sora-lab/references');
	const votesDir = path.join(root, '.sora-lab/votes');
	const verificationsDir = path.join(root, '.sora-lab/verifications');
	const tournamentsDir = path.join(root, '.sora-lab/tournaments');
	const extraCapturesDir = path.join(root, 'extra-captures');

	fs.mkdirSync(path.join(runsDir, 'gen-000/APP-01/captures'), { recursive: true });
	fs.mkdirSync(path.join(runsDir, 'gen-001/APP-01/captures'), { recursive: true });
	fs.mkdirSync(path.join(runsDir, 'gen-001/APP-02/captures'), { recursive: true });
	fs.mkdirSync(path.join(referencesDir, 'stripe-com/crawl'), { recursive: true });
	fs.mkdirSync(path.join(referencesDir, 'linear-app/crawl'), { recursive: true });
	fs.mkdirSync(votesDir, { recursive: true });
	fs.mkdirSync(verificationsDir, { recursive: true });
	fs.mkdirSync(tournamentsDir, { recursive: true });
	fs.mkdirSync(extraCapturesDir, { recursive: true });

	fs.writeFileSync(path.join(runsDir, 'gen-000/APP-01/captures/overview.png'), PNG_1X1);
	fs.writeFileSync(
		path.join(runsDir, 'gen-000/APP-01/summary.json'),
		JSON.stringify({
			scenario_id: 'APP-01',
			generation: 'gen-000',
			pass1_diagnostics: ['low contrast on CTA'],
			final_diagnostics: ['low contrast on CTA'],
			screens: [{ id: 'pos-main', name: 'POS Main', width: 1440, height: 900 }],
			png_files: ['captures/overview.png'],
		}),
	);
	fs.writeFileSync(
		path.join(runsDir, 'gen-000/APP-01/render-report-pass1.json'),
		JSON.stringify({ diagnostics: ['low contrast on CTA'], taste_lint: { issues: [] } }),
	);

	fs.writeFileSync(path.join(runsDir, 'gen-001/APP-01/captures/overview.png'), PNG_1X1);
	fs.writeFileSync(
		path.join(runsDir, 'gen-001/APP-01/summary.json'),
		JSON.stringify({
			scenario_id: 'APP-01',
			generation: 'gen-001',
			pass1_diagnostics: ['type ratio 1.6x'],
			final_diagnostics: [],
			screens: [{ id: 'pos-main', name: 'Kopi Teduh POS', width: 1440, height: 900 }],
			png_files: ['captures/overview.png'],
		}),
	);
	fs.writeFileSync(
		path.join(runsDir, 'gen-001/APP-01/render-report-pass1.json'),
		JSON.stringify({ diagnostics: ['type ratio 1.6x'], taste_lint: { issues: [] } }),
	);

	fs.writeFileSync(path.join(runsDir, 'gen-001/APP-02/captures/overview.png'), PNG_1X1);
	fs.writeFileSync(
		path.join(runsDir, 'gen-001/APP-02/summary.json'),
		JSON.stringify({
			scenario_id: 'APP-02',
			generation: 'gen-001',
			pass1_diagnostics: [],
			final_diagnostics: [],
			screens: [{ id: 'obs-dash', name: 'Layar Observability', width: 1440, height: 900 }],
			png_files: ['captures/overview.png'],
		}),
	);

	fs.writeFileSync(
		path.join(runsDir, 'gen-001/decision-input.json'),
		JSON.stringify({
			baseline: { trainMean: 17, holdoutMean: 21 },
			candidate: { trainMean: 23.5, holdoutMean: 23.5 },
			blindSummary: { resolvedVotes: [{ pairId: 'pair-01', scenarioId: 'APP-01', winnerRole: 'candidate' }] },
		}),
	);

	fs.writeFileSync(path.join(extraCapturesDir, 'mobile-shot.png'), PNG_1X1);

	fs.writeFileSync(path.join(referencesDir, 'stripe-com/crawl/hero.png'), PNG_1X1);
	fs.writeFileSync(
		path.join(referencesDir, 'stripe-com/brand-system.json'),
		JSON.stringify({ slug: 'stripe-com', palette: { accent: '#635bff' }, fonts: ['Sohne'] }),
	);
	fs.writeFileSync(
		path.join(referencesDir, 'stripe-com/taste-card.md'),
		'# Stripe\nCrisp mesh hero and tabular billing metrics.\n',
	);

	fs.writeFileSync(path.join(referencesDir, 'linear-app/crawl/hero.png'), PNG_1X1);
	fs.writeFileSync(
		path.join(referencesDir, 'linear-app/brand-system.json'),
		JSON.stringify({ slug: 'linear-app', palette: { bg: '#0b0c10' }, fonts: ['Inter'] }),
	);
	fs.writeFileSync(path.join(referencesDir, 'linear-app/taste-card.md'), '# Linear\nDark neutral craft.\n');

	fs.writeFileSync(
		path.join(referencesDir, 'index.json'),
		JSON.stringify([
			{
				slug: 'stripe-com',
				name: 'Stripe',
				vertical: 'fintech-saas',
				tier: 'gold',
				url: 'https://stripe.com',
				tagline: 'Financial infrastructure',
			},
			{
				slug: 'linear-app',
				name: 'Linear',
				vertical: 'developer-saas',
				tier: 'silver',
				url: 'https://linear.app',
				tagline: 'Issue tracking',
			},
		]),
	);

	fs.writeFileSync(
		path.join(verificationsDir, 'ver-001.json'),
		JSON.stringify({
			id: 'ver-001',
			url: 'http://127.0.0.1:4173',
			reference_slug: 'stripe-com',
			score: 91,
			passed: true,
			created_at: '2026-12-18T10:00:00Z',
			checks: [{ name: 'contrast', passed: true }],
		}),
	);

	return {
		root,
		runsDir,
		referencesDir,
		votesDir,
		verificationsDir,
		tournamentsDir,
		extraCapturesDir,
	};
}

function createMockVotesModule() {
	const store = [];
	return {
		recordVote(votesDir, voteInput) {
			if (!voteInput || !voteInput.expert_id || !voteInput.winner) {
				throw new Error('expert_id and winner are required');
			}
			const event = {
				vote_id: `v-${store.length + 1}`,
				recorded_at: '2026-12-18T19:00:00Z',
				votes_dir: votesDir,
				...voteInput,
			};
			store.push(event);
			return event;
		},
		loadAllVotes() {
			return [...store];
		},
		computeLeaderboard(votes) {
			const counts = new Map();
			const experts = new Map();
			for (const v of votes) {
				experts.set(v.expert_id, (experts.get(v.expert_id) ?? 0) + 1);
				const target = v.winner_id || v.winner;
				counts.set(target, (counts.get(target) ?? 0) + 1);
			}
			return {
				rankings: [...counts.entries()].map(([id, wins]) => ({ id, wins })),
				experts: [...experts.entries()].map(([expert_id, count]) => ({ expert_id, count })),
			};
		},
		buildRejectionCoachDigest(votes) {
			const rejected = votes.filter((v) => v.winner === 'reject' || v.winner === 'reject_both');
			return { total_rejections: rejected.length, top_tags: [] };
		},
		buildDisagreementSpotlight(votes, llmResults) {
			return { vote_count: votes.length, llm_count: Array.isArray(llmResults) ? llmResults.length : 0, items: [] };
		},
	};
}

const cleanupQueue = [];
afterEach(async () => {
	while (cleanupQueue.length > 0) {
		const fn = cleanupQueue.pop();
		await fn();
	}
});

async function startTestServer(extraOptions = {}) {
	const fixtures = makeTempFixtures();
	const votesModule = extraOptions.votesModule ?? createMockVotesModule();
	const instance = createSoraLabsServer({
		repoRoot: fixtures.root,
		runsDir: fixtures.runsDir,
		referencesDir: fixtures.referencesDir,
		votesDir: fixtures.votesDir,
		verificationsDir: fixtures.verificationsDir,
		tournamentsDir: fixtures.tournamentsDir,
		captureDirs: [fixtures.extraCapturesDir],
		votesModule,
		heartbeatMs: 0,
		...extraOptions,
	});
	const addr = await instance.listen(0, '127.0.0.1');
	cleanupQueue.push(async () => {
		await instance.close();
		fs.rmSync(fixtures.root, { recursive: true, force: true });
	});
	return { ...addr, fixtures, instance };
}

describe('sora-lab HTTP daemon', () => {
	it('parses CLI flags including --lan, --pin, --port, and repeatable/comma --captures-dir', () => {
		const parsed = parseServerArgs([
			'--port',
			'4555',
			'--lan',
			'--pin',
			'secret-99',
			'--captures-dir',
			'/tmp/a,/tmp/b',
			'--captures-dir',
			'/tmp/c',
		]);
		assert.equal(parsed.port, 4555);
		assert.equal(parsed.host, '0.0.0.0');
		assert.equal(parsed.pin, 'secret-99');
		assert.deepEqual(parsed.captureDirs, ['/tmp/a', '/tmp/b', '/tmp/c']);
	});

	it('serves /api/health and GET / LAN Studio HTML fallback', async () => {
		const { url, fixtures } = await startTestServer();

		const healthRes = await fetch(`${url}/api/health`);
		assert.equal(healthRes.status, 200);
		const health = await healthRes.json();
		assert.equal(health.ok, true);
		assert.equal(health.version, '0.1.0');
		assert.equal(health.auth_required, false);
		assert.equal(health.votesDir, fixtures.votesDir);

		const htmlRes = await fetch(`${url}/`);
		assert.equal(htmlRes.status, 200);
		assert.match(htmlRes.headers.get('content-type') ?? '', /text\/html/);
		const html = await htmlRes.text();
		assert.match(html, /Sora Labs/);
		assert.match(html, /Pairwise/);
		assert.match(html, /Leaderboard/);
		assert.match(html, /ArrowLeft/);
	});

	it('returns blinded pairs in pairwise mode and filtered cards in single mode from /api/deck', async () => {
		const { url } = await startTestServer();

		const pairRes = await fetch(`${url}/api/deck?mode=pairwise&subject=sora_gen`);
		assert.equal(pairRes.status, 200);
		const pairData = await pairRes.json();
		assert.equal(pairData.mode, 'pairwise');
		assert.ok(pairData.pairs.length >= 1);
		const app01Pair = pairData.pairs.find((p) => p.scenario_id === 'APP-01');
		assert.ok(app01Pair);
		assert.equal(app01Pair.subject_type, 'sora_gen');
		assert.ok(app01Pair.left.image_url.startsWith('/api/media/runs/'));
		assert.ok(app01Pair.right.image_url.startsWith('/api/media/runs/'));
		assert.notEqual(app01Pair.left.generation, app01Pair.right.generation);

		const singleRefRes = await fetch(`${url}/api/deck?mode=single&subject=reference`);
		assert.equal(singleRefRes.status, 200);
		const singleRef = await singleRefRes.json();
		assert.equal(singleRef.mode, 'single');
		assert.equal(singleRef.cards.length, 2);
		assert.ok(singleRef.cards.every((c) => c.image_url.startsWith('/api/media/references/')));

		const singleAllRes = await fetch(`${url}/api/deck?mode=single&subject=all`);
		const singleAll = await singleAllRes.json();
		assert.ok(singleAll.cards.some((c) => c.image_url.startsWith('/api/media/captures/')));
	});

	it('records votes via POST /api/votes, broadcasts SSE vote_recorded, and aggregates /api/leaderboard', async () => {
		const { url } = await startTestServer();

		const sseEvents = [];
		const sseAbort = new AbortController();
		const ssePromise = new Promise((resolve, reject) => {
			const req = http.get(`${url}/api/events`, { signal: sseAbort.signal }, (res) => {
				assert.equal(res.statusCode, 200);
				assert.match(res.headers['content-type'] ?? '', /text\/event-stream/);
				let buf = '';
				res.on('data', (chunk) => {
					buf += chunk.toString('utf8');
					const frames = buf.split('\n\n');
					buf = frames.pop() ?? '';
					for (const frame of frames) {
						if (!frame.trim() || frame.startsWith(':')) continue;
						const eventLine = frame.split('\n').find((l) => l.startsWith('event:'));
						const dataLine = frame.split('\n').find((l) => l.startsWith('data:'));
						if (eventLine && dataLine) {
							sseEvents.push({
								event: eventLine.slice(6).trim(),
								data: JSON.parse(dataLine.slice(5).trim()),
							});
							if (sseEvents.some((e) => e.event === 'vote_recorded')) {
								sseAbort.abort();
								resolve();
							}
						}
					}
				});
			});
			req.on('error', (err) => {
				if (err.name === 'AbortError' || sseAbort.signal.aborted) resolve();
				else reject(err);
			});
		});

		await new Promise((r) => setTimeout(r, 40));

		const voteRes = await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'mario',
				mode: 'pairwise',
				pair_id: 'pair-APP-01-gen-000-gen-001',
				scenario_id: 'APP-01',
				winner: 'right',
				winner_id: 'gen-001:APP-01',
				loser_id: 'gen-000:APP-01',
				tags: ['type-hierarchy'],
			}),
		});
		assert.equal(voteRes.status, 201);
		const votePayload = await voteRes.json();
		assert.equal(votePayload.ok, true);
		assert.equal(votePayload.event.expert_id, 'mario');
		assert.equal(votePayload.leaderboard.rankings[0].id, 'gen-001:APP-01');

		await ssePromise;
		assert.ok(sseEvents.some((e) => e.event === 'connected'));
		assert.ok(sseEvents.some((e) => e.event === 'vote_recorded'));

		const lbRes = await fetch(`${url}/api/leaderboard`);
		assert.equal(lbRes.status, 200);
		const lb = await lbRes.json();
		assert.equal(lb.total_votes, 1);
		assert.equal(lb.experts[0].expert_id, 'mario');
		assert.equal(lb.rankings[0].id, 'gen-001:APP-01');
		assert.equal(lb.coach_digest.total_rejections, 0);
		assert.equal(lb.disagreements.vote_count, 1);
	});

	it('filters /api/references and serves /api/references/:slug and /api/verifications', async () => {
		const { url } = await startTestServer();

		const listRes = await fetch(`${url}/api/references?tier=gold&q=stripe`);
		assert.equal(listRes.status, 200);
		const list = await listRes.json();
		assert.equal(list.total, 1);
		assert.equal(list.references[0].slug, 'stripe-com');

		const detailRes = await fetch(`${url}/api/references/stripe-com`);
		assert.equal(detailRes.status, 200);
		const detail = await detailRes.json();
		assert.equal(detail.brand_system.palette.accent, '#635bff');
		assert.match(detail.taste_card, /Stripe/);

		const missingRefRes = await fetch(`${url}/api/references/does-not-exist`);
		assert.equal(missingRefRes.status, 404);

		const verListRes = await fetch(`${url}/api/verifications`);
		assert.equal(verListRes.status, 200);
		const verList = await verListRes.json();
		assert.equal(verList.total, 1);
		assert.equal(verList.verifications[0].id, 'ver-001');

		const verDetailRes = await fetch(`${url}/api/verifications/ver-001`);
		assert.equal(verDetailRes.status, 200);
		const verDetail = await verDetailRes.json();
		assert.equal(verDetail.score, 91);
		assert.equal(verDetail.passed, true);

		const gensRes = await fetch(`${url}/api/generations`);
		assert.equal(gensRes.status, 200);
		const gens = await gensRes.json();
		assert.equal(gens.generations.length, 2);
		const gen001 = gens.generations.find((g) => g.id === 'gen-001');
		assert.equal(gen001.scenario_count, 2);
		assert.equal(gen001.total_pass1_diagnostics, 1);
		assert.equal(gen001.total_final_diagnostics, 0);
	});

	it('serves valid media and blocks path traversal and unknown scopes with 403', async () => {
		const { url, port, fixtures } = await startTestServer();

		const okRunImg = await fetch(`${url}/api/media/runs/gen-001/APP-01/captures/overview.png`);
		assert.equal(okRunImg.status, 200);
		assert.equal(okRunImg.headers.get('content-type'), 'image/png');
		const bytes = Buffer.from(await okRunImg.arrayBuffer());
		assert.deepEqual(bytes, PNG_1X1);

		const okRefImg = await fetch(`${url}/api/media/references/stripe-com/crawl/hero.png`);
		assert.equal(okRefImg.status, 200);

		const okCapImg = await fetch(`${url}/api/media/captures/0/mobile-shot.png`);
		assert.equal(okCapImg.status, 200);

		const rawTraversalStatus = await new Promise((resolve, reject) => {
			http
				.get({ host: '127.0.0.1', port, path: '/api/media/runs/../../package.json' }, (res) => {
					res.resume();
					resolve(res.statusCode);
				})
				.on('error', reject);
		});
		assert.equal(rawTraversalStatus, 403);

		const encodedDotDot = await new Promise((resolve, reject) => {
			http
				.get({ host: '127.0.0.1', port, path: '/api/media/references/%2e%2e/%2e%2e/package.json' }, (res) => {
					res.resume();
					resolve(res.statusCode);
				})
				.on('error', reject);
		});
		assert.equal(encodedDotDot, 403);

		const outsideSecret = path.join(fixtures.root, 'outside-secret.txt');
		fs.writeFileSync(outsideSecret, 'secret');
		fs.symlinkSync(outsideSecret, path.join(fixtures.runsDir, 'escape-link.txt'));
		const symlinkRes = await fetch(`${url}/api/media/runs/escape-link.txt`);
		assert.equal(symlinkRes.status, 403);

		const unknownScope = await fetch(`${url}/api/media/secret/file.png`);
		assert.equal(unknownScope.status, 403);
	});

	it('filters already-voted pairs by expert and validates vote/verification errors', async () => {
		const { url } = await startTestServer();

		const before = await fetch(`${url}/api/deck?mode=pairwise&subject=sora_gen&expert=alice`).then((r) => r.json());
		assert.equal(before.pairs.length, 1);

		const badVote = await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ expert_id: 'alice' }),
		});
		assert.equal(badVote.status, 400);

		const okVote = await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'alice',
				mode: 'pairwise',
				pair_id: before.pairs[0].pair_id,
				winner: 'left',
			}),
		});
		assert.equal(okVote.status, 201);

		const after = await fetch(`${url}/api/deck?mode=pairwise&subject=sora_gen&expert=alice`).then((r) => r.json());
		assert.equal(after.pairs.length, 0);

		const otherExpert = await fetch(`${url}/api/deck?mode=pairwise&subject=sora_gen&expert=bob`).then((r) => r.json());
		assert.equal(otherExpert.pairs.length, 1);

		const missingVer = await fetch(`${url}/api/verifications/nonexistent`);
		assert.equal(missingVer.status, 404);
	});

	it('enforces LAN --pin auth on /api/* while keeping /api/health open', async () => {
		const { url } = await startTestServer({ pin: 'lan-pin-2026' });

		const healthRes = await fetch(`${url}/api/health`);
		assert.equal(healthRes.status, 200);
		const health = await healthRes.json();
		assert.equal(health.auth_required, true);

		const unauthDeck = await fetch(`${url}/api/deck`);
		assert.equal(unauthDeck.status, 401);

		const wrongPin = await fetch(`${url}/api/leaderboard`, {
			headers: { 'x-sora-pin': 'wrong' },
		});
		assert.equal(wrongPin.status, 401);

		const bearerOk = await fetch(`${url}/api/deck`, {
			headers: { authorization: 'Bearer lan-pin-2026' },
		});
		assert.equal(bearerOk.status, 200);

		const headerOk = await fetch(`${url}/api/leaderboard`, {
			headers: { 'x-sora-pin': 'lan-pin-2026' },
		});
		assert.equal(headerOk.status, 200);
	});

	it('blocks SSRF/private URLs in /api/extract while allowing loopback in /api/verify', async () => {
		assert.equal(validateExternalUrl('https://stripe.com', { allowLoopback: false }).ok, true);
		assert.equal(validateExternalUrl('http://127.0.0.1:4173', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('http://localhost:3000', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('http://169.254.169.254/latest/meta-data', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('http://10.0.0.5', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('http://192.168.1.10', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('http://[::1]:8080', { allowLoopback: false }).ok, false);
		assert.equal(validateExternalUrl('file:///etc/passwd', { allowLoopback: true }).ok, false);
		assert.equal(validateExternalUrl('http://127.0.0.1:4173', { allowLoopback: true }).ok, true);
		assert.equal(validateExternalUrl('http://localhost:5173', { allowLoopback: true }).ok, true);
		assert.equal(validateExternalUrl('http://169.254.169.254/latest/meta-data', { allowLoopback: true }).ok, false);

		const spawnedCalls = [];
		const { url, fixtures } = await startTestServer({
			runScript: async (scriptPath, args) => {
				spawnedCalls.push({ scriptPath, args });
				if (scriptPath.endsWith('taste_verify.mjs')) {
					const outPath = path.join(fixtures.verificationsDir, 'ver-local.json');
					fs.writeFileSync(
						outPath,
						JSON.stringify({ id: 'ver-local', url: 'http://127.0.0.1:4173', score: 95, passed: true }),
					);
					return { code: 0, stdout: JSON.stringify({ id: 'ver-local', score: 95, passed: true }), stderr: '' };
				}
				return { code: 0, stdout: JSON.stringify({ slug: 'stripe-com' }), stderr: '' };
			},
		});

		const blockedExtract = await fetch(`${url}/api/extract`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ url: 'http://127.0.0.1:8080/internal' }),
		});
		assert.equal(blockedExtract.status, 400);
		assert.equal(spawnedCalls.length, 0);

		const okExtract = await fetch(`${url}/api/extract`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ url: 'https://stripe.com', slug: 'stripe-com' }),
		});
		assert.equal(okExtract.status, 200);
		assert.equal(spawnedCalls.length, 2);

		const okVerifyLocal = await fetch(`${url}/api/verify`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ url: 'http://127.0.0.1:4173', reference_slug: 'stripe-com' }),
		});
		assert.equal(okVerifyLocal.status, 200);
		const verifyData = await okVerifyLocal.json();
		assert.equal(verifyData.ok, true);
		assert.equal(verifyData.result.score, 95);
	});

	it('exposes extended telemetry fields on GET /api/health', async () => {
		const { url } = await startTestServer();
		const res = await fetch(`${url}/api/health`);
		assert.equal(res.status, 200);
		const health = await res.json();
		assert.equal(health.ok, true);
		assert.equal(health.status, 'ok');
		assert.equal(health.service, 'sora-lab-daemon');
		assert.equal(health.requires_pin, false);
		assert.equal(health.reference_count, 2);
		assert.equal(health.vote_count, 0);
		assert.equal(typeof health.corpus_count, 'number');
		assert.deepEqual(health.generations, ['gen-000', 'gen-001']);
		assert.equal(typeof health.uptime_seconds, 'number');
		assert.ok(health.uptime_seconds >= 0);
	});

	it('supports POST /api/vote alias and normalizes duel/triage payloads for real expert-votes', async () => {
		const { url, fixtures } = await startTestServer({ votesModule: null });

		const duelRes = await fetch(`${url}/api/vote`, {
			method: 'POST',
			headers: {
				'content-type': 'application/json',
				'x-expert-id': 'Elena',
				'x-expert-role': 'design_lead',
			},
			body: JSON.stringify({
				mode: 'duel',
				pair_id: 'pair-APP-01-gen-000-gen-001',
				scenario_id: 'APP-01',
				left_id: 'gen-000:APP-01',
				right_id: 'gen-001:APP-01',
				decision: 'prefer_right',
				tags: ['contrast'],
				notes: 'Crisper hierarchy on right',
			}),
		});
		assert.equal(duelRes.status, 201);
		const duelData = await duelRes.json();
		assert.equal(duelData.ok, true);
		assert.ok(duelData.recorded_id);
		assert.equal(duelData.total_votes, 1);
		assert.equal(duelData.event.expert_id, 'elena');
		assert.equal(duelData.event.expert_role, 'design_lead');
		assert.equal(duelData.event.mode, 'pairwise');
		assert.equal(duelData.event.verdict, 'right');
		assert.equal(duelData.event.subject_type, 'sora_gen');
		assert.equal(duelData.event.winner_id, 'gen-001:APP-01');
		assert.equal(duelData.event.loser_id, 'gen-000:APP-01');
		assert.deepEqual(duelData.event.reason_tags, ['contrast']);
		assert.equal(duelData.event.comment, 'Crisper hierarchy on right');

		const tieRes = await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'elena',
				mode: 'pairwise',
				left_id: 'gen-000:APP-01',
				right_id: 'gen-001:APP-01',
				verdict: 'tie',
			}),
		});
		assert.equal(tieRes.status, 201);
		const tieData = await tieRes.json();
		assert.equal(tieData.event.winner_id, 'gen-000:APP-01');
		assert.equal(tieData.event.loser_id, 'gen-001:APP-01');
		assert.equal(tieData.total_votes, 2);

		const triageRes = await fetch(`${url}/api/vote`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'elena',
				mode: 'triage',
				target_id: 'ref:stripe-com',
				verdict: 'approve',
				reason_tags: ['spacing_rhythm'],
			}),
		});
		assert.equal(triageRes.status, 201);
		const triageData = await triageRes.json();
		assert.equal(triageData.event.mode, 'single_swipe');
		assert.equal(triageData.event.subject_type, 'reference');
		assert.equal(triageData.event.candidate_id, 'ref:stripe-com');
		assert.equal(triageData.total_votes, 3);
		assert.ok(fs.existsSync(path.join(fixtures.votesDir, 'elena.votes.jsonl')));
	});

	it('normalizes GET /api/deck aliases, card fields, vertical filter, and orders sora_gen before reference pairs', async () => {
		const { url } = await startTestServer();

		const duelAll = await fetch(`${url}/api/deck?mode=duel&subject=all`, {
			headers: { 'x-expert-id': 'tester' },
		}).then((r) => r.json());
		assert.equal(duelAll.mode, 'pairwise');
		assert.equal(duelAll.expert, 'tester');
		assert.equal(duelAll.remaining, duelAll.total);
		assert.ok(duelAll.pairs.length >= 2);
		assert.equal(duelAll.pairs[0].subject_type, 'sora_gen');
		assert.equal(duelAll.pairs[duelAll.pairs.length - 1].subject_type, 'reference');
		const firstPair = duelAll.pairs[0];
		assert.equal(firstPair.id, firstPair.pair_id);
		assert.ok(firstPair.prompt);
		assert.equal(firstPair.modality, 'design');
		assert.equal(firstPair.left.generation_id, firstPair.left.generation);
		assert.equal(firstPair.left.preview_image_url, firstPair.left.image_url);
		assert.ok(Array.isArray(firstPair.left.tags));

		const triageVert = await fetch(`${url}/api/deck?mode=triage&subject=reference&vertical=fintech`).then((r) => r.json());
		assert.equal(triageVert.mode, 'single');
		assert.equal(triageVert.remaining, 1);
		assert.equal(triageVert.cards[0].slug, 'stripe-com');
		assert.equal(triageVert.cards[0].preview_image_url, triageVert.cards[0].image_url);
		assert.equal(triageVert.cards[0].generation_id, 'reference');
	});

	it('parses index.json entries wrapper, exposes verticals/tiers facets, and returns normalized_brand_system', async () => {
		const { url, fixtures } = await startTestServer();
		const entryDir = path.join(fixtures.referencesDir, 'api-client-workbench');
		fs.mkdirSync(path.join(entryDir, 'crawl'), { recursive: true });
		fs.writeFileSync(path.join(entryDir, 'crawl/hero.png'), PNG_1X1);
		fs.writeFileSync(
			path.join(entryDir, 'brand-system.json'),
			JSON.stringify({
				schema_version: 1,
				overview: {
					slug: 'api-client-workbench',
					title: 'Api Client Workbench',
					vertical: 'Developer Tools & IDEs',
					archetype: 'bento-product',
					mode: 'dark',
					best_for: 'API development platforms',
					captured_at: '2026-12-18T19:45:18.863Z',
					url: 'https://api-workbench.example.com',
				},
				brand_identity: {
					copy_tone: 'Concise technical utility',
					executive_synthesis: 'Dark bento workbench',
					style_classification: { primary: 'bento-product', forensic_evidence: '120 CSS vars' },
				},
				colours: {
					baseline: { ground: '#17100a', surface: '#0e0704', ink: '#cdbfad', muted: '#8a8f98', accent: '#e0531f', mode: 'dark' },
					insights: ['Ground to surface contrast discipline.'],
				},
				typography: {
					highlights: { display_font: 'Inter', body_font: 'Inter', mono_font: 'JetBrains Mono' },
					paragraphs: [{ tag: 'body', font_size: '16px', font_weight: '400', line_height: '24px' }],
				},
				surfaces: { texture_style: 'translucent-frosted-planes', highlights: ['Blur 6px header'] },
				layout: { classification: 'bento-grid', grid: { max_columns: 6, container_max_width: '1280px' }, section_separation: 'hairline' },
				elevation: { shadows: ['0 2px 10px rgba(0,0,0,0.4)'], borders: ['1px solid #222'] },
				interactions: { buttons: [{ label: 'Start', hover_changes: ['backgroundColor'] }], links: { hover_feedback: 'shift' } },
				structure: { dividers: ['1px solid #222'] },
				motion_design: { global_patterns: [{ property: 'transform', duration: '0.12s', easing: 'ease-out' }], insights: ['40 transitions'] },
				navigation: { top_navigation: { position: 'sticky', link_count: 6, has_primary_cta: true } },
				icons: { count: 15, groups: { ui_icon: 9 } },
				page_sections: [{ index: 1, tag: 'section', role: 'hero', heading: 'API Workbench', columns: 2 }],
				media: { website_assets: { og_image: 'https://api-workbench.example.com/og.png', images: [] } },
			}),
		);
		fs.writeFileSync(
			path.join(fixtures.referencesDir, 'index.json'),
			JSON.stringify({
				version: 1,
				entries: [
					{
						slug: 'api-client-workbench',
						vertical: 'Developer Tools & IDEs',
						mode: 'dark',
						tier: 'A',
						best_for: 'API development platforms',
						tags: ['dark', 'bento-product'],
						typography_ratios: { display_font: 'Inter', body_font: 'Inter' },
					},
					{
						slug: 'stripe-com',
						name: 'Stripe',
						vertical: 'Fintech',
						mode: 'light',
						tier: 'gold',
						url: 'https://stripe.com',
					},
				],
			}),
		);

		const listRes = await fetch(`${url}/api/references?tier=A`);
		assert.equal(listRes.status, 200);
		const list = await listRes.json();
		assert.equal(list.total, 1);
		assert.ok(list.verticals.includes('Fintech'));
		assert.ok(list.verticals.includes('Developer Tools & IDEs'));
		assert.ok(list.tiers.includes('gold'));
		assert.ok(list.tiers.includes('A'));
		const item = list.references[0];
		assert.equal(item.name, 'Api Client Workbench');
		assert.equal(item.title, 'Api Client Workbench');
		assert.equal(item.ground_hex, '#17100a');
		assert.equal(item.surface_hex, '#0e0704');
		assert.equal(item.accent_hex, '#e0531f');
		assert.equal(item.ink_hex, '#cdbfad');
		assert.equal(item.display_font, 'Inter');
		assert.equal(item.body_font, 'Inter');
		assert.equal(item.source_url, 'https://api-workbench.example.com');
		assert.equal(item.preview_image_url, item.image_url);

		const detail = await fetch(`${url}/api/references/api-client-workbench`).then((r) => r.json());
		assert.ok(detail.normalized_brand_system);
		const nbs = detail.normalized_brand_system;
		assert.equal(nbs.slug, 'api-client-workbench');
		assert.equal(nbs.source_url, 'https://api-workbench.example.com');
		assert.equal(nbs.overview.title, 'Api Client Workbench');
		assert.equal(nbs.overview.aesthetic_mode, 'dark');
		assert.ok(nbs.colours.tokens.some((t) => t.role === 'ground' && t.hex === '#17100a'));
		assert.equal(nbs.typography.display_font, 'Inter');
		assert.equal(nbs.typography.mono_font, 'JetBrains Mono');
		assert.equal(nbs.layout.container_max_width, '1280px');
		assert.equal(nbs.page_sections.length, 1);
		assert.equal(nbs.page_sections[0].name, 'API Workbench');
		assert.equal(nbs.taste_card.ground_hex, '#17100a');
		assert.equal(nbs.taste_card.accent_hex, '#e0531f');
	});

	it('falls back to raw-dom.json meta.url for normalized_brand_system.source_url when omitted elsewhere', async () => {
		const { url, fixtures } = await startTestServer();
		const refDir = path.join(fixtures.referencesDir, 'anon-sample-ref');
		fs.mkdirSync(path.join(refDir, 'crawl'), { recursive: true });
		fs.writeFileSync(
			path.join(refDir, 'brand-system.json'),
			JSON.stringify({
				overview: { title: 'Anon Sample Ref', mode: 'light', vertical: 'Retail' },
				colours: { baseline: { bg: '#ffffff', surface: '#f5f5f4', ink: '#111827', accent: '#f3f4f5' } },
			}),
		);
		fs.writeFileSync(
			path.join(refDir, 'raw-dom.json'),
			JSON.stringify({ meta: { url: 'https://example-retail.test/' } }),
		);
		fs.writeFileSync(path.join(refDir, 'taste-card.md'), '# Anon Sample Ref\n');
		fs.writeFileSync(
			path.join(fixtures.referencesDir, 'index.json'),
			JSON.stringify({
				version: 1,
				count: 1,
				entries: [
					{ slug: 'anon-sample-ref', title: 'Anon Sample Ref', vertical: 'Retail', mode: 'light', tier: 'A' },
				],
			}),
		);

		const detail = await fetch(`${url}/api/references/anon-sample-ref`).then((r) => r.json());
		assert.equal(detail.normalized_brand_system.source_url, 'https://example-retail.test/');
	});

	it('normalizes verifications from raw taste_verify output and rejects local .pen paths on POST /api/verify', async () => {
		const { url, fixtures } = await startTestServer({
			runScript: async (_scriptPath, args) => {
				assert.ok(args.includes('--mode'));
				assert.ok(args.includes('inspired_layout'));
				const outPath = path.join(fixtures.verificationsDir, 'ver-mode-1.json');
				fs.writeFileSync(
					outPath,
					JSON.stringify({
						mode: 'inspired_layout',
						overall_aligned_pct: 84,
						dimensions: {
							colours: { aligned_pct: 90, tokens: [{ token: 'accent', role: 'accent', left: '#008E58', right: '#008E58', not_in_reference: false }] },
							typography: { aligned_pct: 82, tokens: [{ token: 'scale', role: 'scale', left: 3.5, right: 2.8, not_in_reference: true }] },
							layout: { aligned_pct: 92, tokens: [] },
							surfaces: { aligned_pct: 70, tokens: [{ token: 'radius:999', role: 'radius', left: 0, right: 999, not_in_reference: true }] },
							elevation: { aligned_pct: 55, tokens: [] },
						},
						visual_identity: [
							{ category: 'Palette', region_hint: 'Global colors', summary: 'Aligned', forensic_rationale: 'Keep' },
						],
						fix_patch_prompt: 'Adjust border radius scale.',
					}),
				);
				return { code: 0, stdout: '{}', stderr: '' };
			},
		});

		fs.writeFileSync(
			path.join(fixtures.verificationsDir, 'pickle-vs-nomi-clone.json'),
			JSON.stringify({
				mode: 'clone',
				overall_aligned_pct: 62,
				dimensions: {
					colours: { aligned_pct: 40, tokens: [{ token: 'ink', role: 'ink', left: '#E9E4DA', right: '#5BE08F', not_in_reference: true }] },
					typography: { aligned_pct: 89, tokens: [] },
					layout: { aligned_pct: 100, tokens: [] },
					surfaces: { aligned_pct: 65, tokens: [] },
					elevation: { aligned_pct: 80, tokens: [] },
				},
				visual_identity: [
					{ category: 'Palette', region_hint: 'Surfaces', summary: 'Drift', forensic_rationale: 'Update tokens' },
				],
				fix_patch_prompt: 'Align palette.',
			}),
		);

		const list = await fetch(`${url}/api/verifications`).then((r) => r.json());
		const pickle = list.verifications.find((v) => v.id === 'pickle-vs-nomi-clone');
		assert.ok(pickle);
		assert.equal(pickle.overall_aligned_percent, 62);
		assert.equal(pickle.reference_name, 'Pickle');
		assert.equal(pickle.reference_slug, 'playful-companion-dunes');
		assert.equal(pickle.candidate_label, 'Nomi');
		assert.equal(pickle.normalized_report.dimensions.length, 5);
		assert.equal(pickle.normalized_report.dimensions[0].dimension, 'Colors');
		assert.equal(pickle.normalized_report.dimensions[0].status, 'red');
		assert.equal(pickle.normalized_report.dimensions[1].status, 'emerald');
		assert.equal(pickle.normalized_report.dimensions[3].status, 'amber');
		assert.equal(pickle.normalized_report.deviations.length, 1);
		assert.equal(pickle.normalized_report.deviations[0].not_in_reference, true);
		assert.equal(pickle.normalized_report.visual_identity[0].axis, 'Palette');

		const penReject = await fetch(`${url}/api/verify`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ candidate_path: '/tmp/sample.pen', reference_slug: 'stripe-com' }),
		});
		assert.equal(penReject.status, 400);
		const penErr = await penReject.json();
		assert.equal(penErr.ok, false);
		assert.match(penErr.error, /http/i);

		const verifyOk = await fetch(`${url}/api/verify`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				id: 'ver-mode-1',
				candidate_path: 'http://127.0.0.1:4173',
				reference_slug: 'stripe-com',
				mode: 'inspired_layout',
			}),
		});
		assert.equal(verifyOk.status, 200);
		const verifyBody = await verifyOk.json();
		assert.equal(verifyBody.overall_aligned_percent, 84);
		assert.equal(verifyBody.normalized_report.mode, 'inspired_layout');
		assert.equal(verifyBody.normalized_report.dimensions[4].status, 'red');
	});

	it('enriches /api/leaderboard rankings, coach_digest, disagreements, and /api/generations telemetry', async () => {
		const { url, fixtures } = await startTestServer({ votesModule: null });

		fs.writeFileSync(
			path.join(fixtures.runsDir, 'gen-001/decision-input.json'),
			JSON.stringify({
				baseline: { trainMean: 17, holdoutMean: 21, zeroWeedRate: 1 },
				candidate: { trainMean: 23.5, holdoutMean: 23.5, zeroWeedRate: 1, tokenRatio: 1.0025 },
				blindSummary: {
					resolvedVotes: [{ pairId: 'pair-01', scenarioId: 'APP-01', winner_id: 'gen-000:APP-01' }],
				},
			}),
		);

		const postVote = (body) =>
			fetch(`${url}/api/votes`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(body),
			});
		assert.equal(
			(
				await postVote({
					expert_id: 'alice',
					mode: 'pairwise',
					scenario_id: 'APP-01',
					left_id: 'gen-000:APP-01',
					right_id: 'gen-001:APP-01',
					verdict: 'right',
					reason_tags: ['contrast', 'hierarchy'],
				})
			).status,
			201,
		);
		assert.equal(
			(
				await postVote({
					expert_id: 'bob',
					mode: 'single_swipe',
					target_id: 'ref:stripe-com',
					verdict: 'reject',
					reason_tags: ['contrast'],
				})
			).status,
			201,
		);

		const lb = await fetch(`${url}/api/leaderboard`).then((r) => r.json());
		const stripeRow = lb.rankings.find((r) => r.id === 'ref:stripe-com');
		assert.ok(stripeRow);
		assert.equal(stripeRow.name, 'Stripe');
		assert.equal(stripeRow.vertical, 'fintech-saas');
		const contrastCoach = lb.coach_digest.find((c) => c.tag === 'contrast');
		assert.ok(contrastCoach);
		assert.equal(contrastCoach.recommendation, contrastCoach.hint);
		assert.ok(Math.abs(contrastCoach.share - 2 / 3) < 0.001);
		assert.equal(lb.disagreements.length, 1);
		assert.equal(lb.disagreements[0].item_a, 'gen-001:APP-01');
		assert.equal(lb.disagreements[0].item_b, 'gen-000:APP-01');
		assert.ok(lb.disagreements[0].id);
		assert.ok(lb.disagreements[0].expert_split);
		assert.deepEqual(lb.disagreements[0].top_reasons, ['contrast', 'hierarchy']);

		const gens = await fetch(`${url}/api/generations`).then((r) => r.json());
		const g0 = gens.generations.find((g) => g.id === 'gen-000');
		const g1 = gens.generations.find((g) => g.id === 'gen-001');
		assert.equal(g0.gen_id, 'gen-000');
		assert.equal(g0.label, 'Baseline');
		assert.equal(g0.status, 'baseline');
		assert.equal(g1.gen_id, 'gen-001');
		assert.equal(g1.label, 'Current');
		assert.equal(g1.status, 'champion');
		assert.equal(g1.train_mean, 23.5);
		assert.equal(g1.holdout_mean, 23.5);
		assert.equal(g1.train_delta, 6.5);
		assert.equal(g1.holdout_delta, 2.5);
		assert.equal(g1.pass1_diagnostics, 1);
		assert.equal(g1.zero_weed_passed, true);
		assert.equal(g1.token_ratio, 1.0025);
		assert.ok(gens.gate_readiness);
		assert.equal(gens.gate_readiness.recorded_votes, 2);
		assert.equal(gens.gate_readiness.tier1_experts_active, 2);
		assert.ok(Array.isArray(gens.gate_readiness.checks));
		assert.ok(Array.isArray(gens.cli_helpers) && gens.cli_helpers.length > 0);
	});

	it('renders Nomi v4 Emerald Light/Dark theme without indigo in LAN Studio HTML', async () => {
		const { url } = await startTestServer();
		const html = await fetch(`${url}/`).then((r) => r.text());
		assert.doesNotMatch(html, /#6366f1/i);
		assert.match(html, /#008E58/i);
		assert.match(html, /#3FCF95/i);
		assert.match(html, /prefers-color-scheme:\s*light/i);
		assert.match(html, /Compare A vs B/);
		assert.match(html, /Review Library/);
		assert.match(html, /Rankings/);
		assert.match(html, /Pick A/);
		assert.match(html, /Pick B/);
		assert.match(html, /Pass/);
		assert.match(html, /Keep/);
	});

	it('serves empty and enriched GET /api/tournament and exposes tournamentsDir on /api/health', async () => {
		const { url, fixtures } = await startTestServer({ votesModule: null });

		const health = await fetch(`${url}/api/health`).then((r) => r.json());
		assert.equal(health.tournamentsDir, fixtures.tournamentsDir);

		const emptyRes = await fetch(`${url}/api/tournament`);
		assert.equal(emptyRes.status, 200);
		const emptyData = await emptyRes.json();
		assert.equal(emptyData.has_tournament, false);
		assert.deepEqual(emptyData.golden_winners, []);
		assert.equal(emptyData.champion, null);
		assert.deepEqual(emptyData.stages, []);

		fs.writeFileSync(
			path.join(fixtures.referencesDir, 'stripe-com/brand-system.json'),
			JSON.stringify({
				colours: {
					baseline: {
						ground: '#f6f9fc',
						surface: '#ffffff',
						accent: '#635bff',
						ink: '#0a2540',
					},
				},
				typography: {
					highlights: {
						display_font: 'Sohne',
						body_font: 'Inter',
					},
				},
			}),
		);

		await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'forensic-bot',
				expert_role: 'ai_judge',
				mode: 'pairwise',
				subject_type: 'reference',
				left_id: 'ref:stripe-com',
				right_id: 'ref:linear-app',
				verdict: 'left',
			}),
		});

		fs.writeFileSync(
			path.join(fixtures.tournamentsDir, 'latest.json'),
			JSON.stringify({
				tournament_id: 't-001',
				created_at: '2026-12-18T21:00:00Z',
				judge: 'forensic',
				champion: {
					slug: 'stripe-com',
					id: 'ref:stripe-com',
					rank: 1,
					wins: 3,
					score: 94.5,
				},
				golden_winners: [
					{
						slug: 'stripe-com',
						id: 'ref:stripe-com',
						rank: 1,
						wins: 3,
						score: 94.5,
					},
					{
						slug: 'ghost-fallback',
						id: 'ref:ghost-fallback',
						rank: 2,
						wins: 2,
						score: 88,
						hero_image_url: '/fallback/ghost.png',
						glicko_mu: 1520,
						glicko_phi: 210,
						tier: 'gold',
						ground_hex: '#111111',
						accent_hex: '#00ff88',
						surface_hex: '#222222',
						display_font: 'Space Grotesk',
						body_font: 'Inter',
					},
				],
				stages: [{ stage: 'pods', match_count: 1 }],
			}),
		);

		const res = await fetch(`${url}/api/tournament`);
		assert.equal(res.status, 200);
		const data = await res.json();
		assert.equal(data.has_tournament, true);
		assert.equal(data.tournament_id, 't-001');
		assert.equal(data.stages.length, 1);

		const champ = data.champion;
		assert.equal(champ.slug, 'stripe-com');
		assert.equal(champ.hero_image_url, '/api/media/references/stripe-com/crawl/hero.png');
		assert.equal(typeof champ.glicko_mu, 'number');
		assert.ok(champ.glicko_mu > 1500);
		assert.equal(typeof champ.glicko_phi, 'number');
		assert.equal(champ.tier, 'gold');
		assert.equal(champ.ground_hex, '#f6f9fc');
		assert.equal(champ.accent_hex, '#635bff');
		assert.equal(champ.surface_hex, '#ffffff');
		assert.equal(champ.display_font, 'Sohne');
		assert.equal(champ.body_font, 'Inter');

		const ghost = data.golden_winners[1];
		assert.equal(ghost.slug, 'ghost-fallback');
		assert.equal(ghost.hero_image_url, '/fallback/ghost.png');
		assert.equal(ghost.glicko_mu, 1520);
		assert.equal(ghost.glicko_phi, 210);
		assert.equal(ghost.tier, 'gold');
		assert.equal(ghost.ground_hex, '#111111');
		assert.equal(ghost.accent_hex, '#00ff88');
		assert.equal(ghost.surface_hex, '#222222');
		assert.equal(ghost.display_font, 'Space Grotesk');
		assert.equal(ghost.body_font, 'Inter');
	});

	it('protects POST /api/tournament/run, restricts judge to forensic, and broadcasts SSE tournament_completed', async () => {
		const capturedArgs = [];
		const mockTournamentModule = {
			async runTournament(opts) {
				capturedArgs.push(opts);
				return {
					tournament_id: 't-live-1',
					champion: { slug: 'stripe-com', rank: 1, wins: 2, score: 91 },
					golden_winners: [{ slug: 'stripe-com', rank: 1, wins: 2, score: 91 }],
					stages: [{ stage: 'finals', match_count: 1 }],
				};
			},
		};
		const { url, fixtures } = await startTestServer({
			pin: 'tourney-pin',
			tournamentModule: mockTournamentModule,
		});

		const unauth = await fetch(`${url}/api/tournament/run`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({}),
		});
		assert.equal(unauth.status, 401);

		const badJudge = await fetch(`${url}/api/tournament/run`, {
			method: 'POST',
			headers: { 'content-type': 'application/json', 'x-sora-pin': 'tourney-pin' },
			body: JSON.stringify({ judge: 'claude-cli' }),
		});
		assert.equal(badJudge.status, 400);
		assert.equal(capturedArgs.length, 0);

		const runRes = await fetch(`${url}/api/tournament/run`, {
			method: 'POST',
			headers: { 'content-type': 'application/json', 'x-sora-pin': 'tourney-pin' },
			body: JSON.stringify({ pod_size: 4, finalists: 10, seed: 42, judge: 'forensic' }),
		});
		assert.equal(runRes.status, 200);
		const runData = await runRes.json();
		assert.equal(runData.ok, true);
		assert.equal(runData.has_tournament, true);
		assert.equal(runData.tournament_id, 't-live-1');
		assert.equal(capturedArgs.length, 1);
		assert.deepEqual(capturedArgs[0], {
			referencesDir: fixtures.referencesDir,
			votesDir: fixtures.votesDir,
			outDir: fixtures.tournamentsDir,
			podSize: 4,
			finalists: 10,
			seed: 42,
			judge: 'forensic',
		});

		const openServer = await startTestServer({ tournamentModule: mockTournamentModule });
		const sseEvents = [];
		const sseAbort = new AbortController();
		const ssePromise = new Promise((resolve, reject) => {
			const req = http.get(`${openServer.url}/api/events`, { signal: sseAbort.signal }, (res) => {
				let buf = '';
				res.on('data', (chunk) => {
					buf += chunk.toString('utf8');
					const frames = buf.split('\n\n');
					buf = frames.pop() ?? '';
					for (const frame of frames) {
						if (!frame.trim() || frame.startsWith(':')) continue;
						const eventLine = frame.split('\n').find((l) => l.startsWith('event:'));
						const dataLine = frame.split('\n').find((l) => l.startsWith('data:'));
						if (eventLine && dataLine) {
							sseEvents.push({
								event: eventLine.slice(6).trim(),
								data: JSON.parse(dataLine.slice(5).trim()),
							});
							if (sseEvents.some((e) => e.event === 'tournament_completed')) {
								sseAbort.abort();
								resolve();
							}
						}
					}
				});
			});
			req.on('error', (err) => {
				if (err.name === 'AbortError' || sseAbort.signal.aborted) resolve();
				else reject(err);
			});
		});

		await new Promise((r) => setTimeout(r, 40));
		const trigger = await fetch(`${openServer.url}/api/tournament/run`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({}),
		});
		assert.equal(trigger.status, 200);
		await ssePromise;
		assert.ok(sseEvents.some((e) => e.event === 'tournament_completed'));
	});

	it('serves golden10 King-of-the-Hill deck via mode=golden10 and pool=golden10 with expert filter and reset', async () => {
		const { url, fixtures } = await startTestServer();

		const emptyDeck = await fetch(`${url}/api/deck?mode=golden10`).then((r) => r.json());
		assert.deepEqual(emptyDeck, {
			mode: 'golden10',
			total: 0,
			remaining: 0,
			cards: [],
			pairs: [],
			has_tournament: false,
		});

		const thirdRefDir = path.join(fixtures.referencesDir, 'vercel-com/crawl');
		fs.mkdirSync(thirdRefDir, { recursive: true });
		fs.writeFileSync(path.join(thirdRefDir, 'hero.png'), PNG_1X1);
		fs.writeFileSync(
			path.join(fixtures.referencesDir, 'index.json'),
			JSON.stringify([
				{
					slug: 'stripe-com',
					name: 'Stripe',
					vertical: 'fintech-saas',
					tier: 'A',
					mode: 'light',
					ground_hex: '#f6f9fc',
					accent_hex: '#635bff',
					tags: ['mesh', 'billing'],
				},
				{
					slug: 'linear-app',
					name: 'Linear',
					vertical: 'developer-saas',
					tier: 'silver',
					mode: 'dark',
					ground_hex: '#0b0c10',
					accent_hex: '#5e6ad2',
					tags: ['dark'],
				},
				{
					slug: 'vercel-com',
					name: 'Vercel',
					vertical: 'cloud',
					tier: 'B',
					mode: 'dark',
					ground_hex: '#000000',
					accent_hex: '#ffffff',
					tags: ['mono'],
				},
			]),
		);

		fs.writeFileSync(
			path.join(fixtures.tournamentsDir, 'latest.json'),
			JSON.stringify({
				tournament_id: 't-koth',
				golden_winners: [
					{ slug: 'stripe-com', rank: 1, win_streak: 4, score: 96 },
					{ slug: 'linear-app', rank: 2, win_streak: 2, score: 91 },
					{ slug: 'vercel-com', rank: 3, win_streak: 1, score: 87 },
				],
				champion: { slug: 'stripe-com', rank: 1, win_streak: 4, score: 96 },
				stages: [],
			}),
		);

		const deck = await fetch(`${url}/api/deck?mode=golden10`).then((r) => r.json());
		assert.equal(deck.mode, 'golden10');
		assert.equal(deck.has_tournament, true);
		assert.equal(deck.cards.length, 3);
		assert.equal(deck.pairs.length, 2);
		assert.equal(deck.total, 2);
		assert.equal(deck.remaining, 2);

		const c0 = deck.cards[0];
		assert.equal(c0.id, 'ref:stripe-com');
		assert.equal(c0.slug, 'stripe-com');
		assert.equal(c0.title, 'Stripe');
		assert.equal(c0.vertical, 'fintech-saas');
		assert.equal(c0.tier, 'gold');
		assert.equal(c0.image_url, '/api/media/references/stripe-com/crawl/hero.png');
		assert.equal(c0.preview_image_url, c0.image_url);
		assert.equal(c0.hero_image_url, c0.image_url);
		assert.equal(c0.ground_hex, '#f6f9fc');
		assert.equal(c0.accent_hex, '#635bff');
		assert.equal(c0.mode, 'light');
		assert.deepEqual(c0.tags, ['mesh', 'billing']);
		assert.match(c0.subtitle, /#1/);
		assert.match(c0.subtitle, /4/);
		assert.match(c0.subtitle, /96/);

		assert.equal(deck.pairs[0].left.slug, 'stripe-com');
		assert.equal(deck.pairs[0].right.slug, 'linear-app');
		assert.equal(deck.pairs[1].left.slug, 'stripe-com');
		assert.equal(deck.pairs[1].right.slug, 'vercel-com');

		const aliasDeck = await fetch(`${url}/api/deck?pool=golden10`).then((r) => r.json());
		assert.equal(aliasDeck.mode, 'golden10');
		assert.equal(aliasDeck.pairs.length, 2);

		await fetch(`${url}/api/votes`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				expert_id: 'mario',
				mode: 'pairwise',
				pair_id: deck.pairs[0].pair_id,
				winner: 'left',
				winner_id: deck.pairs[0].left.id,
				loser_id: deck.pairs[0].right.id,
			}),
		});

		const filtered = await fetch(`${url}/api/deck?mode=golden10&expert=mario`).then((r) => r.json());
		assert.equal(filtered.pairs.length, 1);
		assert.equal(filtered.pairs[0].right.slug, 'vercel-com');

		const resetDeck = await fetch(`${url}/api/deck?mode=golden10&expert=mario&reset=true`).then((r) => r.json());
		assert.equal(resetDeck.pairs.length, 2);
	});

	it('splits human_expert_votes and ai_judge_votes on GET /api/leaderboard', async () => {
		const { url } = await startTestServer({ votesModule: null });

		const post = (body) =>
			fetch(`${url}/api/votes`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(body),
			});

		assert.equal(
			(
				await post({
					expert_id: 'alice',
					expert_role: 'design_lead',
					mode: 'pairwise',
					subject_type: 'reference',
					left_id: 'ref:stripe-com',
					right_id: 'ref:linear-app',
					verdict: 'left',
				})
			).status,
			201,
		);
		assert.equal(
			(
				await post({
					expert_id: 'bob',
					mode: 'single_swipe',
					subject_type: 'reference',
					target_id: 'ref:stripe-com',
					verdict: 'approve',
				})
			).status,
			201,
		);
		assert.equal(
			(
				await post({
					expert_id: 'forensic-judge',
					expert_role: 'ai_judge',
					mode: 'pairwise',
					subject_type: 'reference',
					left_id: 'ref:stripe-com',
					right_id: 'ref:linear-app',
					verdict: 'right',
				})
			).status,
			201,
		);

		const lb = await fetch(`${url}/api/leaderboard`).then((r) => r.json());
		assert.equal(lb.total_votes, 3);
		assert.equal(lb.human_expert_votes, 2);
		assert.equal(lb.ai_judge_votes, 1);
		assert.ok(Array.isArray(lb.rankings));
		assert.ok(Array.isArray(lb.coach_digest));
		assert.ok(Array.isArray(lb.disagreements));
	});
});
