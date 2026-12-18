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
	const extraCapturesDir = path.join(root, 'extra-captures');

	fs.mkdirSync(path.join(runsDir, 'gen-000/APP-01/captures'), { recursive: true });
	fs.mkdirSync(path.join(runsDir, 'gen-001/APP-01/captures'), { recursive: true });
	fs.mkdirSync(path.join(runsDir, 'gen-001/APP-02/captures'), { recursive: true });
	fs.mkdirSync(path.join(referencesDir, 'stripe-com/crawl'), { recursive: true });
	fs.mkdirSync(path.join(referencesDir, 'linear-app/crawl'), { recursive: true });
	fs.mkdirSync(votesDir, { recursive: true });
	fs.mkdirSync(verificationsDir, { recursive: true });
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
});
