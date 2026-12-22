import { execFile } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import assert from 'node:assert/strict';
import { afterEach, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { loadAllVotes, recordVote } from './expert-votes.mjs';
import {
	compressHeroImage,
	defaultSessionPath,
	loadSavedPortalSession,
	loginToPortal,
	pullFromPortal,
	pushToPortal,
	resolvePortalAuth,
	savePortalSession,
} from './sync.mjs';

const execFileAsync = promisify(execFile);

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.join(THIS_DIR, 'cli.mjs');

const PNG_1X1 = Buffer.from(
	'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
	'base64',
);

const FAKE_WEBP = Buffer.from('RIFF\x18\x00\x00\x00WEBPVP8 \x0c\x00\x00\x00fakewebpdata');

const tempDirs = [];

function makeTempDir(prefix = 'sora-sync-test-') {
	const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
	tempDirs.push(dir);
	return dir;
}

function sha256Hex(buf) {
	return crypto.createHash('sha256').update(buf).digest('hex');
}

function writeReferenceFixture(referencesDir, slug, { heroBytes = PNG_1X1, includeHero = true, brand = true, rawDom = true, tasteCard = true, metaJson = null } = {}) {
	const slugDir = path.join(referencesDir, slug);
	fs.mkdirSync(slugDir, { recursive: true });
	if (includeHero) {
		const crawlDir = path.join(slugDir, 'crawl');
		fs.mkdirSync(crawlDir, { recursive: true });
		fs.writeFileSync(path.join(crawlDir, 'hero.png'), heroBytes);
	}
	if (brand) {
		fs.writeFileSync(
			path.join(slugDir, 'brand-system.json'),
			JSON.stringify({
				overview: {
					title: `Brand ${slug}`,
					url: `https://${slug}.example.com`,
					mode: 'dark',
					vertical: 'saas',
					best_for: 'Product teams',
				},
				colours: {
					baseline: {
						ground: '#0a0a0c',
						surface: '#141418',
						ink: '#f4f4f6',
						accent: '#6366f1',
					},
				},
				typography: {
					highlights: {
						display_font: 'Inter',
						body_font: 'Inter',
					},
				},
			}),
		);
	}
	if (rawDom) {
		fs.writeFileSync(
			path.join(slugDir, 'raw-dom.json'),
			JSON.stringify({
				meta: {
					url: `https://${slug}.example.com`,
					finalUrl: `https://${slug}.example.com/`,
				},
			}),
		);
	}
	if (tasteCard) {
		fs.writeFileSync(path.join(slugDir, 'taste-card.md'), `# ${slug}\n\nClean dark layout.\n`);
	}
	if (metaJson) {
		fs.writeFileSync(path.join(slugDir, 'meta.json'), JSON.stringify(metaJson));
	}
}

function createJsonResponse(status, body) {
	return {
		ok: status >= 200 && status < 300,
		status,
		statusText: status === 200 ? 'OK' : 'Error',
		headers: new Headers({ 'content-type': 'application/json' }),
		async text() {
			return typeof body === 'string' ? body : JSON.stringify(body);
		},
		async json() {
			return typeof body === 'string' ? JSON.parse(body) : body;
		},
	};
}

afterEach(() => {
	while (tempDirs.length > 0) {
		const dir = tempDirs.pop();
		fs.rmSync(dir, { recursive: true, force: true });
	}
});

describe('session persistence and auth resolution', () => {
	it('computes defaultSessionPath inside .sora-lab', () => {
		assert.equal(
			defaultSessionPath('/tmp/my-repo'),
			path.join('/tmp/my-repo', '.sora-lab', 'portal-session.json'),
		);
	});

	it('saves only allowed fields with 0o600 permissions and never persists password', () => {
		const root = makeTempDir();
		const sessionPath = defaultSessionPath(root);

		savePortalSession(sessionPath, {
			portal_url: 'https://portal.example.com///',
			token: 'npt_secret_token',
			email: 'designer@example.com',
			name: 'Ada Lovelace',
			user_id: 'usr_123',
			saved_at: '2026-12-19T08:00:00.000Z',
			password: 'SUPER_SECRET_PASSWORD',
			extra_secret: 'should-not-exist',
		});

		const stat = fs.statSync(sessionPath);
		assert.equal(stat.mode & 0o777, 0o600);

		const saved = loadSavedPortalSession(sessionPath);
		assert.deepEqual(Object.keys(saved).sort(), ['email', 'name', 'portal_url', 'saved_at', 'token', 'user_id']);
		assert.equal(saved.portal_url, 'https://portal.example.com');
		assert.equal(saved.token, 'npt_secret_token');
		assert.equal(saved.email, 'designer@example.com');
		assert.equal(saved.name, 'Ada Lovelace');
		assert.equal(saved.user_id, 'usr_123');
		assert.equal(saved.saved_at, '2026-12-19T08:00:00.000Z');
		const raw = fs.readFileSync(sessionPath, 'utf8');
		assert.equal(raw.includes('SUPER_SECRET_PASSWORD'), false);
		assert.equal(raw.includes('extra_secret'), false);
	});

	it('returns null for missing or invalid saved session files', () => {
		const root = makeTempDir();
		const missing = path.join(root, 'missing.json');
		assert.equal(loadSavedPortalSession(missing), null);

		const corrupt = path.join(root, 'corrupt.json');
		fs.writeFileSync(corrupt, '{not-json');
		assert.equal(loadSavedPortalSession(corrupt), null);
	});

	it('resolves auth with CLI > env > saved session priority and strips trailing slashes', () => {
		const root = makeTempDir();
		savePortalSession(defaultSessionPath(root), {
			portal_url: 'https://saved.example.com/',
			token: 'npt_saved',
			email: 'saved@example.com',
			name: 'Saved User',
			user_id: 'u1',
		});

		const fromSaved = resolvePortalAuth({}, {}, root);
		assert.equal(fromSaved.portalUrl, 'https://saved.example.com');
		assert.equal(fromSaved.token, 'npt_saved');

		const fromEnv = resolvePortalAuth(
			{ url: true, token: '' },
			{ NOMI_PORTAL_URL: 'https://env.example.com///', NOMI_PORTAL_TOKEN: 'npt_env' },
			root,
		);
		assert.equal(fromEnv.portalUrl, 'https://env.example.com');
		assert.equal(fromEnv.token, 'npt_env');

		const fromCli = resolvePortalAuth(
			{ url: 'https://cli.example.com/', token: 'npt_cli' },
			{ NOMI_PORTAL_URL: 'https://env.example.com', NOMI_PORTAL_TOKEN: 'npt_env' },
			root,
		);
		assert.equal(fromCli.portalUrl, 'https://cli.example.com');
		assert.equal(fromCli.token, 'npt_cli');

		const mixed = resolvePortalAuth({ url: 'https://override.example.com/' }, {}, root);
		assert.equal(mixed.portalUrl, 'https://override.example.com');
		assert.equal(mixed.token, 'npt_saved');
	});
});

describe('loginToPortal', () => {
	it('validates required inputs before making network requests', async () => {
		let called = false;
		const fetchImpl = async () => {
			called = true;
			return createJsonResponse(200, {});
		};
		await assert.rejects(() => loginToPortal({ portalUrl: '', email: 'a@b.com', password: 'pw', fetchImpl }), /portal/i);
		await assert.rejects(() => loginToPortal({ portalUrl: 'https://p.test', email: '', password: 'pw', fetchImpl }), /email/i);
		await assert.rejects(() => loginToPortal({ portalUrl: 'https://p.test', email: 'a@b.com', password: '', fetchImpl }), /password/i);
		assert.equal(called, false);
	});

	it('posts login credentials, saves session without password, and returns result', async () => {
		const root = makeTempDir();
		const sessionPath = defaultSessionPath(root);
		let captured = null;
		const fetchImpl = async (url, init) => {
			captured = { url, method: init.method, body: JSON.parse(init.body), headers: init.headers };
			return createJsonResponse(200, {
				ok: true,
				token: 'npt_login_tok',
				token_id: 'tok_1',
				user: {
					id: 'usr_42',
					email: 'lead@nomi.test',
					name: 'Lead Designer',
					role: 'admin',
					memberId: 'mem_42',
				},
			});
		};

		const res = await loginToPortal({
			portalUrl: 'https://portal.nomi.test/',
			email: 'lead@nomi.test',
			password: 'my-secret-password',
			deviceName: 'macbook-pro',
			sessionPath,
			fetchImpl,
		});

		assert.equal(captured.url, 'https://portal.nomi.test/api/sora-labs/auth/login');
		assert.equal(captured.method, 'POST');
		assert.deepEqual(captured.body, {
			email: 'lead@nomi.test',
			password: 'my-secret-password',
			device_name: 'macbook-pro',
		});
		assert.equal(res.ok, true);
		assert.equal(res.portal_url, 'https://portal.nomi.test');
		assert.equal(res.token, 'npt_login_tok');
		assert.equal(res.user.email, 'lead@nomi.test');

		const saved = loadSavedPortalSession(sessionPath);
		assert.equal(saved.token, 'npt_login_tok');
		assert.equal(saved.user_id, 'usr_42');
		assert.equal(fs.readFileSync(sessionPath, 'utf8').includes('my-secret-password'), false);
	});

	it('throws a clear error on HTTP failure without leaking the password', async () => {
		const pw = 'top-secret-pw-999';
		const fetchImpl = async () => createJsonResponse(401, { error: `Invalid credentials for ${pw}` });

		await assert.rejects(
			() => loginToPortal({ portalUrl: 'https://portal.nomi.test', email: 'a@b.com', password: pw, fetchImpl }),
			(err) => {
				assert.match(err.message, /401/);
				assert.equal(err.message.includes(pw), false);
				return true;
			},
		);
	});
});

describe('compressHeroImage', () => {
	it('converts image to WebP via ffmpeg runner, hashes final bytes, and cleans up temp files', () => {
		const root = makeTempDir();
		const imgPath = path.join(root, 'hero.png');
		fs.writeFileSync(imgPath, PNG_1X1);

		let capturedArgs = null;
		let tempOutPath = null;
		const res = compressHeroImage(imgPath, {
			maxWidth: 1280,
			quality: 80,
			runFfmpeg(args, { outputPath }) {
				capturedArgs = args;
				tempOutPath = outputPath;
				fs.writeFileSync(outputPath, FAKE_WEBP);
				return { status: 0 };
			},
		});

		assert.equal(res.compressed, true);
		assert.equal(res.mime, 'image/webp');
		assert.deepEqual(res.bytes, FAKE_WEBP);
		assert.equal(res.sha256, sha256Hex(FAKE_WEBP));
		assert.ok(capturedArgs.includes('libwebp'));
		assert.ok(capturedArgs.includes('80'));
		assert.ok(capturedArgs.some((arg) => arg.includes("min(1280,iw)")));
		assert.equal(fs.existsSync(tempOutPath), false);
	});

	it('falls back to raw bytes when ffmpeg fails, throws, or emits empty output', () => {
		const root = makeTempDir();
		const jpgPath = path.join(root, 'hero.jpg');
		const rawJpg = Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x01, 0x02]);
		fs.writeFileSync(jpgPath, rawJpg);

		const failRes = compressHeroImage(jpgPath, {
			runFfmpeg: () => ({ status: 1 }),
		});
		assert.equal(failRes.compressed, false);
		assert.equal(failRes.mime, 'image/jpeg');
		assert.deepEqual(failRes.bytes, rawJpg);
		assert.equal(failRes.sha256, sha256Hex(rawJpg));

		let thrownTempPath = null;
		const throwRes = compressHeroImage(jpgPath, {
			runFfmpeg(_args, { outputPath }) {
				thrownTempPath = outputPath;
				fs.writeFileSync(outputPath, Buffer.from('partial'));
				throw new Error('ffmpeg missing');
			},
		});
		assert.equal(throwRes.compressed, false);
		assert.equal(throwRes.mime, 'image/jpeg');
		assert.equal(fs.existsSync(thrownTempPath), false);

		const emptyRes = compressHeroImage(jpgPath, {
			runFfmpeg(_args, { outputPath }) {
				fs.writeFileSync(outputPath, Buffer.alloc(0));
				return { status: 0 };
			},
		});
		assert.equal(emptyRes.compressed, false);
		assert.equal(emptyRes.mime, 'image/jpeg');
	});
});

