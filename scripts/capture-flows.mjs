#!/usr/bin/env node
import { createServer, request as httpRequest } from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildStarterFlow } from './new-user-story.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, '..');
const frontendDir = join(repoRoot, 'frontend-new');
const flowsDir = join(repoRoot, 'docs', 'ux', 'flows');
const capturesRoot = join(flowsDir, 'captures');

const require = createRequire(join(frontendDir, 'package.json'));
const { chromium } = require('@playwright/test');

const SESSION_ID = '11111111-1111-4111-8111-111111111111';
const GROUP_SESSION_ID = '11111111-1111-4111-8111-111111111112';
const MSG_USER = '22222222-2222-4222-8222-222222222222';
const MSG_REPLY = '33333333-3333-4333-8333-333333333333';
const SHARE_ID = '44444444-4444-4444-8444-444444444444';
const FILE_ID = '55555555-5555-4555-8555-555555555555';

const API_PORT = 4391;
const WEB_PORT = 4392;
const STUB_PORT = 4393;
const WEB_ORIGIN = `http://127.0.0.1:${WEB_PORT}`;
const BUILD_WEB_PROJECT_ID = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const BUILD_WEB_SESSION_ID = 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb';
const BUILD_DECK_PROJECT_ID = 'cccccccc-cccc-4ccc-8ccc-cccccccccccc';
const BUILD_VIDEO_PROJECT_ID = 'eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee';

function startBuildStubApi() {
	const proc = spawn('node', ['e2e/stub-api.mjs'], {
		cwd: frontendDir,
		env: { ...process.env, STUB_API_PORT: String(STUB_PORT) },
		stdio: ['ignore', 'pipe', 'pipe'],
	});
	return new Promise((resolveProc, rejectProc) => {
		const timer = setTimeout(() => rejectProc(new Error('stub-api.mjs startup timeout')), 15000);
		proc.stdout.on('data', (d) => {
			if (String(d).includes('stub API')) {
				clearTimeout(timer);
				resolveProc(proc);
			}
		});
		proc.stderr.on('data', (d) => process.stderr.write(d));
	});
}

function proxyToStub(req, res) {
	const headers = {
		...req.headers,
		host: `127.0.0.1:${STUB_PORT}`,
		authorization: 'Bearer e2e-token',
	};
	const upstream = httpRequest(
		{
			hostname: '127.0.0.1',
			port: STUB_PORT,
			path: req.url,
			method: req.method,
			headers,
		},
		(upRes) => {
			res.writeHead(upRes.statusCode ?? 502, upRes.headers);
			upRes.pipe(res, { end: true });
		},
	);
	upstream.on('error', () => {
		if (!res.headersSent) res.writeHead(502);
		res.end();
	});
	req.pipe(upstream, { end: true });
}

function shouldProxyToBuildStub(path) {
	if (path.startsWith('/api/projects')) return true;
	if (path.startsWith('/api/design')) return true;
	if (path.startsWith('/api/github')) return true;
	if (path.startsWith('/api/orgs') || path.startsWith('/api/organizations')) return true;
	if (
		path.startsWith(`/api/sessions/${BUILD_WEB_SESSION_ID}`) ||
		path.startsWith('/api/sessions/dddddddd-dddd-4ddd-8ddd-dddddddddddd') ||
		path.startsWith('/api/sessions/ffffffff-ffff-4fff-8fff-ffffffffffff')
	) {
		return true;
	}
	return false;
}

const state = {
	theme: 'dark',
	onboardingNeeded: false,
	challengeExpired: false,
	deployDown: false,
	publishFailed: false,
	showcase: 'shown',
};

const fromStub = async (req) => (await fetch(`http://127.0.0.1:${STUB_PORT}${req.url}`, { headers: { authorization: 'Bearer e2e-token' } })).json();

const failedPublishMessages = [
	{ sender: 'user', content: 'Publish it, please.', created_at: '2026-12-18T09:55:00Z' },
	{
		sender: 'assistant',
		content: 'Publishing to production failed while starting the new version.',
		created_at: '2026-12-18T09:59:36Z',
		agent_display_name: 'Nomi',
		content_blocks: [{ kind: 'project_event', event: 'deploy', ok: false, environment: 'production', text: 'production · failed' }],
	},
	{ sender: 'user', content: 'Meanwhile, make the order button bigger on phones.', created_at: '2026-12-18T10:04:00Z' },
	{ sender: 'assistant', content: 'Done. The order button is now as wide as the screen on phones.', created_at: '2026-12-18T10:05:00Z', agent_display_name: 'Koda' },
].map((message, index) => ({ id: `msg-failed-${index + 1}`, content_blocks: null, my_feedback: null, agent_display_name: null, memory_count: 0, ...message }));

const withFailedPublish = (overview) => ({
	...overview,
	publishes: [
		{
			...overview.publishes[0],
			id: 'pub-4',
			version: 4,
			status: 'failed',
			url: null,
			is_live: false,
			can_roll_back: false,
			created_at: '2026-12-18T09:56:00Z',
			finished_at: '2026-12-18T09:59:35Z',
			failure: { step: 'cloud_run_deploy', phase: 'deploy', message: "The new version didn't start. Check that the app starts without errors, then publish again.", tail: [], runtime_logs: [] },
		},
		...overview.publishes,
	],
});