describe('pushToPortal', () => {
	it('skips unchanged references, uploads missing/changed refs with bounded concurrency, syncs tournament, and chunks votes by 200', async () => {
		const root = makeTempDir();
		const referencesDir = path.join(root, 'references');
		const votesDir = path.join(root, 'votes');
		const tournamentsDir = path.join(root, 'tournaments');
		const cacheDir = path.join(root, 'cache');
		fs.mkdirSync(referencesDir, { recursive: true });
		fs.mkdirSync(votesDir, { recursive: true });
		fs.mkdirSync(tournamentsDir, { recursive: true });

		const heroUnchanged = Buffer.concat([PNG_1X1, Buffer.from('same')]);
		const heroChanged = Buffer.concat([PNG_1X1, Buffer.from('new-bytes')]);
		const heroNew = Buffer.concat([PNG_1X1, Buffer.from('brand-new')]);
		const expectedUnchangedSha = sha256Hex(heroUnchanged);

		writeReferenceFixture(referencesDir, 'unchanged-site', { heroBytes: heroUnchanged });
		writeReferenceFixture(referencesDir, 'changed-site', { heroBytes: heroChanged });
		writeReferenceFixture(referencesDir, 'new-site', { heroBytes: heroNew, metaJson: { custom_note: 'extra' } });
		writeReferenceFixture(referencesDir, 'no-hero-existing', { includeHero: false });
		writeReferenceFixture(referencesDir, 'no-hero-new', { includeHero: false });

		const tournament = {
			run_id: 'tour_2026',
			champion: { slug: 'new-site', score: 98 },
			golden_set: ['new-site'],
		};
		fs.writeFileSync(path.join(tournamentsDir, 'latest.json'), JSON.stringify(tournament));

		for (let i = 0; i < 450; i += 1) {
			recordVote(votesDir, {
				expert_id: 'alice',
				expert_role: 'designer',
				mode: 'single_swipe',
				subject_type: 'reference',
				candidate_id: `ref:site-${i}`,
				verdict: i % 2 === 0 ? 'approve' : 'reject',
			});
		}

		const uploadedRefs = [];
		const voteChunks = [];
		let uploadedTournament = null;
		let inFlight = 0;
		let maxInFlight = 0;
		let compressCalls = 0;

		const compressFn = (imagePath) => {
			compressCalls += 1;
			const bytes = fs.readFileSync(imagePath);
			return {
				bytes,
				mime: 'image/webp',
				sha256: sha256Hex(bytes),
				compressed: true,
			};
		};

		const fetchImpl = async (url, init = {}) => {
			if (url === 'https://portal.test/api/sora-labs/sync/manifest') {
				return createJsonResponse(200, {
					references: {
						'unchanged-site': { hero_sha256: expectedUnchangedSha, updated_at: '2026-12-19T00:00:00Z' },
						'changed-site': { hero_sha256: 'old_sha_value', updated_at: '2026-12-19T00:00:00Z' },
						'no-hero-existing': { hero_sha256: null, updated_at: '2026-12-19T00:00:00Z' },
					},
					tournament_id: null,
					vote_count: 0,
				});
			}
			if (url === 'https://portal.test/api/sora-labs/sync/references') {
				assert.equal(init.headers.Authorization, 'Bearer npt_tok');
				inFlight += 1;
				maxInFlight = Math.max(maxInFlight, inFlight);
				await new Promise((r) => setTimeout(r, 15));
				const body = JSON.parse(init.body);
				uploadedRefs.push(body.reference);
				inFlight -= 1;
				return createJsonResponse(200, { ok: true, slug: body.reference.slug, hero_sha256: body.reference.hero_sha256 ?? null });
			}
			if (url === 'https://portal.test/api/sora-labs/sync/tournament') {
				uploadedTournament = JSON.parse(init.body).tournament;
				return createJsonResponse(200, { ok: true, id: tournament.run_id, golden_count: 1, champion_slug: 'new-site' });
			}
			if (url === 'https://portal.test/api/sora-labs/sync/votes') {
				const events = JSON.parse(init.body).events;
				voteChunks.push(events.length);
				return createJsonResponse(200, { ok: true, imported: events.length - 1, skipped: 1, total_votes: 450 });
			}
			throw new Error(`Unexpected URL: ${url}`);
		};

		const summary = await pushToPortal({
			portalUrl: 'https://portal.test/',
			token: 'npt_tok',
			referencesDir,
			votesDir,
			tournamentsDir,
			cacheDir,
			concurrency: 2,
			fetchImpl,
			compressFn,
		});

		assert.equal(summary.ok, true);
		assert.equal(summary.references_total, 5);
		assert.equal(summary.references_uploaded, 3);
		assert.equal(summary.references_skipped, 2);
		assert.equal(summary.tournament_synced, true);
		assert.equal(summary.votes_sent, 450);
		assert.equal(summary.votes_imported, 447);
		assert.equal(summary.votes_skipped, 3);
		assert.deepEqual(summary.errors, []);
		assert.ok(maxInFlight <= 2, `expected concurrency <= 2, got ${maxInFlight}`);

		const uploadedSlugs = uploadedRefs.map((r) => r.slug).sort();
		assert.deepEqual(uploadedSlugs, ['changed-site', 'new-site', 'no-hero-new']);

		const newSite = uploadedRefs.find((r) => r.slug === 'new-site');
		assert.equal(newSite.source_url, 'https://new-site.example.com');
		assert.equal(newSite.ground_hex, '#0a0a0c');
		assert.equal(newSite.metadata.custom_note, 'extra');
		assert.ok(newSite.brand_system);
		assert.ok(newSite.normalized_brand_system);
		assert.match(newSite.taste_card, /Clean dark layout/);
		assert.equal(newSite.hero_mime, 'image/webp');
		assert.equal(newSite.hero_sha256, sha256Hex(heroNew));
		assert.deepEqual(Buffer.from(newSite.hero_base64, 'base64'), heroNew);

		assert.deepEqual(uploadedTournament, tournament);
		assert.deepEqual(voteChunks, [200, 200, 50]);

		// Second run with updated manifest reuses cacheDir without re-running compressFn
		const callsBeforeSecond = compressCalls;
		const secondSummary = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			referencesDir,
			votesDir,
			tournamentsDir,
			cacheDir,
			concurrency: 2,
			compressFn,
			fetchImpl: async (url) => {
				if (url.endsWith('/manifest')) {
					return createJsonResponse(200, {
						references: {
							'unchanged-site': { hero_sha256: expectedUnchangedSha, updated_at: '2026-12-19T00:00:00Z' },
							'changed-site': { hero_sha256: sha256Hex(heroChanged), updated_at: '2026-12-19T00:00:00Z' },
							'new-site': { hero_sha256: sha256Hex(heroNew), updated_at: '2026-12-19T00:00:00Z' },
							'no-hero-existing': { hero_sha256: null, updated_at: '2026-12-19T00:00:00Z' },
							'no-hero-new': { hero_sha256: null, updated_at: '2026-12-19T00:00:00Z' },
						},
						tournament_id: tournament.run_id,
						vote_count: 450,
					});
				}
				if (url.endsWith('/tournament')) return createJsonResponse(200, { ok: true, id: tournament.run_id, golden_count: 1, champion_slug: 'new-site' });
				if (url.endsWith('/votes')) return createJsonResponse(200, { ok: true, imported: 0, skipped: 200, total_votes: 450 });
				throw new Error(`Should not upload unchanged ref: ${url}`);
			},
		});

		assert.equal(compressCalls, callsBeforeSecond);
		assert.equal(secondSummary.references_uploaded, 0);
		assert.equal(secondSummary.references_skipped, 5);
	});

	it('re-uploads matching references when force is true and records per-ref errors without aborting', async () => {
		const root = makeTempDir();
		const referencesDir = path.join(root, 'references');
		fs.mkdirSync(referencesDir, { recursive: true });
		writeReferenceFixture(referencesDir, 'alpha', { heroBytes: PNG_1X1 });
		writeReferenceFixture(referencesDir, 'beta', { heroBytes: PNG_1X1 });

		const sha = sha256Hex(PNG_1X1);
		const summary = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			referencesDir,
			force: true,
			compressFn: (p) => {
				const bytes = fs.readFileSync(p);
				return { bytes, mime: 'image/png', sha256: sha256Hex(bytes), compressed: false };
			},
			fetchImpl: async (url, init = {}) => {
				if (url.endsWith('/manifest')) {
					return createJsonResponse(200, {
						references: {
							alpha: { hero_sha256: sha, updated_at: '2026-12-19T00:00:00Z' },
							beta: { hero_sha256: sha, updated_at: '2026-12-19T00:00:00Z' },
						},
						tournament_id: null,
						vote_count: 0,
					});
				}
				const ref = JSON.parse(init.body).reference;
				if (ref.slug === 'alpha') {
					return createJsonResponse(500, { error: 'boom on alpha' });
				}
				return createJsonResponse(200, { ok: true, slug: ref.slug, hero_sha256: ref.hero_sha256 });
			},
		});

		assert.equal(summary.ok, false);
		assert.equal(summary.references_total, 2);
		assert.equal(summary.references_uploaded, 1);
		assert.equal(summary.references_skipped, 0);
		assert.equal(summary.errors.length, 1);
		assert.equal(summary.errors[0].slug, 'alpha');
	});

	it('propagates v2 real brand_name, schema_version, and spec_sha256 and re-uploads when brand-system.json changes with same hero', async () => {
		const root = makeTempDir();
		const referencesDir = path.join(root, 'references');
		fs.mkdirSync(referencesDir, { recursive: true });

		const heroBytes = Buffer.concat([PNG_1X1, Buffer.from('stable-hero')]);
		const heroSha = sha256Hex(heroBytes);

		const linearDir = path.join(referencesDir, 'linear-app');
		fs.mkdirSync(path.join(linearDir, 'crawl'), { recursive: true });
		fs.writeFileSync(path.join(linearDir, 'crawl', 'hero.png'), heroBytes);
		const linearSpec = {
			schema_version: 2,
			profile: { brand_name: 'Linear' },
			overview: { title: 'Linear — Plan and build products', brand_name: 'Linear Fallback', mode: 'dark', vertical: 'saas' },
			colours: { baseline: { ground: '#08090a', surface: '#121316', ink: '#f7f8f8', accent: '#5e6ad2' } },
			typography: { highlights: { display_font: 'Inter Display', body_font: 'Inter' } },
		};
		const linearSpecText = JSON.stringify(linearSpec);
		fs.writeFileSync(path.join(linearDir, 'brand-system.json'), linearSpecText);
		const linearSpecSha = sha256Hex(linearSpecText);

		const overviewDir = path.join(referencesDir, 'overview-brand');
		fs.mkdirSync(path.join(overviewDir, 'crawl'), { recursive: true });
		fs.writeFileSync(path.join(overviewDir, 'crawl', 'hero.png'), heroBytes);
		const overviewSpec = {
			schema_version: 2,
			overview: { brand_name: 'Raycast', title: 'Raycast Marketing', mode: 'dark', vertical: 'devtool' },
			colours: { baseline: { ground: '#07080a', surface: '#111216', ink: '#ffffff', accent: '#ff6363' } },
		};
		const overviewSpecText = JSON.stringify(overviewSpec);
		fs.writeFileSync(path.join(overviewDir, 'brand-system.json'), overviewSpecText);
		const overviewSpecSha = sha256Hex(overviewSpecText);

		const compressFn = (p) => {
			const bytes = fs.readFileSync(p);
			return { bytes, mime: 'image/webp', sha256: sha256Hex(bytes), compressed: true };
		};

		const uploadedInitial = [];
		const first = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			referencesDir,
			compressFn,
			fetchImpl: async (url, init = {}) => {
				if (url.endsWith('/manifest')) {
					return createJsonResponse(200, { references: {}, tournament_id: null, vote_count: 0 });
				}
				const ref = JSON.parse(init.body).reference;
				uploadedInitial.push(ref);
				return createJsonResponse(200, { ok: true, slug: ref.slug, hero_sha256: ref.hero_sha256 });
			},
		});

		assert.equal(first.references_uploaded, 2);
		const linearPayload = uploadedInitial.find((r) => r.slug === 'linear-app');
		assert.equal(linearPayload.name, 'Linear');
		assert.equal(linearPayload.title, 'Linear');
		assert.equal(linearPayload.schema_version, 2);
		assert.equal(linearPayload.spec_sha256, linearSpecSha);

		const overviewPayload = uploadedInitial.find((r) => r.slug === 'overview-brand');
		assert.equal(overviewPayload.name, 'Raycast');
		assert.equal(overviewPayload.title, 'Raycast');
		assert.equal(overviewPayload.schema_version, 2);
		assert.equal(overviewPayload.spec_sha256, overviewSpecSha);

		const second = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			referencesDir,
			compressFn,
			fetchImpl: async (url) => {
				if (url.endsWith('/manifest')) {
					return createJsonResponse(200, {
						references: {
							'linear-app': { hero_sha256: heroSha, spec_sha256: linearSpecSha },
							'overview-brand': { hero_sha256: heroSha, spec_sha256: overviewSpecSha },
						},
						tournament_id: null,
						vote_count: 0,
					});
				}
				throw new Error(`Unexpected upload: ${url}`);
			},
		});
		assert.equal(second.references_uploaded, 0);
		assert.equal(second.references_skipped, 2);

		const updatedLinearSpec = { ...linearSpec, profile: { brand_name: 'Linear Orbit' } };
		const updatedLinearSpecText = JSON.stringify(updatedLinearSpec);
		fs.writeFileSync(path.join(linearDir, 'brand-system.json'), updatedLinearSpecText);
		const updatedLinearSpecSha = sha256Hex(updatedLinearSpecText);

		const uploadedAfterSpecChange = [];
		const third = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			referencesDir,
			compressFn,
			fetchImpl: async (url, init = {}) => {
				if (url.endsWith('/manifest')) {
					return createJsonResponse(200, {
						references: {
							'linear-app': { hero_sha256: heroSha, spec_sha256: linearSpecSha },
							'overview-brand': { hero_sha256: heroSha, spec_sha256: overviewSpecSha },
						},
						tournament_id: null,
						vote_count: 0,
					});
				}
				const ref = JSON.parse(init.body).reference;
				uploadedAfterSpecChange.push(ref);
				return createJsonResponse(200, { ok: true, slug: ref.slug, hero_sha256: ref.hero_sha256 });
			},
		});

		assert.equal(third.references_uploaded, 1);
		assert.equal(third.references_skipped, 1);
		assert.equal(uploadedAfterSpecChange[0].slug, 'linear-app');
		assert.equal(uploadedAfterSpecChange[0].name, 'Linear Orbit');
		assert.equal(uploadedAfterSpecChange[0].spec_sha256, updatedLinearSpecSha);
	});
});

describe('pullFromPortal', () => {
	it('deduplicates votes against local JSONL files and writes portal-leaderboard.json', async () => {
		const root = makeTempDir();
		const votesDir = path.join(root, 'votes');
		const outDir = path.join(root, 'out');
		fs.mkdirSync(votesDir, { recursive: true });

		const existing = recordVote(votesDir, {
			expert_id: 'alice',
			expert_role: 'designer',
			mode: 'single_swipe',
			subject_type: 'reference',
			candidate_id: 'ref:linear',
			verdict: 'approve',
		});

		const pulledVoteA = {
			event_id: 'evt_remote_a',
			timestamp: '2026-12-19T07:00:00.000Z',
			expert_id: 'bob',
			expert_role: 'designer',
			mode: 'single_swipe',
			subject_type: 'reference',
			candidate_id: 'ref:stripe',
			verdict: 'approve',
			reason_tags: [],
			comment: 'crisp',
		};

		const pullPayload = {
			ok: true,
			pulled_at: '2026-12-19T08:15:00.000Z',
			votes: [existing, pulledVoteA, pulledVoteA],
			human_rankings: [{ id: 'ref:stripe', mu: 1580 }],
			ai_rankings: [{ id: 'ref:linear', mu: 1540 }],
			coach_digest: [{ tag: 'crowded_hero', count: 2 }],
			tournament: { run_id: 't1', champion_slug: 'stripe' },
		};

		const res = await pullFromPortal({
			portalUrl: 'https://portal.test/',
			token: 'npt_tok',
			votesDir,
			outDir,
			fetchImpl: async (url, init) => {
				assert.equal(url, 'https://portal.test/api/sora-labs/sync/pull');
				assert.equal(init.headers.Authorization, 'Bearer npt_tok');
				return createJsonResponse(200, pullPayload);
			},
		});

		assert.equal(res.ok, true);
		assert.equal(res.pulled_at, '2026-12-19T08:15:00.000Z');
		assert.equal(res.votes_pulled, 3);
		assert.equal(res.votes_added, 1);
		assert.equal(res.votes_skipped, 2);
		assert.equal(res.leaderboard_path, path.join(outDir, 'portal-leaderboard.json'));

		const allVotes = loadAllVotes(votesDir);
		assert.equal(allVotes.length, 2);
		assert.ok(allVotes.some((v) => v.event_id === 'evt_remote_a'));

		const teamFile = path.join(votesDir, 'portal-team.votes.jsonl');
		assert.equal(fs.existsSync(teamFile), true);
		const teamLines = fs.readFileSync(teamFile, 'utf8').trim().split('\n');
		assert.equal(teamLines.length, 1);

		const leaderboard = JSON.parse(fs.readFileSync(res.leaderboard_path, 'utf8'));
		assert.deepEqual(leaderboard, {
			pulled_at: '2026-12-19T08:15:00.000Z',
			human_rankings: pullPayload.human_rankings,
			ai_rankings: pullPayload.ai_rankings,
			coach_digest: pullPayload.coach_digest,
			tournament: pullPayload.tournament,
		});
	});
});