function startMockApi() {
	const server = createServer((req, res) => {
		const url = new URL(req.url || '/', 'http://127.0.0.1');
		const path = url.pathname;
		const json = (data, status = 200) => {
			res.writeHead(status, { 'content-type': 'application/json' });
			res.end(JSON.stringify(data));
		};
		const readBody = () =>
			new Promise((resolveBody) => {
				let buf = '';
				req.on('data', (c) => (buf += c));
				req.on('end', () => {
					try {
						resolveBody(JSON.parse(buf || '{}'));
					} catch {
						resolveBody({});
					}
				});
			});

		if (path === '/health') return res.writeHead(200).end('ok');
		if (state.deployDown && path === `/api/projects/${BUILD_WEB_PROJECT_ID}/deploy`) return json({}, 503);
		if (state.publishFailed && req.method === 'GET' && path === `/api/projects/${BUILD_WEB_PROJECT_ID}/deploy`) return void fromStub(req).then((overview) => json(withFailedPublish(overview)));
		if (state.publishFailed && req.method === 'GET' && path === `/api/sessions/${BUILD_WEB_SESSION_ID}/messages`) return json({ messages: failedPublishMessages, has_more: false });
		if (shouldProxyToBuildStub(path)) return proxyToStub(req, res);
		if (path === '/api/maintenance') return json({ enabled: false, message: null, until: null });
		if (path === '/api/waitlist/status') return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' });
		if (path === '/api/auth/providers') return json({ google: true, password: true });
		if (path === '/api/me/access') return json({ playground: false, blocked: false });
		if (path === '/api/release-notes/unread') return json({ notes: [] });
		if (path === '/api/devices' && req.method === 'POST') return res.writeHead(204).end();

		if (path === '/api/auth/challenge/chg-demo') {
			if (state.challengeExpired) return json({ error: 'expired' }, 410);
			return json({
				challenge_id: 'chg-demo',
				purpose: 'register',
				email: 'budi@warungkopi.id',
				expires_in: 840,
				resend_in: 42,
				sends_left: 3,
			});
		}
		if (path === '/api/auth/verify' && req.method === 'POST') {
			return json({ error: 'wrong_code', attempts_left: 2 }, 400);
		}
		if (path === '/api/auth/login' && req.method === 'POST') {
			return json({ error: 'invalid_credentials' }, 401);
		}
		if (path === '/api/auth/reset/demo-reset-token') {
			return json({ valid: true });
		}
		if (path === '/api/invites/demo-warung') {
			return json({
				org_id: 'org-2',
				org_name: 'Warung Kopi Team',
				inviter: 'Siti Rahma',
				role: 'member',
				state: 'open',
				email: 'budi@warungkopi.id',
				project: {
					id: 'p1',
					name: 'Warung Kopi POS',
					description: 'Kasir QRIS & laporan harian Warung Kopi Bu Siti',
					role: 'build',
				},
				expires_at: new Date(Date.now() + 5 * 86_400_000).toISOString(),
			});
		}

		if (path === '/api/onboarding' || path === '/api/onboarding/status') {
			return json({
				needed: state.onboardingNeeded,
				step: 5,
				answers: {
					role: 'business_owner',
					business_type: 'food_beverage',
					team_size: '1_5',
					heard_from: 'friend',
				},
			});
		}
		if (path === '/api/legal/status') {
			return json({
				outdated: false,
				pending: [],
				documents: [
					{ document: 'terms', current: { version: '2026-01', title: 'Terms of Service' } },
					{ document: 'privacy', current: { version: '2026-01', title: 'Privacy Policy' } },
				],
			});
		}
		if (path === '/api/plans') {
			return json({
				current_plan_id: 'plan-free',
				checkout_available: true,
				plans: [
					{
						id: 'plan-free',
						slug: 'free',
						name: 'Free',
						price_label: 'Rp 0',
						price_idr: 0,
						promo_label: null,
						promo_price_label: null,
						promo_price_idr: null,
						is_active: true,
						is_default: true,
						sort_order: 1,
						features: ['Chat with Nomi & core crew', '2 starter apps per month', 'Shared community links'],
					},
					{
						id: 'plan-starter',
						slug: 'starter',
						name: 'Starter',
						price_label: 'Rp 149.000 / bln',
						price_idr: 149000,
						promo_label: 'Launch offer',
						promo_price_label: 'Rp 99.000 / bln',
						promo_price_idr: 99000,
						is_active: true,
						is_default: false,
						sort_order: 2,
						features: ['Unlimited crew chats & persistent memory', 'Custom crew members', '20 app builds per month', 'Custom domains & Postgres'],
					},
					{
						id: 'plan-pro',
						slug: 'pro',
						name: 'Pro',
						price_label: 'Rp 349.000 / bln',
						price_idr: 349000,
						promo_label: null,
						promo_price_label: null,
						promo_price_idr: null,
						is_active: true,
						is_default: false,
						sort_order: 3,
						features: ['Team workspaces up to 10 members', 'Priority build queue & Sora studio', 'Higher monthly token pool'],
					},
				],
			});
		}
		if (path === '/api/me/plan') {
			return json({ plan: { name: 'Free' }, builds: { left: 2 } });
		}
		if (path === '/api/billing/terms') {
			return json([{ months: 12, discount_percent: 20, is_active: true }]);
		}

		if (path === '/api/profile') {
			return json({ display_name: 'Budi Santoso', username: 'budi', email: 'budi@warungkopi.id', avatar_url: null });
		}
		if (path === '/api/preferences') {
			return json({
				theme: state.theme,
				timezone: 'Asia/Jakarta',
				language: 'en',
				has_stored_timezone: true,
				enter_sends: true,
				default_agent: null,
				show_reply_tokens: true,
			});
		}
		if (path === '/api/agents') {
			return json({
				agents: [
					{ agent_type: 'chitchat', name: 'Nomi', role: 'Talks with you and routes work', is_dynamic: false, state: 'idle', status: '' },
					{ agent_type: 'money', name: 'Dana', role: 'Transactions, budgets, subscriptions', is_dynamic: false, state: 'idle', status: '' },
					{ agent_type: 'coding', name: 'Koda', role: 'Builds apps and fixes code', is_dynamic: false, state: 'idle', status: '' },
					{ agent_type: 'design', name: 'Sora', role: 'Design direction and UI', is_dynamic: false, state: 'idle', status: '' },
					{ agent_type: 'files', name: 'Maya', role: 'Reads PDFs, sheets and makes files', is_dynamic: false, state: 'idle', status: '' },
					{ agent_type: 'dyn_kasir', name: 'Kasir Helper', role: 'Daily Warung Kopi reports', is_dynamic: true, shape: 'flower5', tone: 'citrus', is_own: true, enabled: true, state: 'idle', status: '' },
				],
			});
		}
		if (path === '/api/usage/brief') {
			return json({ plan: { id: 'starter', name: 'Starter', monthly_tokens: 1_000_000, custom_quota: false }, month: '2026-12', tokens_used: 180_000, can_upgrade: true });
		}
		if (path === '/api/notifications/unread') return json({ unread: 2, latest: null });
		if (path.startsWith('/api/routines')) return json({ error: 'unavailable' }, 503);
		if (path === '/api/orgs') {
			return json({
				orgs: [
					{ id: 'org-1', name: 'Personal', role: 'owner', members: 1, projects: 2 },
					{ id: 'org-2', name: 'Warung Kopi Team', role: 'owner', members: 3, projects: 4 },
				],
				project_org_id: 'org-1',
			});
		}
		if (path === '/api/projects') {
			return json({
				org_id: 'org-1',
				projects: [
					{ id: 'p1', session_id: 's-proj-1', name: 'Warung Kopi POS', kind: 'web', description: 'Daily QRIS cashier & profit tracker', status: 'ready', created_at: '2026-12-10T08:00:00Z', updated_at: '2026-12-16T08:00:00Z', created_by: 'Budi', open_issues: 0 },
				],
			});
		}
		if (path === '/api/showcase') {
			if (state.showcase === 'failed') return json({ error: 'unavailable' }, 503);
			if (state.showcase === 'nobody') return json([]);
			return json([
				{ id: 'sc-1', name: 'Warung Kopi Kasir', blurb: 'QRIS POS & daily profit report for small coffee shops', url: 'https://warungkopi.apps.nomi.build', stack: 'SvelteKit', team: 'Bu Siti', category: 'Food & Beverage', thumbnail: '/redesign/thumb-kopi-pos.jpg', remixable: true, showcased_at: '2026-12-14T08:00:00Z' },
				{ id: 'sc-2', name: 'Invoice Studio ID', blurb: 'Client invoices with automatic IDR totals and PDF export', url: 'https://invoice.apps.nomi.build', stack: 'SvelteKit', team: 'Budi Santoso', category: 'Business', thumbnail: '/redesign/thumb-kasir-invoice.jpg', remixable: true, showcased_at: '2026-12-12T08:00:00Z' },
				{ id: 'sc-3', name: 'Antrean Klinik Sehat', blurb: 'Walk-in queue board and WhatsApp appointment reminders', url: 'https://klinik.apps.nomi.build', stack: 'SvelteKit', team: 'Klinik Sehat', category: 'Business', thumbnail: null, remixable: false, showcased_at: '2026-12-10T08:00:00Z' },
			]);
		}
		if (path === '/api/sessions') {
			return json({
				sessions: [
					{
						id: SESSION_ID,
						title: 'Laporan Oktober Warung Kopi',
						last_message: { content: 'Total pemasukan Oktober Rp 12.450.000 dengan margin 34%.', created_at: '2026-12-17T01:00:00Z', agent_type: 'money' },
						updated_at: '2026-12-17T01:00:00Z',
						project_id: null,
						pinned: true,
						in_project_id: null,
						agents: ['money'],
					},
					{
						id: GROUP_SESSION_ID,
						title: 'Dana & Koda · Kasir sync',
						last_message: { content: 'Koda siap sambungkan ringkasan Dana ke dashboard POS.', created_at: '2026-12-16T22:00:00Z', agent_type: 'coding' },
						updated_at: '2026-12-16T22:00:00Z',
						project_id: null,
						pinned: false,
						in_project_id: null,
						agents: ['money', 'coding'],
					},
				],
			});
		}
		if (path === '/api/llm/model-options') {
			return json({
				current: { key: 'admin:gemini-flash', label: 'Gemini 2.5 Flash', model_id: 'gemini-2.5-flash', provider_id: 'google', provider_label: 'Nomi credits', has_logo: false, chat_only: false },
				groups: [
					{
						id: 'nomi',
						source: 'nomi',
						provider_id: 'google',
						has_logo: false,
						label: 'Nomi credits',
						connection_id: null,
						error: null,
						models: [
							{ key: 'admin:gemini-flash', label: 'Gemini 2.5 Flash', model_id: 'gemini-2.5-flash', free: true, enabled: true, capabilities: ['vision'], context: 1000000 },
							{ key: 'admin:claude-sonnet', label: 'Claude Sonnet 4', model_id: 'claude-sonnet-4', free: false, enabled: true, capabilities: ['vision'], context: 200000 },
							{ key: 'admin:deepseek-r1', label: 'DeepSeek R1', model_id: 'deepseek-r1', free: false, enabled: true, capabilities: [], context: 128000 },
						],
					},
				],
			});
		}
		if (path === `/api/sessions/${SESSION_ID}/messages`) {
			return json({
				has_more: false,
				messages: [
					{
						id: MSG_USER,
						sender: 'user',
						content: 'Tolong cek laporan Oktober ini ya @Dana\n\n<attachment id="55555555-5555-4555-8555-555555555555" name="laporan-oktober.pdf" kind="pdf" mime="application/pdf" size="245760"/>',
						content_blocks: null,
						created_at: '2026-12-17T00:58:00Z',
						my_feedback: null,
						agent_display_name: null,
						memory_count: 0,
					},
					{
						id: MSG_REPLY,
						sender: 'assistant',
						content: 'Sudah dicek! Total pemasukan **Warung Kopi Bu Siti** di bulan Oktober adalah **Rp 12.450.000** dengan margin bersih **34%**.\n\n- Penjualan kopi & minuman: Rp 8.200.000\n- Snack & kue harian: Rp 4.250.000\n- Pengeluaran bahan baku: Rp 4.180.000\n\nSaya juga siapkan ringkasan CSV agar mudah diimpor ke kasir.',
						content_blocks: null,
						created_at: '2026-12-17T01:00:00Z',
						my_feedback: null,
						agent_display_name: 'Dana',
						memory_count: 2,
					},
				],
			});
		}
		if (path === `/api/sessions/${GROUP_SESSION_ID}/messages`) {
			return json({
				has_more: false,
				messages: [
					{
						id: '22222222-2222-4222-8222-222222222223',
						sender: 'user',
						content: '@Dana @Koda tolong sambungkan rekap pemasukan harian ke halaman kasir Warung Kopi ya',
						content_blocks: null,
						created_at: '2026-12-16T21:55:00Z',
						my_feedback: null,
						agent_display_name: null,
						memory_count: 0,
					},
					{
						id: '33333333-3333-4333-8333-333333333334',
						sender: 'assistant',
						content: 'Kategori pemasukan sudah saya rapikan jadi 3 pos utama: **Kopi**, **Snack**, dan **QRIS**. Total hari ini **Rp 485.000**.',
						content_blocks: null,
						created_at: '2026-12-16T21:57:00Z',
						my_feedback: null,
						agent_display_name: 'Dana',
						memory_count: 1,
					},
					{
						id: '33333333-3333-4333-8333-333333333335',
						sender: 'assistant',
						content: 'Siap! Saya sudah baca struktur data dari Dana dan menyiapkan kartu ringkasan harian di **Warung Kopi POS** lengkap dengan ekspor CSV.',
						content_blocks: null,
						created_at: '2026-12-16T22:00:00Z',
						my_feedback: null,
						agent_display_name: 'Koda',
						memory_count: 0,
					},
				],
			});
		}
		if (path.endsWith('/thinking')) return json({ level: 'medium' });
		if (path.endsWith('/model')) return json({ model: { key: 'admin:gemini-flash', label: 'Gemini 2.5 Flash', model_id: 'gemini-2.5-flash', provider_id: 'google', provider_label: 'Nomi credits', has_logo: false, chat_only: false } });
		if (path.endsWith('/agent-status')) return json(null);
		if (path === '/api/gen-ui-sources') return json({ selected_id: null, sources: [] });
		if (path === `/api/sessions/${SESSION_ID}/shares` && req.method === 'POST') {
			return readBody().then((body) => {
				json({
					id: SHARE_ID,
					token: 'qa-share-token',
					scope: body.scope || 'chat',
					message_id: null,
					mask: body.mask ?? true,
					anyone: true,
					files_open: body.mask ? false : Boolean(body.files_open),
					expires_at: new Date(Date.now() + 7 * 86_400_000).toISOString(),
					preview: 'Ringkasan pengeluaran Warung Kopi Bu Siti bulan Oktober: total Rp •••.',
					preview_by: 'Dana',
					chat_messages: 2,
				}, 201);
			});
		}
		if (path === '/api/shared/qa-share-token') {
			return json({
				title: 'Laporan Oktober Warung Kopi',
				scope: 'chat',
				masked: false,
				expires_at: new Date(Date.now() + 7 * 86_400_000).toISOString(),
				files_open: true,
				shared_by: 'Budi Santoso',
				shared_at: '2026-12-17T01:00:00Z',
				own: true,
				share_id: SHARE_ID,
				session_id: SESSION_ID,
				views: 4,
				files: [
					{
						message_index: 0,
						name: 'laporan-oktober.pdf',
						kind: 'pdf',
						size: 245760,
						pages: 6,
						made_by_crew: false,
						url: `/api/shared/qa-share-token/files/${FILE_ID}`,
					},
					{
						message_index: 1,
						name: 'ringkasan-oktober.csv',
						kind: 'spreadsheet',
						size: 4096,
						pages: null,
						made_by_crew: true,
						url: '/api/shared/qa-share-token/files/66666666-6666-4666-8666-666666666666',
					},
				],
				messages: [
					{
						sender: 'user',
						agent_display_name: null,
						content: 'Tolong cek laporan Oktober ini ya @Dana\n\n<attachment id="55555555-5555-4555-8555-555555555555" name="laporan-oktober.pdf" kind="pdf" mime="application/pdf" size="245760"/>',
						created_at: '2026-12-17T00:58:00Z',
					},
					{
						sender: 'assistant',
						agent_display_name: 'Dana',
						content: 'Sudah dicek! Total pemasukan **Warung Kopi Bu Siti** di bulan Oktober adalah **Rp 12.450.000** dengan margin bersih **34%**.',
						created_at: '2026-12-17T01:00:00Z',
					},
				],
			});
		}
		if (path === '/api/home') {
			return json({ since: '2026-12-16T00:00:00Z', timezone: 'Asia/Jakarta', while_you_were_out: [], today: [], plans: [], while_you_were_out_total: 0, today_total: 0, plans_total: 0 });
		}
		return proxyToStub(req, res);
	});
	return new Promise((resolveServer) => server.listen(API_PORT, '127.0.0.1', () => resolveServer(server)));
}

function startWebServer() {
	const proc = spawn('node', ['server.js'], {
		cwd: frontendDir,
		env: { ...process.env, PORT: String(WEB_PORT), HOST: '127.0.0.1', API_URL: `http://127.0.0.1:${API_PORT}`, ORIGIN: WEB_ORIGIN },
		stdio: ['ignore', 'pipe', 'pipe'],
	});
	return new Promise((resolveProc, rejectProc) => {
		const timer = setTimeout(() => rejectProc(new Error('frontend-new/server.js startup timeout')), 15000);
		proc.stdout.on('data', (d) => {
			if (String(d).includes('listening')) {
				clearTimeout(timer);
				resolveProc(proc);
			}
		});
		proc.stderr.on('data', (d) => process.stderr.write(d));
	});
}

async function captureInspectElements(page, viewportW, viewportH) {
	return page.evaluate(({ vw, vh }) => {
		const TOKENS = [
			'--nv-bg',
			'--nv-rail',
			'--nv-surface',
			'--nv-surface-2',
			'--nv-elevated',
			'--nv-surface-hover',
			'--nv-border',
			'--nv-border-strong',
			'--nv-text',
			'--nv-text-2',
			'--nv-text-3',
			'--nv-accent',
			'--nv-accent-ink',
			'--nv-accent-soft',
			'--nv-accent-text',
			'--nv-danger',
			'--nv-danger-soft',
			'--nv-warn',
			'--nv-info',
			'--nv-violet',
		];

		const root = document.querySelector('[data-nv-root]') || document.documentElement;
		const probe = document.createElement('span');
		probe.style.position = 'fixed';
		probe.style.pointerEvents = 'none';
		probe.style.opacity = '0';
		root.appendChild(probe);

		const colorToToken = new Map();
		for (const tok of TOKENS) {
			probe.style.color = '';
			probe.style.color = `var(${tok})`;
			const resolved = getComputedStyle(probe).color;
			if (resolved && !colorToToken.has(resolved)) {
				colorToToken.set(resolved, tok);
			}
		}
		probe.remove();

		const isTransparent = (val) => !val || val === 'transparent' || val === 'rgba(0, 0, 0, 0)' || val.endsWith('/ 0)');
		const cleanFont = (val) => (val || '').split(',')[0].replace(/['"]/g, '').trim();

		const detectComponent = (el) => {
			const cls = typeof el.className === 'string' ? el.className : '';
			const tag = el.tagName.toLowerCase();
			const role = el.getAttribute('role') || '';
			const props = {};
			if (el.dataset.variant) props.variant = el.dataset.variant;
			if (el.dataset.size) props.size = el.dataset.size;
			if (el.dataset.tone) props.tone = el.dataset.tone;
			if (el.dataset.width) props.width = el.dataset.width;
			if (tag === 'input' && el.getAttribute('type')) props.type = el.getAttribute('type');

			if (cls.includes('nv-btn')) return { component: 'Button', componentPath: 'src/lib/ui/primitives/Button.svelte', props };
			if (cls.includes('nv-input')) return { component: 'Input', componentPath: 'src/lib/ui/primitives/Input.svelte', props };
			if (cls.includes('nv-textarea')) return { component: 'Textarea', componentPath: 'src/lib/ui/primitives/Textarea.svelte', props };
			if (cls.includes('nv-select')) return { component: 'Select', componentPath: 'src/lib/ui/primitives/Select.svelte', props };
			if (cls.includes('nv-seg')) return { component: 'Segmented', componentPath: 'src/lib/ui/primitives/Segmented.svelte', props };
			if (cls.includes('nv-badge')) return { component: 'Badge', componentPath: 'src/lib/ui/primitives/Badge.svelte', props };
			if (cls.includes('nv-card')) return { component: 'Card', componentPath: 'src/lib/ui/primitives/Card.svelte', props };
			if (cls.includes('nv-switch') || role === 'switch') return { component: 'Switch', componentPath: 'src/lib/ui/primitives/Switch.svelte', props };
			if (cls.includes('nv-check')) return { component: 'Checkbox', componentPath: 'src/lib/ui/primitives/Checkbox.svelte', props };
			if (cls.includes('nv-dlg') || role === 'dialog' || tag === 'dialog') return { component: 'Dialog', componentPath: 'src/lib/ui/primitives/Dialog.svelte', props };
			if (cls.includes('nv-banner') || role === 'alert') return { component: 'StateBanner', componentPath: 'src/lib/ui/blocks/StateBanner.svelte', props };
			if (cls.includes('otp') || el.getAttribute('inputmode') === 'numeric') return { component: 'OtpInput', componentPath: 'src/lib/ui/blocks/OtpInput.svelte', props };
			if (cls.includes('pc-box') || cls.includes('pc-shell') || cls.includes('pc-card')) return { component: 'PromptComposer', componentPath: 'src/lib/ui/blocks/PromptComposer.svelte', props };
			if (cls.includes('mascot') || el.hasAttribute('data-mascot') || el.closest?.('[data-mascot]')) {
				return { component: 'Mascot', componentPath: 'src/lib/ds/agents/Mascot.svelte', props };
			}
			return { component: undefined, componentPath: undefined, props };
		};

		const openDialogs = [...document.querySelectorAll('[role="dialog"], dialog[open]')].filter((d) => {
			const r = d.getBoundingClientRect();
			const s = getComputedStyle(d);
			return r.width > 40 && r.height > 40 && s.display !== 'none' && s.visibility !== 'hidden';
		});
		const scopeRoot = openDialogs.length > 0 ? openDialogs[openDialogs.length - 1] : document.body;

		const selector = [
			'button',
			'a[href]',
			'input:not([type="hidden"])',
			'textarea',
			'select',
			'h1',
			'h2',
			'h3',
			'[role="dialog"]',
			'dialog[open]',
			'[role="alert"]',
			'[role="switch"]',
			'[role="tab"]',
			'[role="menuitem"]',
			'[class*="nv-btn"]',
			'[class*="nv-input"]',
			'[class*="nv-badge"]',
			'[class*="nv-card"]',
			'[class*="nv-seg"]',
			'[class*="nv-banner"]',
			'[class*="pc-box"]',
			'[class*="pc-shell"]',
			'[class*="mascot"]',
			'[data-mascot]',
		].join(',');

		const rawNodes = scopeRoot === document.body
			? [...document.querySelectorAll(selector)]
			: [scopeRoot, ...scopeRoot.querySelectorAll(selector)];

		const items = [];
		const seenBoxes = new Map();

		for (const node of rawNodes) {
			if (!(node instanceof Element)) continue;
			const cs = getComputedStyle(node);
			if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) < 0.05) continue;
			const rect = node.getBoundingClientRect();
			const x = Math.max(0, Math.round(rect.left));
			const y = Math.max(0, Math.round(rect.top));
			const right = Math.min(vw, Math.round(rect.right));
			const bottom = Math.min(vh, Math.round(rect.bottom));
			const w = right - x;
			const h = bottom - y;
			if (w < 12 || h < 12) continue;
			if (w >= vw * 0.96 && h >= vh * 0.96) continue;

			const detected = detectComponent(node);
			const tag = node.tagName.toLowerCase();
			const role = node.getAttribute('role') || undefined;
			const rawLabel =
				node.getAttribute('aria-label') ||
				node.getAttribute('placeholder') ||
				node.getAttribute('title') ||
				(node.textContent || '').replace(/\s+/g, ' ').trim();
			const label = (rawLabel || detected.component || tag).slice(0, 52);

			const boxKey = `${Math.round(x / 4)}:${Math.round(y / 4)}:${Math.round(w / 4)}:${Math.round(h / 4)}`;
			const specificity = (detected.component ? 4 : 0) + (['button', 'input', 'textarea', 'a', 'h1', 'h2'].includes(tag) ? 2 : 0);
			const prev = seenBoxes.get(boxKey);
			if (prev && prev.specificity >= specificity) continue;

			const bg = !isTransparent(cs.backgroundColor) ? cs.backgroundColor : undefined;
			const color = !isTransparent(cs.color) ? cs.color : undefined;
			const borderW = parseFloat(cs.borderTopWidth || '0');
			const border = borderW > 0 && !isTransparent(cs.borderTopColor) ? cs.borderTopColor : undefined;
			const padding = cs.padding && cs.padding !== '0px' ? cs.padding : undefined;
			const radius = cs.borderRadius && cs.borderRadius !== '0px' ? cs.borderRadius : undefined;
			const gap = cs.gap && cs.gap !== 'normal' && cs.gap !== '0px' ? cs.gap : undefined;

			const styles = {
				...(bg ? { bg } : {}),
				...(bg && colorToToken.has(bg) ? { bgToken: colorToToken.get(bg) } : {}),
				...(color ? { color } : {}),
				...(color && colorToToken.has(color) ? { colorToken: colorToToken.get(color) } : {}),
				...(border ? { border } : {}),
				...(border && colorToToken.has(border) ? { borderToken: colorToToken.get(border) } : {}),
				...(cleanFont(cs.fontFamily) ? { font: cleanFont(cs.fontFamily) } : {}),
				...(cs.fontSize ? { size: cs.fontSize } : {}),
				...(cs.fontWeight ? { weight: cs.fontWeight } : {}),
				...(cs.lineHeight && cs.lineHeight !== 'normal' ? { lineHeight: cs.lineHeight } : {}),
				...(radius ? { radius } : {}),
				...(padding ? { padding } : {}),
				...(gap ? { gap } : {}),
			};

			const entry = {
				id: `el-${items.length}`,
				tag,
				...(role ? { role } : {}),
				...(detected.component ? { component: detected.component } : {}),
				...(detected.componentPath ? { componentPath: detected.componentPath } : {}),
				...(Object.keys(detected.props).length > 0 ? { props: detected.props } : {}),
				label,
				x,
				y,
				w,
				h,
				styles,
			};

			if (prev) {
				items[prev.index] = entry;
				seenBoxes.set(boxKey, { index: prev.index, specificity });
			} else {
				seenBoxes.set(boxKey, { index: items.length, specificity });
				items.push(entry);
			}
		}

		items.sort((a, b) => a.y - b.y || a.x - b.x || a.w * a.h - b.w * b.h);
		return items.slice(0, 65).map((item, idx) => ({ ...item, id: `el-${idx}` }));
	}, { vw: viewportW, vh: viewportH });
}

async function saveWebpScreenshot(page, outAbsPath) {
	mkdirSync(dirname(outAbsPath), { recursive: true });
	const pngBuffer = await page.screenshot({ type: 'png' });
	const pngDataUri = `data:image/png;base64,${pngBuffer.toString('base64')}`;
	const webpDataUri = await page.evaluate(async (src) => {
		const img = new Image();
		img.src = src;
		await img.decode();
		const canvas = document.createElement('canvas');
		canvas.width = img.naturalWidth;
		canvas.height = img.naturalHeight;
		const ctx = canvas.getContext('2d');
		ctx.drawImage(img, 0, 0);
		return canvas.toDataURL('image/webp', 0.8);
	}, pngDataUri);
	const b64 = webpDataUri.replace(/^data:image\/webp;base64,/, '');
	writeFileSync(outAbsPath, Buffer.from(b64, 'base64'));
}

async function openContext(browser, { width, height, theme, auth = true, extraCookies = [] }) {
	state.theme = theme;
	const context = await browser.newContext({
		viewport: { width, height },
		colorScheme: theme,
		deviceScaleFactor: 1,
	});
	const cookies = [
		{ name: 'nm_theme', value: theme, url: WEB_ORIGIN },
		{ name: 'PARAGLIDE_LOCALE', value: 'en', url: WEB_ORIGIN },
		...extraCookies.map((c) => ({ ...c, url: WEB_ORIGIN })),
	];
	if (auth) {
		cookies.push({ name: 'access_token', value: 'eyJhbGciOiJub25lIn0.eyJleHAiOjI1MDAwMDAwMDB9.snap', url: WEB_ORIGIN });
	}
	await context.addCookies(cookies);
	const page = await context.newPage();
	return { context, page };
}

async function openPublish(page) {
	const items = ['tables_locked', 'no_secret_in_code'].map((id) => ({ id, ok: true, detail: null }));
	await page.route(`**/projects/${BUILD_WEB_PROJECT_ID}/deploy/check`, (route) => route.fulfill({ json: { ready: true, items, data: { first_publish: false, tables: [] } } }));
	await page.getByRole('button', { name: /^Publish/ }).first().click();
	const publish = page.getByRole('dialog').getByRole('button', { name: 'Publish', exact: true });
	await publish.waitFor();
	await page.waitForTimeout(350);
	return publish;
}

async function publishBeingPrepared(page) {
	let asked = false;
	await page.route(`**/projects/${BUILD_WEB_PROJECT_ID}/deploy`, async (route) => {
		if (route.request().method() === 'POST') {
			asked = true;
			return route.fulfill({ status: 202, json: { preparing: true } });
		}
		const response = await route.fetch();
		const overview = await response.json();
		const started_at = new Date(Date.now() - 95_000).toISOString();
		return route.fulfill({ response, json: asked ? { ...overview, backend_setup: { state: 'preparing', step: null, error: null, started_at } } : overview });
	});
	const dialog = page.getByRole('dialog');
	await (await openPublish(page)).click();
	await dialog.waitFor({ state: 'hidden' });
	await page.getByRole('button', { name: /Publishing/ }).first().click();
	await dialog.getByText('Getting its data and backend ready first').waitFor();
	await page.waitForTimeout(350);
}

async function publishAtAStep(page) {
	let asked = false;
	await page.route(`**/projects/${BUILD_WEB_PROJECT_ID}/deploy`, async (route) => {
		if (route.request().method() === 'POST') {
			asked = true;
			return route.fulfill({ status: 202, json: { preparing: true } });
		}
		const response = await route.fetch();
		const overview = await response.json();
		const created_at = new Date(Date.now() - 95_000).toISOString();
		const running = { ...overview.publishes[0], id: 'pub-4', version: 4, status: 'running', url: null, is_live: false, can_roll_back: false, created_at, finished_at: null, step: 'migrations' };
		return route.fulfill({ response, json: asked ? { ...overview, database: 'postgres', publishes: [running, ...overview.publishes] } : overview });
	});
	const dialog = page.getByRole('dialog');
	await (await openPublish(page)).click();
	await dialog.waitFor({ state: 'hidden' });
	await page.getByRole('button', { name: /Publishing/ }).first().click();
	await dialog.getByText('Preparing database').waitFor();
	await page.waitForTimeout(350);
}