describe('CLI login and sync subcommands', () => {
	it('runs login, sync push, and sync pull end-to-end against a mock Portal server', async () => {
		const root = makeTempDir();
		const referencesDir = path.join(root, '.sora-lab', 'references');
		const votesDir = path.join(root, '.sora-lab', 'votes');
		const tournamentsDir = path.join(root, '.sora-lab', 'tournaments');
		fs.mkdirSync(votesDir, { recursive: true });
		fs.mkdirSync(tournamentsDir, { recursive: true });
		writeReferenceFixture(referencesDir, 'demo-site', { heroBytes: PNG_1X1 });
		fs.writeFileSync(path.join(tournamentsDir, 'latest.json'), JSON.stringify({ run_id: 't-cli', champion: { slug: 'demo-site' } }));
		recordVote(votesDir, {
			expert_id: 'cli-user',
			expert_role: 'designer',
			mode: 'single_swipe',
			subject_type: 'reference',
			candidate_id: 'ref:demo-site',
			verdict: 'approve',
		});

		const storedRefs = new Map();
		const server = http.createServer(async (req, res) => {
			const chunks = [];
			for await (const chunk of req) chunks.push(chunk);
			const rawBody = Buffer.concat(chunks).toString('utf8');
			const body = rawBody ? JSON.parse(rawBody) : {};

			res.setHeader('content-type', 'application/json');
			if (req.method === 'POST' && req.url === '/api/sora-labs/auth/login') {
				res.writeHead(200);
				res.end(JSON.stringify({
					ok: true,
					token: 'npt_cli_session',
					token_id: 'tok_cli',
					user: { id: 'u_cli', email: body.email, name: 'CLI User', role: 'admin', memberId: 'm_cli' },
				}));
				return;
			}
			if (req.headers.authorization !== 'Bearer npt_cli_session') {
				res.writeHead(401);
				res.end(JSON.stringify({ error: 'unauthorized' }));
				return;
			}
			if (req.method === 'GET' && req.url === '/api/sora-labs/sync/manifest') {
				res.writeHead(200);
				res.end(JSON.stringify({
					references: Object.fromEntries([...storedRefs.entries()]),
					tournament_id: null,
					vote_count: 0,
				}));
				return;
			}
			if (req.method === 'POST' && req.url === '/api/sora-labs/sync/references') {
				storedRefs.set(body.reference.slug, { hero_sha256: body.reference.hero_sha256 ?? null, updated_at: '2026-12-19T08:00:00Z' });
				res.writeHead(200);
				res.end(JSON.stringify({ ok: true, slug: body.reference.slug, hero_sha256: body.reference.hero_sha256 ?? null }));
				return;
			}
			if (req.method === 'POST' && req.url === '/api/sora-labs/sync/tournament') {
				res.writeHead(200);
				res.end(JSON.stringify({ ok: true, id: body.tournament.run_id, golden_count: 0, champion_slug: 'demo-site' }));
				return;
			}
			if (req.method === 'POST' && req.url === '/api/sora-labs/sync/votes') {
				res.writeHead(200);
				res.end(JSON.stringify({ ok: true, imported: body.events.length, skipped: 0, total_votes: body.events.length }));
				return;
			}
			if (req.method === 'GET' && req.url === '/api/sora-labs/sync/pull') {
				res.writeHead(200);
				res.end(JSON.stringify({
					ok: true,
					pulled_at: '2026-12-19T08:20:00.000Z',
					votes: [{
						event_id: 'evt_pulled_cli',
						timestamp: '2026-12-19T08:19:00.000Z',
						expert_id: 'teammate',
						expert_role: 'designer',
						mode: 'single_swipe',
						subject_type: 'reference',
						candidate_id: 'ref:demo-site',
						verdict: 'approve',
						reason_tags: [],
						comment: '',
					}],
					human_rankings: [],
					ai_rankings: [],
					coach_digest: [],
					tournament: null,
				}));
				return;
			}
			res.writeHead(404);
			res.end(JSON.stringify({ error: 'not found' }));
		});

		await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
		const { port } = server.address();
		const portalUrl = `http://127.0.0.1:${port}`;

		try {
			const { stdout: loginOut } = await execFileAsync(
				process.execPath,
				[CLI_PATH, 'login', '--url', portalUrl, '--email', 'cli@nomi.test', '--root', root, '--json'],
				{ encoding: 'utf8', env: { ...process.env, NOMI_PORTAL_PASSWORD: 'env-password' } },
			);
			const loginJson = JSON.parse(loginOut);
			assert.equal(loginJson.ok, true);
			assert.equal(loginJson.user.email, 'cli@nomi.test');

			const { stdout: pushOut } = await execFileAsync(
				process.execPath,
				[CLI_PATH, 'sync', 'push', '--root', root, '--concurrency', '2', '--json'],
				{ encoding: 'utf8' },
			);
			const pushJson = JSON.parse(pushOut);
			assert.equal(pushJson.ok, true);
			assert.equal(pushJson.references_uploaded, 1);
			assert.equal(pushJson.tournament_synced, true);
			assert.equal(pushJson.votes_sent, 1);

			const { stdout: pullOut } = await execFileAsync(
				process.execPath,
				[CLI_PATH, 'sync', 'pull', '--root', root, '--json'],
				{ encoding: 'utf8' },
			);
			const pullJson = JSON.parse(pullOut);
			assert.equal(pullJson.ok, true);
			assert.equal(pullJson.votes_added, 1);
			assert.equal(fs.existsSync(path.join(root, '.sora-lab', 'portal-leaderboard.json')), true);

			const { stdout: helpOut } = await execFileAsync(process.execPath, [CLI_PATH], { encoding: 'utf8' });
			assert.match(helpOut, /login/);
			assert.match(helpOut, /sync push/);
			assert.match(helpOut, /sync pull/);

			await assert.rejects(() =>
				execFileAsync(
					process.execPath,
					[CLI_PATH, 'sync', 'push', '--root', makeTempDir()],
					{ encoding: 'utf8', env: { ...process.env, NOMI_PORTAL_URL: '', NOMI_PORTAL_TOKEN: '' } },
				),
			);
		} finally {
			await new Promise((resolve) => server.close(resolve));
		}
	});
});