async function openHosting(page) {
	if (page.viewportSize().width < 768) {
		await page.getByRole('button', { name: 'Project options' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Hosting' }).click();
	} else {
		await page.getByRole('navigation', { name: 'Project tools' }).getByRole('button', { name: 'Hosting' }).click();
	}
	await page.getByRole('listitem', { name: 'Relay functions' }).waitFor({ timeout: 15_000 });
	await page.waitForTimeout(450);
}

async function openFailedPublish(page) {
	if (page.viewportSize().width < 768) {
		await page.getByRole('radiogroup', { name: 'Chat or preview' }).getByRole('radio', { name: 'Chat' }).click();
	}
	await page.getByRole('alert').getByRole('button', { name: 'Fix it' }).waitFor({ timeout: 15_000 });
	await page.waitForTimeout(450);
}

const toShowcase = async (page, tab) => {
	const panel = page.getByRole('region', { name: 'Showcase' });
	if (tab) await panel.getByRole('tab', { name: tab }).click();
	await panel.evaluate((el) => el.scrollIntoView({ block: 'start' }));
	await page.waitForTimeout(400);
	return panel;
};

const CAPTURE_SPECS = [
	{
		key: 'AUTH-02/register-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/register',
	},
	{
		key: 'AUTH-02/verify-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/verify',
		extraCookies: [
			{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) },
		],
	},
	{
		key: 'AUTH-02/verify-error',
		width: 1280,
		height: 800,
		auth: false,
		path: '/verify',
		before: () => { state.challengeExpired = true; },
		after: () => { state.challengeExpired = false; },
		extraCookies: [
			{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) },
		],
	},
	{
		key: 'AUTH-02/register-mobile',
		width: 390,
		height: 844,
		auth: false,
		path: '/register',
	},
	{
		key: 'AUTH-02/verify-mobile',
		width: 390,
		height: 844,
		auth: false,
		path: '/verify',
		extraCookies: [
			{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) },
		],
	},
	{
		key: 'AUTH-03/signin-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/sign-in',
	},
	{
		key: 'AUTH-03/signin-password',
		width: 1280,
		height: 800,
		auth: false,
		path: '/sign-in?with=password',
	},
	{
		key: 'AUTH-03/signin-error',
		width: 1280,
		height: 800,
		auth: false,
		path: '/sign-in?with=password',
		act: async (page) => {
			await page.locator('input[type="email"]').fill('budi@warungkopi.id');
			await page.locator('input[type="password"]').fill('wrongpass123');
			await page.locator('button[type="submit"][data-variant="primary"]').first().click();
			await page.waitForTimeout(450);
		},
	},
	{
		key: 'AUTH-03/signin-mobile',
		width: 390,
		height: 844,
		auth: false,
		path: '/sign-in',
	},
	{
		key: 'AUTH-04/forgot-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/forgot-password',
	},
	{
		key: 'AUTH-04/reset-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/reset-password?token=demo-reset-token',
	},
	{
		key: 'AUTH-04/reset-expired',
		width: 1280,
		height: 800,
		auth: false,
		path: '/reset-password',
	},
	{
		key: 'AUTH-04/forgot-mobile',
		width: 390,
		height: 844,
		auth: false,
		path: '/forgot-password',
	},
	{
		key: 'AUTH-05/invite-signedout',
		width: 1280,
		height: 800,
		auth: false,
		path: '/invite/demo-warung',
	},
	{
		key: 'AUTH-05/invite-signedin',
		width: 1280,
		height: 800,
		auth: true,
		path: '/invite/demo-warung',
	},
	{
		key: 'AUTH-05/invite-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/invite/demo-warung',
	},
	{
		key: 'AUTH-06/step-name',
		width: 1280,
		height: 800,
		auth: true,
		path: '/first-run?step=name',
		before: () => { state.onboardingNeeded = true; },
		after: () => { state.onboardingNeeded = false; },
	},
	{
		key: 'AUTH-06/step-business',
		width: 1280,
		height: 800,
		auth: true,
		path: '/first-run?step=business',
		before: () => { state.onboardingNeeded = true; },
		after: () => { state.onboardingNeeded = false; },
	},
	{
		key: 'AUTH-06/step-finish',
		width: 1280,
		height: 800,
		auth: true,
		path: '/first-run?step=finish',
		before: () => { state.onboardingNeeded = true; },
		after: () => { state.onboardingNeeded = false; },
	},
	{
		key: 'AUTH-06/step-business-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/first-run?step=business',
		before: () => { state.onboardingNeeded = true; },
		after: () => { state.onboardingNeeded = false; },
	},
	{
		key: 'AUTH-06/step-finish-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/first-run?step=finish',
		before: () => { state.onboardingNeeded = true; },
		after: () => { state.onboardingNeeded = false; },
	},
	{
		key: 'HOME-01/home-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
	},
	{
		key: 'HOME-01/home-mention',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			const atBtn = page.getByRole('button', { name: /Mention crew/i });
			if (await atBtn.count()) await atBtn.first().click();
			await page.waitForTimeout(220);
		},
	},
	{
		key: 'HOME-01/home-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/',
	},
	{
		key: 'HOME-01/home-mobile-drawer',
		width: 390,
		height: 844,
		auth: true,
		path: '/',
		act: async (page) => {
			const navBtn = page.getByRole('button', { name: /Open menu|Menu|Navigation/i });
			if (await navBtn.count()) await navBtn.first().click();
			await page.waitForTimeout(280);
		},
	},
	{
		key: 'HOME-06/templates-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			await toShowcase(page);
		},
	},
	{
		key: 'HOME-06/template-open',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			const panel = await toShowcase(page);
			await panel.getByRole('button', { name: 'Preview the Coffee bar template' }).click();
			await page.waitForTimeout(400);
		},
	},
	{
		key: 'HOME-06/community-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			await toShowcase(page, 'Community');
		},
	},
	{
		key: 'HOME-06/community-nobody',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		before: () => { state.showcase = 'nobody'; },
		after: () => { state.showcase = 'shown'; },
		act: async (page) => {
			await toShowcase(page, 'Community');
		},
	},
	{
		key: 'HOME-06/community-failed',
		width: 390,
		height: 844,
		auth: true,
		path: '/',
		before: () => { state.showcase = 'failed'; },
		after: () => { state.showcase = 'shown'; },
		act: async (page) => {
			await toShowcase(page, 'Community');
		},
	},
	{
		key: 'HOME-06/templates-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/',
		act: async (page) => {
			await toShowcase(page);
		},
	},
	{
		key: 'HOME-06/template-open-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/',
		act: async (page) => {
			const panel = await toShowcase(page);
			await panel.getByRole('button', { name: 'Preview the Coffee bar template' }).click();
			await page.waitForTimeout(400);
		},
	},
	{
		key: 'HOME-02/crew-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/chats',
	},
	{
		key: 'HOME-02/crew-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/chats',
	},
	{
		key: 'HOME-03/palette-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			await page.keyboard.press('ControlOrMeta+k');
			await page.waitForTimeout(260);
		},
	},
	{
		key: 'HOME-04/workspace-switcher',
		width: 1280,
		height: 800,
		auth: true,
		path: '/',
		act: async (page) => {
			const wsBtn = page.getByRole('button', { name: /Kopi Kita Studio|Personal/i });
			if (await wsBtn.count()) await wsBtn.first().click();
			await page.waitForTimeout(220);
		},
	},
	{
		key: 'HOME-05/new-crew-step1',
		width: 1280,
		height: 800,
		auth: true,
		path: '/chats',
		act: async (page) => {
			await page.getByRole('button', { name: /^New$/i }).first().click();
			await page.waitForTimeout(160);
			await page.getByRole('menuitem', { name: /New crew/i }).first().click();
			await page.waitForTimeout(280);
		},
	},
	{
		key: 'HOME-05/new-crew-step2',
		width: 1280,
		height: 800,
		auth: true,
		path: '/chats',
		act: async (page) => {
			await page.getByRole('button', { name: /^New$/i }).first().click();
			await page.waitForTimeout(160);
			await page.getByRole('menuitem', { name: /New crew/i }).first().click();
			await page.waitForTimeout(260);
			const textarea = page.locator('[role="dialog"] textarea, dialog[open] textarea').first();
			if (await textarea.count()) {
				await textarea.fill('Rekap penjualan harian Warung Kopi Bu Siti dan ingatkan stok biji kopi yang menipis.');
				await page.waitForTimeout(120);
				const nextBtn = page.locator('[role="dialog"] button, dialog[open] button').filter({ hasText: /Next|Continue|Lanjut/i }).first();
				if (await nextBtn.count()) {
					await nextBtn.click();
					await page.waitForTimeout(280);
				}
			}
		},
	},
	{
		key: 'CHAT-01/chat-empty',
		width: 1280,
		height: 800,
		auth: true,
		path: '/chat/new?agent=money',
	},
	{
		key: 'CHAT-01/chat-populated',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${SESSION_ID}`,
	},
	{
		key: 'CHAT-01/chat-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/chat/${SESSION_ID}`,
	},
	{
		key: 'CHAT-05/chat-edit',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${SESSION_ID}`,
		act: async (page) => {
			const editBtn = page.getByRole('button', { name: /Edit/i });
			if (await editBtn.count()) await editBtn.first().click();
			await page.waitForTimeout(240);
		},
	},
	{
		key: 'CHAT-05/chat-regen',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${SESSION_ID}`,
		act: async (page) => {
			const regenBtn = page.getByRole('button', { name: /Regenerate/i });
			if (await regenBtn.count()) await regenBtn.first().click();
			await page.waitForTimeout(240);
		},
	},
	{
		key: 'CHAT-06/chat-group-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${GROUP_SESSION_ID}`,
	},
	{
		key: 'CHAT-06/chat-group-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/chat/${GROUP_SESSION_ID}`,
	},
	{
		key: 'CHAT-07/chat-offline-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${SESSION_ID}`,
		act: async (page, context) => {
			await context.setOffline(true);
			await page.evaluate(() => window.dispatchEvent(new Event('offline')));
			await page.waitForTimeout(250);
		},
	},
	{
		key: 'CHAT-08/share-dialog',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${SESSION_ID}`,
		act: async (page) => {
			const shareBtn = page.getByRole('button', { name: /^Share$/i });
			if (await shareBtn.count()) await shareBtn.first().click();
			await page.waitForTimeout(350);
		},
	},
	{
		key: 'CHAT-08/shared-public',
		width: 1280,
		height: 800,
		auth: true,
		path: '/shared/qa-share-token',
	},
	{
		key: 'CHAT-08/shared-report',
		width: 1280,
		height: 800,
		auth: true,
		path: '/shared/qa-share-token',
		act: async (page) => {
			const reportBtn = page.getByRole('button', { name: /Report this page/i });
			if (await reportBtn.count()) await reportBtn.first().click();
			await page.waitForTimeout(260);
		},
	},
	{
		key: 'CHAT-08/shared-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/shared/qa-share-token',
	},
	{
		key: 'APPS-01/apps-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects',
	},
	{
		key: 'APPS-01/apps-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/projects',
	},
	{
		key: 'APPS-02/apps-create',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects',
		act: async (page) => {
			const btn = page.getByRole('button', { name: /New app|Create new app/i }).first();
			if (await btn.count()) await btn.click();
			await page.waitForTimeout(300);
		},
	},
	{
		key: 'APPS-04/panel-analytics',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Analytics$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-01/workspace-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
	},
	{
		key: 'BUILD-01/workspace-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
	},
	{
		key: 'BUILD-01/preview-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			await page.getByRole('radio', { name: 'Preview' }).click();
			await page.getByRole('button', { name: 'Preview tools' }).waitFor();
			await page.waitForTimeout(600);
		},
	},
	{
		key: 'BUILD-02/design-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/chat/${BUILD_WEB_SESSION_ID}/design`,
	},
	{
		key: 'BUILD-02/design-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/chat/${BUILD_WEB_SESSION_ID}/design`,
	},
	{
		key: 'BUILD-03/deck-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_DECK_PROJECT_ID}`,
	},
	{
		key: 'BUILD-04/video-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_VIDEO_PROJECT_ID}`,
	},
	{
		key: 'BUILD-05/code-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const codeTab = page.getByRole('radio', { name: /Code/i }).first();
			if (await codeTab.count()) await codeTab.click();
			await page.waitForTimeout(400);
			const row10 = page.locator('.cb-code-row[data-line="10"]').first();
			if (await row10.count()) await row10.hover();
			await page.waitForTimeout(240);
		},
	},
	{
		key: 'BUILD-05/code-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const stageTab = page.getByRole('tab', { name: /Preview|Stage|Code/i }).first();
			if (await stageTab.count()) await stageTab.click();
			await page.waitForTimeout(250);
			const toolsBtn = page.getByRole('button', { name: /Tools/i }).first();
			if (await toolsBtn.count()) {
				await toolsBtn.click();
				await page.waitForTimeout(250);
				const codeItem = page.getByRole('button', { name: /^Code$/i }).first();
				if (await codeItem.count()) await codeItem.click();
				await page.waitForTimeout(400);
			}
		},
	},
	{
		key: 'BUILD-06/panel-branding',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Branding$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-06/panel-seo',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^SEO$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-06/panel-domain',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Domain$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-06/panel-database',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Database$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-06/panel-skills',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Skills$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'BUILD-07/publish-dialog',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: openPublish,
	},
	{
		key: 'BUILD-07/publish-preparing',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: publishBeingPrepared,
	},
	{
		key: 'BUILD-07/publish-preparing-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: publishBeingPrepared,
	},
	{
		key: 'BUILD-07/publish-steps',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: publishAtAStep,
	},
	{
		key: 'BUILD-07/publish-steps-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: publishAtAStep,
	},
	{
		key: 'BUILD-07/panel-hosting',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: openHosting,
	},
	{
		key: 'BUILD-07/panel-hosting-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: openHosting,
	},
	{
		key: 'BUILD-07/publish-failed',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		before: () => { state.publishFailed = true; },
		after: () => { state.publishFailed = false; },
		act: openFailedPublish,
	},
	{
		key: 'BUILD-07/publish-failed-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		before: () => { state.publishFailed = true; },
		after: () => { state.publishFailed = false; },
		act: openFailedPublish,
	},
	{
		key: 'BUILD-07/publish-loading-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		before: () => { state.deployDown = true; },
		after: () => { state.deployDown = false; },
	},
	{
		key: 'BUILD-07/deployments-unreachable',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		before: () => { state.deployDown = true; },
		after: () => { state.deployDown = false; },
		act: async (page) => {
			await page.locator('aside, nav').getByRole('button', { name: /^Deployments$/i }).first().click();
			await page.getByText('Deployments couldn’t load').waitFor({ timeout: 15_000 });
			await page.waitForTimeout(350);
		},
	},
	{
		key: 'BUILD-07/panel-deployments',
		width: 1280,
		height: 800,
		auth: true,
		path: `/projects/${BUILD_WEB_PROJECT_ID}`,
		act: async (page) => {
			const btn = page.locator('aside, nav').getByRole('button', { name: /^Deployments$/i }).first();
			if (await btn.count()) {
				await btn.scrollIntoViewIfNeeded();
				await btn.click();
				await page.waitForTimeout(450);
			}
		},
	},
	{
		key: 'INBOX-03/schedule-error',
		width: 390,
		height: 844,
		auth: true,
		path: '/schedule',
	},
];