describe('Sora lessons', () => {
	const lesson = { id: 'l-1', summary: 'Line up prices with tabular numerals.', vertical: 'fnb', modality: 'design', lesson_kind: 'visual_qa_fix' };
	const pullWith = (lessonsFile, answer) =>
		pullFromPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			outDir: makeTempDir(),
			lessonsFile,
			fetchImpl: async () => createJsonResponse(200, { ok: true, votes: [], ...answer }),
		});

	it('writes the approved lessons to the file the backend ships', async () => {
		const file = path.join(makeTempDir(), 'approved_lessons.json');
		const result = await pullWith(file, { approved_lessons: [lesson] });
		assert.equal(result.lessons_approved, 1);
		assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), { lessons: [lesson] });
	});

	it('leaves the file alone when Portal is too old to answer', async () => {
		const file = path.join(makeTempDir(), 'approved_lessons.json');
		fs.writeFileSync(file, JSON.stringify({ lessons: [lesson] }));
		const result = await pullWith(file, {});
		assert.equal(result.lessons_approved, null);
		assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), { lessons: [lesson] });
	});

	it('proposes the lab’s lessons to the team', async () => {
		const file = path.join(makeTempDir(), 'lessons.json');
		fs.writeFileSync(file, JSON.stringify({ version: 1, lessons: [{ ...lesson, generation: 'gen-4', created_at: '2026-12-22T00:00:00Z' }] }));
		const sent = [];
		const result = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			lessonsFile: file,
			fetchImpl: async (url, init) => {
				if (url.endsWith('/api/sora-labs/lessons')) {
					sent.push(JSON.parse(init.body));
					return createJsonResponse(200, { added: 1, known: 0, refused: [] });
				}
				return createJsonResponse(200, { references: {} });
			},
		});
		assert.equal(result.ok, true);
		assert.equal(result.lessons_proposed, 1);
		const { id, ...proposal } = lesson;
		assert.deepEqual(sent, [{ lessons: [{ ...proposal, origin: 'gen-4' }] }]);
	});

	it('sends a long list in parts Portal accepts', async () => {
		const file = path.join(makeTempDir(), 'lessons.json');
		fs.writeFileSync(file, JSON.stringify({ lessons: Array.from({ length: 201 }, (_, n) => ({ ...lesson, summary: `Rule ${n}` })) }));
		const sizes = [];
		const result = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			lessonsFile: file,
			fetchImpl: async (url, init) => {
				if (!url.endsWith('/lessons')) return createJsonResponse(200, { references: {} });
				const { length } = JSON.parse(init.body).lessons;
				sizes.push(length);
				return createJsonResponse(200, { added: length, known: 0, refused: [] });
			},
		});
		assert.deepEqual(sizes, [200, 1]);
		assert.equal(result.lessons_proposed, 201);
	});

	it('says so when the lab’s lessons can’t be read', async () => {
		const file = path.join(makeTempDir(), 'lessons.json');
		fs.writeFileSync(file, '{ broken');
		const result = await pushToPortal({ portalUrl: 'https://portal.test', token: 'npt_tok', lessonsFile: file, fetchImpl: async () => createJsonResponse(200, { references: {} }) });
		assert.equal(result.ok, false);
		assert.equal(result.errors[0].stage, 'lessons');
	});

	it('says which lessons Portal refused', async () => {
		const file = path.join(makeTempDir(), 'lessons.json');
		fs.writeFileSync(file, JSON.stringify({ version: 1, lessons: [lesson] }));
		const result = await pushToPortal({
			portalUrl: 'https://portal.test',
			token: 'npt_tok',
			lessonsFile: file,
			fetchImpl: async (url) =>
				createJsonResponse(200, url.endsWith('/lessons') ? { added: 0, known: 0, refused: [{ summary: 'x', problem: 'Leave out links.' }] } : { references: {} }),
		});
		assert.equal(result.ok, false);
		assert.deepEqual(result.errors, [{ stage: 'lessons', error: 'x: Leave out links.' }]);
	});
});