const cap = (key) => ({
	dark: `docs/ux/flows/captures/${key}-dark.webp`,
	light: `docs/ux/flows/captures/${key}-light.webp`,
});

function buildCapturedManifests(capturedAt) {
	return {
		'AUTH-02': {
			version: 1,
			storyId: 'AUTH-02',
			route: '/(auth)/register',
			capturedAt,
			sections: [
				{ id: 'auth-02-desktop', title: 'AUTH-02 — Register & Verify (Desktop)', frameIds: ['auth-02-register', 'auth-02-verify', 'auth-02-error'] },
				{ id: 'auth-02-mobile', title: 'Mobile 390px Reflow', frameIds: ['auth-02-register-mob', 'auth-02-verify-mob'] },
			],
			frames: [
				{ id: 'auth-02-register', name: '1 · Create account', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/register', caption: 'Google OAuth + email registration form on AuthShell.', captures: cap('AUTH-02/register-desktop') },
				{ id: 'auth-02-verify', name: '2 · Verify 6-digit code', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/verify', caption: '6-digit OtpInput with resend countdown and change-email action.', captures: cap('AUTH-02/verify-desktop') },
				{ id: 'auth-02-error', name: 'Error · Expired code', x: 1420, y: 940, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: '/verify', caption: 'Plain-language expired-code recovery with zero raw error codes.', captures: cap('AUTH-02/verify-error') },
				{ id: 'auth-02-register-mob', name: 'Mobile · Create account', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/register', caption: '390px mobile registration form.', captures: cap('AUTH-02/register-mobile') },
				{ id: 'auth-02-verify-mob', name: 'Mobile · Verify code', x: 520, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/verify', caption: '390px mobile OTP verification.', captures: cap('AUTH-02/verify-mobile') },
			],
			edges: [
				{ id: 'auth-02-e1', fromFrameId: 'auth-02-register', toFrameId: 'auth-02-verify', fromSide: 'right', toSide: 'left', label: 'Send 6-digit code', kind: 'happy' },
				{ id: 'auth-02-e2', fromFrameId: 'auth-02-verify', toFrameId: 'auth-02-error', fromSide: 'bottom', toSide: 'top', label: 'Code expired', kind: 'error' },
				{ id: 'auth-02-e3', fromFrameId: 'auth-02-register-mob', toFrameId: 'auth-02-verify-mob', fromSide: 'right', toSide: 'left', label: 'Continue on phone', kind: 'happy' },
			],
		},
		'AUTH-03': {
			version: 1,
			storyId: 'AUTH-03',
			route: '/(auth)/sign-in',
			capturedAt,
			sections: [
				{ id: 'auth-03-main', title: 'AUTH-03 — Sign in', frameIds: ['auth-03-entry', 'auth-03-password', 'auth-03-error', 'auth-03-mobile'] },
			],
			frames: [
				{ id: 'auth-03-entry', name: '1 · Sign in (Email / Google)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/sign-in', caption: 'Primary sign-in entry with Google OAuth and email code.', captures: cap('AUTH-03/signin-desktop') },
				{ id: 'auth-03-password', name: '2 · Sign in with password', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/sign-in?with=password', caption: 'Password sign-in fallback with show/hide toggle and forgot-password link.', captures: cap('AUTH-03/signin-password') },
				{ id: 'auth-03-error', name: 'Error · Wrong credentials', x: 1420, y: 940, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: '/sign-in?with=password', caption: 'Plain human error banner with preserved email input.', captures: cap('AUTH-03/signin-error') },
				{ id: 'auth-03-mobile', name: 'Mobile · Sign in', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/sign-in', caption: '390px mobile sign-in.', captures: cap('AUTH-03/signin-mobile') },
			],
			edges: [
				{ id: 'auth-03-e1', fromFrameId: 'auth-03-entry', toFrameId: 'auth-03-password', fromSide: 'right', toSide: 'left', label: 'Use password', kind: 'branch' },
				{ id: 'auth-03-e2', fromFrameId: 'auth-03-password', toFrameId: 'auth-03-error', fromSide: 'bottom', toSide: 'top', label: 'Invalid credentials', kind: 'error' },
				{ id: 'auth-03-e3', fromFrameId: 'auth-03-entry', toFrameId: 'auth-03-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'AUTH-04': {
			version: 1,
			storyId: 'AUTH-04',
			route: '/(auth)/forgot-password',
			capturedAt,
			sections: [
				{ id: 'auth-04-main', title: 'AUTH-04 — Reset password', frameIds: ['auth-04-forgot', 'auth-04-reset', 'auth-04-expired', 'auth-04-mobile'] },
			],
			frames: [
				{ id: 'auth-04-forgot', name: '1 · Request reset link', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/forgot-password', caption: 'Request a password reset email.', captures: cap('AUTH-04/forgot-desktop') },
				{ id: 'auth-04-reset', name: '2 · Set new password', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/reset-password?token=demo-reset-token', caption: 'New password + confirm fields with inline validation.', captures: cap('AUTH-04/reset-desktop') },
				{ id: 'auth-04-expired', name: 'Error · Expired reset link', x: 1420, y: 940, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: '/reset-password', caption: 'Expired token state leading straight back to request a fresh link.', captures: cap('AUTH-04/reset-expired') },
				{ id: 'auth-04-mobile', name: 'Mobile · Forgot password', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/forgot-password', caption: '390px mobile reset request.', captures: cap('AUTH-04/forgot-mobile') },
			],
			edges: [
				{ id: 'auth-04-e1', fromFrameId: 'auth-04-forgot', toFrameId: 'auth-04-reset', fromSide: 'right', toSide: 'left', label: 'Open email link', kind: 'happy' },
				{ id: 'auth-04-e2', fromFrameId: 'auth-04-reset', toFrameId: 'auth-04-expired', fromSide: 'bottom', toSide: 'top', label: 'Token spent or expired', kind: 'error' },
				{ id: 'auth-04-e3', fromFrameId: 'auth-04-forgot', toFrameId: 'auth-04-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'AUTH-05': {
			version: 1,
			storyId: 'AUTH-05',
			route: '/(auth)/invite/[code]',
			capturedAt,
			sections: [
				{ id: 'auth-05-main', title: 'AUTH-05 — Accept a workspace or project invite', frameIds: ['auth-05-out', 'auth-05-in', 'auth-05-mobile'] },
			],
			frames: [
				{ id: 'auth-05-out', name: '1 · Invite gate (Signed out)', x: 0, y: 0, width: 1280, height: 800, state: 'empty', viewport: 'desktop', platform: 'web', liveRoute: '/invite/demo-warung', caption: 'Visitor signs in or creates an account before inspecting invite details.', captures: cap('AUTH-05/invite-signedout') },
				{ id: 'auth-05-in', name: '2 · Accept invite (Signed in)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/invite/demo-warung', caption: 'Shows inviter, workspace, project role, and Accept CTA.', captures: cap('AUTH-05/invite-signedin') },
				{ id: 'auth-05-mobile', name: 'Mobile · Accept invite', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/invite/demo-warung', caption: '390px mobile invite acceptance.', captures: cap('AUTH-05/invite-mobile') },
			],
			edges: [
				{ id: 'auth-05-e1', fromFrameId: 'auth-05-out', toFrameId: 'auth-05-in', fromSide: 'right', toSide: 'left', label: 'Sign in & return', kind: 'happy' },
				{ id: 'auth-05-e2', fromFrameId: 'auth-05-in', toFrameId: 'auth-05-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'AUTH-06': {
			version: 1,
			storyId: 'AUTH-06',
			route: '/(auth)/first-run',
			capturedAt,
			sections: [
				{ id: 'auth-06-desktop', title: 'AUTH-06 — First-run Onboarding (Desktop)', frameIds: ['auth-06-name', 'auth-06-business', 'auth-06-finish'] },
				{ id: 'auth-06-mobile', title: 'Mobile 390px Onboarding', frameIds: ['auth-06-business-mob', 'auth-06-finish-mob'] },
			],
			frames: [
				{ id: 'auth-06-name', name: '1 · Name your profile', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=name', caption: 'First-run display name step on OnboardingShell.', captures: cap('AUTH-06/step-name') },
				{ id: 'auth-06-business', name: '2 · Workspace & live preview', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=business', caption: 'Workspace name + category + live WorkspacePreview rail.', captures: cap('AUTH-06/step-business') },
				{ id: 'auth-06-finish', name: '3 · Plan offer & finish', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=finish', caption: 'Accordion plan comparison with Start free or Upgrade CTA.', captures: cap('AUTH-06/step-finish') },
				{ id: 'auth-06-business-mob', name: 'Mobile · Workspace setup', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/first-run?step=business', caption: '390px mobile workspace setup.', captures: cap('AUTH-06/step-business-mobile') },
				{ id: 'auth-06-finish-mob', name: 'Mobile · Plan offer', x: 1940, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/first-run?step=finish', caption: '390px mobile accordion paywall.', captures: cap('AUTH-06/step-finish-mobile') },
			],
			edges: [
				{ id: 'auth-06-e1', fromFrameId: 'auth-06-name', toFrameId: 'auth-06-business', fromSide: 'right', toSide: 'left', label: 'Save name & role', kind: 'happy' },
				{ id: 'auth-06-e2', fromFrameId: 'auth-06-business', toFrameId: 'auth-06-finish', fromSide: 'right', toSide: 'left', label: 'Save workspace', kind: 'happy' },
				{ id: 'auth-06-e3', fromFrameId: 'auth-06-business-mob', toFrameId: 'auth-06-finish-mob', fromSide: 'right', toSide: 'left', label: 'Continue on phone', kind: 'happy' },
			],
		},
		'HOME-01': {
			version: 1,
			storyId: 'HOME-01',
			route: '/(app)',
			capturedAt,
			sections: [
				{ id: 'home-01-desktop', title: 'HOME-01 — Home Composer & Active Conversations', frameIds: ['home-01-desktop', 'home-01-mention'] },
				{ id: 'home-01-mobile', title: 'Mobile 390px Home & Minimalist Drawer', frameIds: ['home-01-mobile', 'home-01-drawer'] },
			],
			frames: [
				{ id: 'home-01-desktop', name: '1 · Home workspace', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Sidebar with crew grid + groups, greeting, PromptComposer, and active chats/apps.', captures: cap('HOME-01/home-desktop') },
				{ id: 'home-01-mention', name: '2 · @ Crew summon picker', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Clicking @ opens crew mention picker to route or start a group chat.', captures: cap('HOME-01/home-mention') },
				{ id: 'home-01-mobile', name: 'Mobile · Home composer', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: '390px home with Continue strip and sticky composer.', captures: cap('HOME-01/home-mobile') },
				{ id: 'home-01-drawer', name: 'Mobile · Minimalist drawer', x: 520, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Slide-in minimalist MobileDrawer with Crew, Apps, Inbox, and profile.', captures: cap('HOME-01/home-mobile-drawer') },
			],
			edges: [
				{ id: 'home-01-e1', fromFrameId: 'home-01-desktop', toFrameId: 'home-01-mention', fromSide: 'right', toSide: 'left', label: 'Type @ or click @', kind: 'happy' },
				{ id: 'home-01-e2', fromFrameId: 'home-01-mobile', toFrameId: 'home-01-drawer', fromSide: 'right', toSide: 'left', label: 'Tap menu', kind: 'branch' },
			],
		},
		'HOME-06': {
			version: 1,
			storyId: 'HOME-06',
			route: '/(app)',
			capturedAt,
			sections: [
				{ id: 'home-06-desktop', title: 'HOME-06 — Showcase on Home', frameIds: ['home-06-templates', 'home-06-open', 'home-06-community', 'home-06-nobody'] },
				{ id: 'home-06-mobile', title: 'Mobile 390px', frameIds: ['home-06-phone', 'home-06-phone-open', 'home-06-failed'] },
			],
			frames: [
				{ id: 'home-06-templates', name: '1 · Nomi templates', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Four templates under the message box, with search and Browse all.', captures: cap('HOME-06/templates-desktop') },
				{ id: 'home-06-open', name: '2 · A template, opened', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Its picture and the message it starts with.', captures: cap('HOME-06/template-open') },
				{ id: 'home-06-community', name: '3 · Community apps', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Apps their owners chose to show: remix it, or visit it when it may not be copied.', captures: cap('HOME-06/community-desktop') },
				{ id: 'home-06-nobody', name: '4 · Nobody has shared yet', x: 4260, y: 0, width: 1280, height: 800, state: 'empty', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Says how to be shown here.', captures: cap('HOME-06/community-nobody') },
				{ id: 'home-06-phone', name: 'Mobile · Templates', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Search, two tabs and one column.', captures: cap('HOME-06/templates-mobile') },
				{ id: 'home-06-phone-open', name: 'Mobile · A template, opened', x: 520, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'The same preview as a bottom sheet.', captures: cap('HOME-06/template-open-mobile') },
				{ id: 'home-06-failed', name: 'Mobile · Community did not load', x: 1040, y: 940, width: 390, height: 844, state: 'error', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Templates still work; community offers another try.', captures: cap('HOME-06/community-failed') },
			],
			edges: [
				{ id: 'home-06-e1', fromFrameId: 'home-06-templates', toFrameId: 'home-06-open', fromSide: 'right', toSide: 'left', label: 'Click a template', kind: 'happy' },
				{ id: 'home-06-e2', fromFrameId: 'home-06-open', toFrameId: 'home-06-community', fromSide: 'right', toSide: 'left', label: 'Or look at Community', kind: 'branch' },
				{ id: 'home-06-e3', fromFrameId: 'home-06-community', toFrameId: 'home-06-nobody', fromSide: 'right', toSide: 'left', label: 'Nothing shared yet', kind: 'branch' },
				{ id: 'home-06-e4', fromFrameId: 'home-06-phone', toFrameId: 'home-06-phone-open', fromSide: 'right', toSide: 'left', label: 'Tap a template', kind: 'happy' },
				{ id: 'home-06-e5', fromFrameId: 'home-06-phone-open', toFrameId: 'home-06-failed', fromSide: 'right', toSide: 'left', label: 'Community did not load', kind: 'error' },
			],
		},
		'HOME-02': {
			version: 1,
			storyId: 'HOME-02',
			route: '/(app)/chats',
			capturedAt,
			sections: [
				{ id: 'home-02-main', title: 'HOME-02 — Crew Messenger & Group Directory', frameIds: ['home-02-desktop', 'home-02-mobile'] },
			],
			frames: [
				{ id: 'home-02-desktop', name: '1 · Crew directory (Desktop)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'Direct 1:1 crew cards, active multi-crew groups, and + New crew trigger.', captures: cap('HOME-02/crew-desktop') },
				{ id: 'home-02-mobile', name: '2 · Crew directory (Mobile)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/chats', caption: '390px mobile crew list with touch-friendly rows.', captures: cap('HOME-02/crew-mobile') },
			],
			edges: [
				{ id: 'home-02-e1', fromFrameId: 'home-02-desktop', toFrameId: 'home-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'HOME-03': {
			version: 1,
			storyId: 'HOME-03',
			route: '/(app)',
			capturedAt,
			sections: [
				{ id: 'home-03-main', title: 'HOME-03 — Command Palette (⌘K)', frameIds: ['home-03-home', 'home-03-palette'] },
			],
			frames: [
				{ id: 'home-03-home', name: '1 · Any workspace page', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Press ⌘K / Ctrl+K or click Search from anywhere.', captures: cap('HOME-01/home-desktop') },
				{ id: 'home-03-palette', name: '2 · Command Palette open', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Jump directly to crew DMs, group chats, apps, or quick actions.', captures: cap('HOME-03/palette-desktop') },
			],
			edges: [
				{ id: 'home-03-e1', fromFrameId: 'home-03-home', toFrameId: 'home-03-palette', fromSide: 'right', toSide: 'left', label: 'Press ⌘K', kind: 'happy' },
			],
		},
		'HOME-04': {
			version: 1,
			storyId: 'HOME-04',
			route: '/(app)',
			capturedAt,
			sections: [
				{ id: 'home-04-main', title: 'HOME-04 — Switch Workspace', frameIds: ['home-04-switcher', 'home-04-mobile'] },
			],
			frames: [
				{ id: 'home-04-switcher', name: '1 · Workspace switcher popover', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Switch between Personal and team workspaces from the sidebar header.', captures: cap('HOME-04/workspace-switcher') },
				{ id: 'home-04-mobile', name: '2 · Mobile drawer switcher', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Workspace switcher inside the minimalist mobile drawer.', captures: cap('HOME-01/home-mobile-drawer') },
			],
			edges: [
				{ id: 'home-04-e1', fromFrameId: 'home-04-switcher', toFrameId: 'home-04-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'HOME-05': {
			version: 1,
			storyId: 'HOME-05',
			route: '/(app)/chats',
			capturedAt,
			sections: [
				{ id: 'home-05-main', title: 'HOME-05 — Create Custom Crew (2-Step Flow)', frameIds: ['home-05-step1', 'home-05-step2', 'home-05-done'] },
			],
			frames: [
				{ id: 'home-05-step1', name: '1 · What is the job?', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'Step 1: Describe the custom crew member job in plain words.', captures: cap('HOME-05/new-crew-step1') },
				{ id: 'home-05-step2', name: '2 · Name, avatar shape & color', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'Step 2: Pick a custom name, animated mascot shape, and color palette.', captures: cap('HOME-05/new-crew-step2') },
				{ id: 'home-05-done', name: '3 · Added to Crew directory', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'New custom crew member immediately joins the sidebar and Crew directory.', captures: cap('HOME-02/crew-desktop') },
			],
			edges: [
				{ id: 'home-05-e1', fromFrameId: 'home-05-step1', toFrameId: 'home-05-step2', fromSide: 'right', toSide: 'left', label: 'Next', kind: 'happy' },
				{ id: 'home-05-e2', fromFrameId: 'home-05-step2', toFrameId: 'home-05-done', fromSide: 'right', toSide: 'left', label: 'Create crew', kind: 'happy' },
			],
		},
		'CHAT-01': {
			version: 1,
			storyId: 'CHAT-01',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-01-main', title: 'CHAT-01 — 1:1 Crew Chat & Live Thread', frameIds: ['chat-01-empty', 'chat-01-populated', 'chat-01-mobile'] },
			],
			frames: [
				{ id: 'chat-01-empty', name: '1 · Empty 1:1 DM (Construct style)', x: 0, y: 0, width: 1280, height: 800, state: 'empty', viewport: 'desktop', platform: 'web', liveRoute: '/chat/new?agent=money', caption: 'Clean centered mascot intro with persistent memory before first message.', captures: cap('CHAT-01/chat-empty') },
				{ id: 'chat-01-populated', name: '2 · Active conversation', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Clean borderless top bar, user bubble + Dana reply, and PromptComposer.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-01-mobile', name: '3 · Mobile 390px chat', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Native-feeling 390px mobile thread with floating pill header and composer.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-01-e1', fromFrameId: 'chat-01-empty', toFrameId: 'chat-01-populated', fromSide: 'right', toSide: 'left', label: 'Send message', kind: 'happy' },
				{ id: 'chat-01-e2', fromFrameId: 'chat-01-populated', toFrameId: 'chat-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-02': {
			version: 1,
			storyId: 'CHAT-02',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-02-main', title: 'CHAT-02 — Plan Review & Confirmation', frameIds: ['chat-02-desktop', 'chat-02-mobile'] },
			],
			frames: [
				{ id: 'chat-02-desktop', name: '1 · Chat thread with crew plan', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Crew shares structured steps inline before making changes.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-02-mobile', name: '2 · Mobile plan thread', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: '390px mobile chat review.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-02-e1', fromFrameId: 'chat-02-desktop', toFrameId: 'chat-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-03': {
			version: 1,
			storyId: 'CHAT-03',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-03-main', title: 'CHAT-03 — Rich Text & Markdown Responses', frameIds: ['chat-03-desktop', 'chat-03-mobile'] },
			],
			frames: [
				{ id: 'chat-03-desktop', name: '1 · Formatted crew response', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Readable typography, bulleted numbers, bold totals, and action bar.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-03-mobile', name: '2 · Mobile formatted response', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: '390px mobile readable prose.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-03-e1', fromFrameId: 'chat-03-desktop', toFrameId: 'chat-03-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-04': {
			version: 1,
			storyId: 'CHAT-04',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-04-main', title: 'CHAT-04 — Files, Attachments & Voice Notes', frameIds: ['chat-04-desktop', 'chat-04-mobile'] },
			],
			frames: [
				{ id: 'chat-04-desktop', name: '1 · PDF attachment in thread', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Uploaded PDF chip in user message + attach/voice buttons in composer.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-04-mobile', name: '2 · Mobile attachments & voice', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: '390px mobile composer with + attach and mic controls.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-04-e1', fromFrameId: 'chat-04-desktop', toFrameId: 'chat-04-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-05': {
			version: 1,
			storyId: 'CHAT-05',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-05-main', title: 'CHAT-05 — Message Edit, Regenerate & Model Switch', frameIds: ['chat-05-edit', 'chat-05-regen', 'chat-05-mobile'] },
			],
			frames: [
				{ id: 'chat-05-edit', name: '1 · Inline user message editor', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'ChatMessageEditor lets users revise a prompt inline and re-send.', captures: cap('CHAT-05/chat-edit') },
				{ id: 'chat-05-regen', name: '2 · Regenerate & model picker', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'ChatReplyBar Regenerate menu with Retry and Try with another model.', captures: cap('CHAT-05/chat-regen') },
				{ id: 'chat-05-mobile', name: '3 · Mobile actions', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: '390px mobile message actions.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-05-e1', fromFrameId: 'chat-05-edit', toFrameId: 'chat-05-regen', fromSide: 'right', toSide: 'left', label: 'Resend & review reply', kind: 'happy' },
				{ id: 'chat-05-e2', fromFrameId: 'chat-05-regen', toFrameId: 'chat-05-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-06': {
			version: 1,
			storyId: 'CHAT-06',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-06-main', title: 'CHAT-06 — Multi-Crew Group Chats & Long Threads', frameIds: ['chat-06-group', 'chat-06-mobile'] },
			],
			frames: [
				{ id: 'chat-06-group', name: '1 · Dana & Koda group chat', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, caption: 'Multiple crew members collaborate inside one group session with stacked mascots.', captures: cap('CHAT-06/chat-group-desktop') },
				{ id: 'chat-06-mobile', name: '2 · Mobile group chat', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, caption: '390px mobile multi-crew thread.', captures: cap('CHAT-06/chat-group-mobile') },
			],
			edges: [
				{ id: 'chat-06-e1', fromFrameId: 'chat-06-group', toFrameId: 'chat-06-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-07': {
			version: 1,
			storyId: 'CHAT-07',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-07-main', title: 'CHAT-07 — Weak Connection & Offline Banner', frameIds: ['chat-07-online', 'chat-07-offline'] },
			],
			frames: [
				{ id: 'chat-07-online', name: '1 · Connected chat', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Normal connected state.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-07-offline', name: '2 · Offline recovery banner', x: 1420, y: 0, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Plain-language offline notice while preserving composer draft.', captures: cap('CHAT-07/chat-offline-desktop') },
			],
			edges: [
				{ id: 'chat-07-e1', fromFrameId: 'chat-07-online', toFrameId: 'chat-07-offline', fromSide: 'right', toSide: 'left', label: 'Connection drops', kind: 'error' },
			],
		},
		'CHAT-08': {
			version: 1,
			storyId: 'CHAT-08',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-08-main', title: 'CHAT-08 — Share a Chat & Public Snapshot', frameIds: ['chat-08-dialog', 'chat-08-public', 'chat-08-report', 'chat-08-mobile'] },
			],
			frames: [
				{ id: 'chat-08-dialog', name: '1 · Share dialog (Mask & files)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Configure expiry, hide amounts/names, and include files.', captures: cap('CHAT-08/share-dialog') },
				{ id: 'chat-08-public', name: '2 · Public shared page', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', caption: 'Owner view counter banner, readable messages, and shared file chips.', captures: cap('CHAT-08/shared-public') },
				{ id: 'chat-08-report', name: '3 · Report shared page', x: 2840, y: 0, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', caption: 'Inline abuse/privacy report dialog on /shared/[token].', captures: cap('CHAT-08/shared-report') },
				{ id: 'chat-08-mobile', name: 'Mobile · Public shared page', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/shared/qa-share-token', caption: '390px mobile shared chat view.', captures: cap('CHAT-08/shared-mobile') },
			],
			edges: [
				{ id: 'chat-08-e1', fromFrameId: 'chat-08-dialog', toFrameId: 'chat-08-public', fromSide: 'right', toSide: 'left', label: 'Open shared link', kind: 'happy' },
				{ id: 'chat-08-e2', fromFrameId: 'chat-08-public', toFrameId: 'chat-08-report', fromSide: 'right', toSide: 'left', label: 'Report page', kind: 'error' },
				{ id: 'chat-08-e3', fromFrameId: 'chat-08-public', toFrameId: 'chat-08-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-09': {
			version: 1,
			storyId: 'CHAT-09',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-09-main', title: 'CHAT-09 — Specialist Crew Handoffs', frameIds: ['chat-09-group', 'chat-09-mobile'] },
			],
			frames: [
				{ id: 'chat-09-group', name: '1 · Dana & Koda specialist turns', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, caption: 'Specialist mascots answer sequentially with distinct identities.', captures: cap('CHAT-06/chat-group-desktop') },
				{ id: 'chat-09-mobile', name: '2 · Mobile specialist replies', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, caption: '390px mobile specialist thread.', captures: cap('CHAT-06/chat-group-mobile') },
			],
			edges: [
				{ id: 'chat-09-e1', fromFrameId: 'chat-09-group', toFrameId: 'chat-09-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-10': {
			version: 1,
			storyId: 'CHAT-10',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-10-main', title: 'CHAT-10 — Artifact & File Responses', frameIds: ['chat-10-chat', 'chat-10-shared'] },
			],
			frames: [
				{ id: 'chat-10-chat', name: '1 · Reply with generated file', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Crew attaches summary files directly inside the reply.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-10-shared', name: '2 · Downloadable crew files', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', caption: 'Made-by-crew CSV and PDF artifacts with clean size/page metadata.', captures: cap('CHAT-08/shared-public') },
			],
			edges: [
				{ id: 'chat-10-e1', fromFrameId: 'chat-10-chat', toFrameId: 'chat-10-shared', fromSide: 'right', toSide: 'left', label: 'Share with files', kind: 'happy' },
			],
		},
		'CHAT-11': {
			version: 1,
			storyId: 'CHAT-11',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-11-main', title: 'CHAT-11 — Honest Failures & Recovery', frameIds: ['chat-11-offline', 'chat-11-retry'] },
			],
			frames: [
				{ id: 'chat-11-offline', name: '1 · Plain-language network notice', x: 0, y: 0, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Zero raw HTTP status codes — clear human message with draft intact.', captures: cap('CHAT-07/chat-offline-desktop') },
				{ id: 'chat-11-retry', name: '2 · Retry with another model', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, caption: 'Recover immediately via Retry or Try another model.', captures: cap('CHAT-05/chat-regen') },
			],
			edges: [
				{ id: 'chat-11-e1', fromFrameId: 'chat-11-offline', toFrameId: 'chat-11-retry', fromSide: 'right', toSide: 'left', label: 'Reconnect & retry', kind: 'happy' },
			],
		},
		'APPS-01': {
			version: 1,
			storyId: 'APPS-01',
			route: '/(app)/projects',
			capturedAt,
			sections: [
				{ id: 'apps-01-main', title: 'APPS-01 — Apps Hub', frameIds: ['apps-01-desktop', 'apps-01-mobile'] },
			],
			frames: [
				{ id: 'apps-01-desktop', name: '1 · Apps list (Desktop)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', caption: 'Unified v4 Apps Hub on AppShell with simplified ProjectCard grid and filter controls.', captures: cap('APPS-01/apps-desktop') },
				{ id: 'apps-01-mobile', name: '2 · Apps list (Mobile 390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects', caption: '390px mobile Apps Hub with slide-push drawer and adaptive full-width card actions.', captures: cap('APPS-01/apps-mobile') },
			],
			edges: [
				{ id: 'apps-01-e1', fromFrameId: 'apps-01-desktop', toFrameId: 'apps-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'APPS-02': {
			version: 1,
			storyId: 'APPS-02',
			route: '/(app)/projects',
			capturedAt,
			sections: [
				{ id: 'apps-02-main', title: 'APPS-02 — Create or Import App', frameIds: ['apps-02-hub', 'apps-02-create'] },
			],
			frames: [
				{ id: 'apps-02-hub', name: '1 · Apps Hub entry', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', caption: 'Create new app entry directly from the sidebar or hub header.', captures: cap('APPS-01/apps-desktop') },
				{ id: 'apps-02-create', name: '2 · Create / import dialog', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', caption: 'Modal dialog for starting a new app or importing from GitHub.', captures: cap('APPS-02/apps-create') },
			],
			edges: [
				{ id: 'apps-02-e1', fromFrameId: 'apps-02-hub', toFrameId: 'apps-02-create', fromSide: 'right', toSide: 'left', label: 'Create new app', kind: 'happy' },
			],
		},
		'APPS-03': {
			version: 1,
			storyId: 'APPS-03',
			route: '/(app)/projects',
			capturedAt,
			sections: [
				{ id: 'apps-03-main', title: 'APPS-03 — Manage an App', frameIds: ['apps-03-hub', 'apps-03-domain'] },
			],
			frames: [
				{ id: 'apps-03-hub', name: '1 · App cards & actions', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', caption: 'Open workspace, export, or manage app settings from each ProjectCard.', captures: cap('APPS-01/apps-desktop') },
				{ id: 'apps-03-domain', name: '2 · App settings & domain', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Configure subdomain, custom domains, and workspace settings inline.', captures: cap('BUILD-06/panel-domain') },
			],
			edges: [
				{ id: 'apps-03-e1', fromFrameId: 'apps-03-hub', toFrameId: 'apps-03-domain', fromSide: 'right', toSide: 'left', label: 'Manage app', kind: 'happy' },
			],
		},
		'APPS-04': {
			version: 1,
			storyId: 'APPS-04',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'apps-04-main', title: 'APPS-04 — Traffic, Analytics & Usage', frameIds: ['apps-04-analytics', 'apps-04-seo'] },
			],
			frames: [
				{ id: 'apps-04-analytics', name: '1 · App Analytics', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'KPI cards, 1:1 responsive SVG chart with Chart/Table toggle, and top pages/referrers.', captures: cap('APPS-04/panel-analytics') },
				{ id: 'apps-04-seo', name: '2 · SEO Audit health', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Score rings, grouped checks, and Ask Koda quick fixes.', captures: cap('BUILD-06/panel-seo') },
			],
			edges: [
				{ id: 'apps-04-e1', fromFrameId: 'apps-04-analytics', toFrameId: 'apps-04-seo', fromSide: 'right', toSide: 'left', label: 'Inspect SEO audit', kind: 'branch' },
			],
		},
		'BUILD-01': {
			version: 1,
			storyId: 'BUILD-01',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-01-main', title: 'BUILD-01 — Build Workspace & Live Preview', frameIds: ['build-01-desktop', 'build-01-mobile', 'build-01-mobile-preview'] },
			],
			frames: [
				{ id: 'build-01-desktop', name: '1 · Build Workspace (Desktop)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Unified v4 AppShell + collapsible Chat Pane with Aura composer + full-bleed Preview stage.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'build-01-mobile', name: '2 · Build Workspace (Mobile 390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: '2-row mobile PreviewBar with Chat | Stage toggle, Tools bottom sheet, and Publish CTA.', captures: cap('BUILD-01/workspace-mobile') },
				{ id: 'build-01-mobile-preview', name: '3 · Preview (Mobile 390px)', x: 1960, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Edge-to-edge preview with a one-row address bar and the composer behind a floating pencil.', captures: cap('BUILD-01/preview-mobile') },
			],
			edges: [
				{ id: 'build-01-e1', fromFrameId: 'build-01-desktop', toFrameId: 'build-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
				{ id: 'build-01-e2', fromFrameId: 'build-01-mobile', toFrameId: 'build-01-mobile-preview', fromSide: 'right', toSide: 'left', label: 'Tap Preview', kind: 'happy' },
			],
		},
		'BUILD-02': {
			version: 1,
			storyId: 'BUILD-02',
			route: '/(app)/chat/[id]/design',
			capturedAt,
			sections: [
				{ id: 'build-02-main', title: 'BUILD-02 — Design with Sora', frameIds: ['build-02-desktop', 'build-02-mobile'] },
			],
			frames: [
				{ id: 'build-02-desktop', name: '1 · Design Studio (Desktop)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${BUILD_WEB_SESSION_ID}/design`, caption: 'Interactive artboard gallery with clickable preview cards and Sora design controls.', captures: cap('BUILD-02/design-desktop') },
				{ id: 'build-02-mobile', name: '2 · Design Studio (Mobile 390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${BUILD_WEB_SESSION_ID}/design`, caption: '390px responsive Sora design review and approval.', captures: cap('BUILD-02/design-mobile') },
			],
			edges: [
				{ id: 'build-02-e1', fromFrameId: 'build-02-desktop', toFrameId: 'build-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-03': {
			version: 1,
			storyId: 'BUILD-03',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-03-main', title: 'BUILD-03 — Deck Studio', frameIds: ['build-03-desktop'] },
			],
			frames: [
				{ id: 'build-03-desktop', name: '1 · Pitch deck studio', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_DECK_PROJECT_ID}`, caption: 'Slide review, speaker notes, and export inside the unified v4 Build Workspace.', captures: cap('BUILD-03/deck-desktop') },
			],
			edges: [],
		},
		'BUILD-04': {
			version: 1,
			storyId: 'BUILD-04',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-04-main', title: 'BUILD-04 — Video Studio', frameIds: ['build-04-desktop'] },
			],
			frames: [
				{ id: 'build-04-desktop', name: '1 · Video timeline studio', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_VIDEO_PROJECT_ID}`, caption: 'Scene timeline playback, preview canvas, and render export.', captures: cap('BUILD-04/video-desktop') },
			],
			edges: [],
		},
		'BUILD-05': {
			version: 1,
			storyId: 'BUILD-05',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-05-main', title: 'BUILD-05 — Code Browser & Console', frameIds: ['build-05-desktop', 'build-05-mobile'] },
			],
			frames: [
				{ id: 'build-05-desktop', name: '1 · Code view with line Ask Koda & Console', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'File tree, hover line Ask Koda cursor pill, and Code-only collapsible Console dock.', captures: cap('BUILD-05/code-desktop') },
				{ id: 'build-05-mobile', name: '2 · Code view (Mobile 390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: '390px mobile Code browser with file picker and touch-safe editing.', captures: cap('BUILD-05/code-mobile') },
			],
			edges: [
				{ id: 'build-05-e1', fromFrameId: 'build-05-desktop', toFrameId: 'build-05-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-06': {
			version: 1,
			storyId: 'BUILD-06',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-06-main', title: 'BUILD-06 — App Tools, Data & Nomi Crew', frameIds: ['build-06-branding', 'build-06-seo', 'build-06-domain', 'build-06-database', 'build-06-skills'] },
			],
			frames: [
				{ id: 'build-06-branding', name: '1 · Branding', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Unified Tabs primitive for Browser tab, Social media, and Built with Nomi badge.', captures: cap('BUILD-06/panel-branding') },
				{ id: 'build-06-seo', name: '2 · SEO Audit', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Unified Tabs + score rings + grouped audit checks with Autopilot RadioGroup.', captures: cap('BUILD-06/panel-seo') },
				{ id: 'build-06-domain', name: '3 · Domain & DNS', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Subdomain rename, custom domain DNS records, and calm warning pills.', captures: cap('BUILD-06/panel-domain') },
				{ id: 'build-06-database', name: '4 · Database Studio', x: 0, y: 940, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Inline tables, schema browser, and query inspection.', captures: cap('BUILD-06/panel-database') },
				{ id: 'build-06-skills', name: '5 · Agent Skills', x: 1420, y: 940, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Per-agent app skills with starter templates and instant enable switches.', captures: cap('BUILD-06/panel-skills') },
			],
			edges: [
				{ id: 'build-06-e1', fromFrameId: 'build-06-branding', toFrameId: 'build-06-seo', fromSide: 'right', toSide: 'left', label: 'App menu', kind: 'branch' },
				{ id: 'build-06-e2', fromFrameId: 'build-06-seo', toFrameId: 'build-06-domain', fromSide: 'right', toSide: 'left', label: 'Domain setup', kind: 'branch' },
				{ id: 'build-06-e3', fromFrameId: 'build-06-branding', toFrameId: 'build-06-database', fromSide: 'bottom', toSide: 'top', label: 'Advanced menu', kind: 'branch' },
				{ id: 'build-06-e4', fromFrameId: 'build-06-database', toFrameId: 'build-06-skills', fromSide: 'right', toSide: 'left', label: 'Nomi Crew menu', kind: 'branch' },
			],
		},
		'BUILD-07': {
			version: 1,
			storyId: 'BUILD-07',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-07-main', title: 'BUILD-07 — Publish, Rollback & Export', frameIds: ['build-07-publish', 'build-07-deployments', 'build-07-preparing', 'build-07-preparing-mobile', 'build-07-unreachable', 'build-07-loading-mobile', 'build-07-steps', 'build-07-steps-mobile', 'build-07-hosting', 'build-07-hosting-mobile', 'build-07-failed', 'build-07-failed-mobile'] },
			],
			frames: [
				{ id: 'build-07-publish', name: '1 · Confirm Publish dialog', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Review change summary and publish live with one click.', captures: cap('BUILD-07/publish-dialog') },
				{ id: 'build-07-deployments', name: '2 · Deployments & Rollback', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Version timeline with live marker and one-click rollback.', captures: cap('BUILD-07/panel-deployments') },
				{ id: 'build-07-preparing', name: '3 · Getting ready to publish', x: 0, y: 940, width: 1280, height: 800, state: 'loading', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'The backend is woken and the database updated before the app goes live.', captures: { dark: 'docs/ux/flows/captures/BUILD-07/publish-preparing-dark.webp', light: 'docs/ux/flows/captures/BUILD-07/publish-preparing-light.webp' } },
				{ id: 'build-07-preparing-mobile', name: '4 · Getting ready on a phone', x: 1420, y: 940, width: 390, height: 844, state: 'loading', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'The backend is woken and the database updated before the app goes live.', captures: { dark: 'docs/ux/flows/captures/BUILD-07/publish-preparing-mobile-dark.webp', light: 'docs/ux/flows/captures/BUILD-07/publish-preparing-mobile-light.webp' } },
				{ id: 'build-07-unreachable', name: '5 · Deployments couldn’t load', x: 0, y: 1880, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Nomi keeps trying by itself, and Retry asks at once.', captures: cap('BUILD-07/deployments-unreachable') },
				{ id: 'build-07-loading-mobile', name: '6 · Checking on a phone', x: 1420, y: 1880, width: 390, height: 844, state: 'loading', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Publish is there from the start, and turns on once its state is known.', captures: cap('BUILD-07/publish-loading-mobile') },
				{ id: 'build-07-steps', name: '7 · Publishing, step by step', x: 2840, y: 940, width: 1280, height: 800, state: 'loading', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Each step in plain words, with the one it is at.', captures: cap('BUILD-07/publish-steps') },
				{ id: 'build-07-steps-mobile', name: '8 · Steps on a phone', x: 4260, y: 940, width: 390, height: 844, state: 'loading', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'The same steps in the Deployments sheet.', captures: cap('BUILD-07/publish-steps-mobile') },
				{ id: 'build-07-failed', name: '11 · A publish that failed', x: 2840, y: 1880, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'It stays in the chat where it happened, and newer messages come below it.', captures: cap('BUILD-07/publish-failed') },
				{ id: 'build-07-failed-mobile', name: '12 · A failed publish on a phone', x: 4260, y: 1880, width: 390, height: 844, state: 'error', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'It scrolls away with the rest of the chat.', captures: cap('BUILD-07/publish-failed-mobile') },
				{ id: 'build-07-hosting', name: '9 · Hosting map', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'The app with its domain, its Relay and the functions, each with region and address.', captures: cap('BUILD-07/panel-hosting') },
				{ id: 'build-07-hosting-mobile', name: '10 · Hosting on a phone', x: 4260, y: 0, width: 390, height: 844, state: 'populated', viewport: 'mobile', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'The same map from top to bottom.', captures: cap('BUILD-07/panel-hosting-mobile') },
			],
			edges: [
				{ id: 'build-07-e1', fromFrameId: 'build-07-publish', toFrameId: 'build-07-deployments', fromSide: 'right', toSide: 'left', label: 'View history', kind: 'happy' },
				{ id: 'build-07-e2', fromFrameId: 'build-07-publish', toFrameId: 'build-07-preparing', fromSide: 'bottom', toSide: 'top', label: 'Publish', kind: 'happy' },
				{ id: 'build-07-e4', fromFrameId: 'build-07-deployments', toFrameId: 'build-07-hosting', fromSide: 'right', toSide: 'left', label: 'See where it runs', kind: 'branch' },
				{ id: 'build-07-e3', fromFrameId: 'build-07-preparing', toFrameId: 'build-07-unreachable', fromSide: 'bottom', toSide: 'top', label: 'Can’t be read', kind: 'branch' },
				{ id: 'build-07-e5', fromFrameId: 'build-07-steps', toFrameId: 'build-07-failed', fromSide: 'bottom', toSide: 'top', label: 'It fails', kind: 'branch' },
			],
		},
		'BUILD-08': {
			version: 1,
			storyId: 'BUILD-08',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-08-main', title: 'BUILD-08 — Teammate Presence & Cursors', frameIds: ['build-08-presence', 'build-08-code'] },
			],
			frames: [
				{ id: 'build-08-presence', name: '1 · PresenceStrip in topbar', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Live teammate avatars (SW, YO) with follow popover in PreviewBar.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'build-08-code', name: '2 · Shared Code view', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Collaborate across files with line-level Ask Koda and live cursors.', captures: cap('BUILD-05/code-desktop') },
			],
			edges: [
				{ id: 'build-08-e1', fromFrameId: 'build-08-presence', toFrameId: 'build-08-code', fromSide: 'right', toSide: 'left', label: 'Switch to Code', kind: 'branch' },
			],
		},
		'BUILD-09': {
			version: 1,
			storyId: 'BUILD-09',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-09-main', title: 'BUILD-09 — Turn Queue & Publish Requests', frameIds: ['build-09-workspace', 'build-09-publish'] },
			],
			frames: [
				{ id: 'build-09-workspace', name: '1 · Collaborative chat & queue', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Shared Build Workspace chat with Koda turn coordination.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'build-09-publish', name: '2 · Publish approval flow', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/projects/${BUILD_WEB_PROJECT_ID}`, caption: 'Review and approve publish changes with teammates.', captures: cap('BUILD-07/publish-dialog') },
			],
			edges: [
				{ id: 'build-09-e1', fromFrameId: 'build-09-workspace', toFrameId: 'build-09-publish', fromSide: 'right', toSide: 'left', label: 'Request publish', kind: 'happy' },
			],
		},
	};
}

function parseStoryMarkdown(file) {
	const text = readFileSync(join(flowsDir, file), 'utf8');
	const head = text.match(/^# ([A-Z]+-\d{2}) — (.+)$/m);
	const field = (name) => {
		const m = text.match(new RegExp(`^- \\*\\*${name}:\\*\\*\\s*(.+)$`, 'm'));
		return m ? m[1].trim() : '';
	};
	const routes = [...field('Routes').matchAll(/`(\/[^`]*)`/g)].map((m) => m[1]);
	const sections = {};
	for (const part of text.split(/^## /m).slice(1)) {
		const [heading, ...rest] = part.split('\n');
		sections[heading.trim()] = rest.join('\n').trim();
	}
	const happyPath = (sections['Happy path'] ?? '')
		.split('\n')
		.map((l) => l.replace(/^\s*(?:[-*]|\d+\.)\s+/, '').trim())
		.filter((l) => l && !/^not designed/i.test(l));
	const states = [...(sections.States ?? '').matchAll(/^\|\s*\*\*([^*]+)\*\*\s*\|\s*([^|]+)\|/gm)].map((m) => ({
		name: m[1].trim(),
		behaviour: m[2].trim(),
	}));
	return {
		file,
		id: head?.[1] ?? '',
		title: head?.[2]?.trim() ?? '',
		routes: routes.length ? routes : ['/'],
		previewUrl: field('Preview').replace(/`/g, '') || null,
		happyPath,
		states,
	};
}

function linkFlowField(mdPath, flowRel) {
	const text = readFileSync(mdPath, 'utf8');
	let next = text;
	if (/^- \*\*Pen:\*\*/m.test(next)) {
		next = next.replace(/^- \*\*Pen:\*\*.+$/m, `- **Flow:** \`${flowRel}\``);
	} else if (/^- \*\*Flow:\*\*/m.test(next)) {
		next = next.replace(/^- \*\*Flow:\*\*.+$/m, `- **Flow:** \`${flowRel}\``);
	} else {
		next = next.replace(/^- \*\*Preview:\*\*.*$/m, (line) => `${line}\n- **Flow:** \`${flowRel}\``);
	}
	if (next !== text) writeFileSync(mdPath, next);
}

async function main() {
	const args = process.argv.slice(2);
	const filterIdx = args.indexOf('--story');
	const onlyStory = filterIdx >= 0 ? (args[filterIdx + 1] ?? '').toUpperCase() : null;
	const prefixesIdx = args.indexOf('--prefixes');
	const onlyPrefixes =
		prefixesIdx >= 0
			? (args[prefixesIdx + 1] ?? '')
					.split(',')
					.map((p) => p.trim().toUpperCase())
					.filter(Boolean)
			: null;

	const matchesFilter = (id) => {
		if (onlyStory) return id === onlyStory;
		if (onlyPrefixes && onlyPrefixes.length > 0) return onlyPrefixes.some((p) => id.startsWith(p));
		return true;
	};

	mkdirSync(capturesRoot, { recursive: true });
	const stubServer = await startBuildStubApi();
	const apiServer = await startMockApi();
	const webServer = await startWebServer();
	const browser = await chromium.launch();

	try {
		const specs = CAPTURE_SPECS.filter((s) => matchesFilter(s.key.split('/')[0]));

		for (const spec of specs) {
			for (const theme of ['dark', 'light']) {
				spec.before?.();
				const { context, page } = await openContext(browser, {
					width: spec.width,
					height: spec.height,
					theme,
					auth: spec.auth,
					extraCookies: spec.extraCookies,
				});
				try {
					await page.goto(`${WEB_ORIGIN}${spec.path}`, { waitUntil: 'networkidle' });
					await page.waitForTimeout(320);
					if (spec.act) await spec.act(page, context);
					const inspectItems = await captureInspectElements(page, spec.width, spec.height);
					const outPath = join(capturesRoot, `${spec.key}-${theme}.webp`);
					const inspectPath = join(capturesRoot, `${spec.key}-${theme}.inspect.json`);
					await saveWebpScreenshot(page, outPath);
					writeFileSync(inspectPath, `${JSON.stringify(inspectItems)}\n`);
					console.log(`Captured ${spec.key}-${theme}.webp (${inspectItems.length} inspect elements)`);
				} finally {
					await context.close();
					spec.after?.();
				}
			}
		}

		const capturedAt = new Date().toISOString();
		const capturedManifests = buildCapturedManifests(capturedAt);
		const mdFiles = readdirSync(flowsDir)
			.filter((f) => f.endsWith('.md') && !f.startsWith('_'))
			.sort();

		let written = 0;
		for (const file of mdFiles) {
			const story = parseStoryMarkdown(file);
			if (!story.id) continue;
			if (!matchesFilter(story.id)) continue;
			const flowFile = file.replace(/\.md$/, '.flow.json');
			const flowRel = `docs/ux/flows/${flowFile}`;
			const flowAbs = join(flowsDir, flowFile);

			if (capturedManifests[story.id]) {
				writeFileSync(flowAbs, `${JSON.stringify(capturedManifests[story.id], null, 2)}\n`);
				written += 1;
			} else if (!existsSync(flowAbs)) {
				const starter = buildStarterFlow({
					id: story.id,
					title: story.title,
					routes: story.routes,
					previewUrl: story.previewUrl && story.previewUrl !== 'none yet' ? story.previewUrl : null,
					happyPath: story.happyPath,
					states: story.states,
				});
				writeFileSync(flowAbs, `${JSON.stringify(starter, null, 2)}\n`);
				written += 1;
			}
			linkFlowField(join(flowsDir, file), flowRel);
		}
		console.log(`Updated ${written} .flow.json manifests and linked all story docs.`);
	} finally {
		await browser.close();
		webServer.kill('SIGTERM');
		apiServer.close();
		stubServer.kill('SIGTERM');
	}
}

await main();
