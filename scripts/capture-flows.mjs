#!/usr/bin/env node
import { createServer } from 'node:http';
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
const PROJ_SESSION_ID = 's-proj-1';
const DECK_SESSION_ID = 's-deck-1';
const VIDEO_SESSION_ID = 's-video-1';
const MSG_USER = '22222222-2222-4222-8222-222222222222';
const MSG_REPLY = '33333333-3333-4333-8333-333333333333';
const SHARE_ID = '44444444-4444-4444-8444-444444444444';
const FILE_ID = '55555555-5555-4555-8555-555555555555';

const DESIGN_TOKEN_1 = 'a'.repeat(64);
const DESIGN_TOKEN_2 = 'b'.repeat(64);
const DESIGN_TOKEN_3 = 'c'.repeat(64);
const DECK_TOKEN = 'd'.repeat(64);
const VIDEO_TOKEN = '9'.repeat(64);
const UNSUB_TOKEN = 'e'.repeat(64);
const VERIFY_TOKEN = 'f'.repeat(64);

const API_PORT = 4391;
const WEB_PORT = 4392;
const WEB_ORIGIN = `http://127.0.0.1:${WEB_PORT}`;
const API_ORIGIN = `http://127.0.0.1:${API_PORT}`;

const state = {
	theme: 'dark',
	onboardingNeeded: false,
	challengeExpired: false,
	betaClosed: false,
	playgroundVisitor: false,
	maintenance: false,
	showQueueAndPublishReq: false,
};

const DEMO_POS_HTML = `<!doctype html>
<html lang="id"><head><meta charset="utf-8"/><title>Warung Kopi Bu Siti · Kasir QRIS</title>
<style>
  *{box-sizing:border-box;font-family:system-ui,-apple-system,sans-serif}
  body{margin:0;padding:20px;background:#0f1216;color:#f4f6f8}
  .top{display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;padding-bottom:12px;border-bottom:1px solid rgba(255,255,255,.1)}
  .badge{background:rgba(34,197,94,.16);color:#4ade80;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600}
  .grid{display:grid;grid-template-columns:1.4fr 1fr;gap:16px}
  .items{display:grid;grid-template-columns:repeat(2,1fr);gap:10px}
  .card{background:#181c22;border:1px solid rgba(255,255,255,.09);border-radius:12px;padding:12px}
  .price{color:#4ade80;font-weight:600;font-size:14px;margin-top:4px}
  .cart{background:#181c22;border:1px solid rgba(255,255,255,.1);border-radius:12px;padding:14px;display:flex;flex-direction:column;gap:10px}
  .row{display:flex;justify-content:space-between;font-size:13px;color:#cbd5e1}
  .tot{display:flex;justify-content:space-between;font-weight:700;font-size:16px;padding-top:10px;border-top:1px solid rgba(255,255,255,.1)}
  .btn{background:#22c55e;color:#052e16;border:0;border-radius:10px;padding:11px;font-weight:700;font-size:14px}
</style></head>
<body>
  <div class="top">
    <div><strong>Warung Kopi Bu Siti</strong><div style="font-size:12px;color:#94a3b8">Cabang Braga · Kasir Harian v3</div></div>
    <span class="badge">● QRIS Aktif · Hari ini Rp 1.485.000</span>
  </div>
  <div class="grid">
    <div class="items">
      <div class="card"><div><strong>Es Kopi Susu Gula Aren</strong></div><div class="price">Rp 24.000</div></div>
      <div class="card"><div><strong>Matcha Oat Latte</strong></div><div class="price">Rp 32.000</div></div>
      <div class="card"><div><strong>Americano Arabika Gayo</strong></div><div class="price">Rp 22.000</div></div>
      <div class="card"><div><strong>Pisang Goreng Keju</strong></div><div class="price">Rp 18.000</div></div>
    </div>
    <div class="cart">
      <strong>Pesanan #042 · Meja 3</strong>
      <div class="row"><span>2× Es Kopi Susu Gula Aren</span><span>Rp 48.000</span></div>
      <div class="row"><span>1× Matcha Oat Latte</span><span>Rp 32.000</span></div>
      <div class="row"><span>1× Pisang Goreng Keju</span><span>Rp 18.000</span></div>
      <div class="tot"><span>Total</span><span>Rp 98.000</span></div>
      <button class="btn">Bayar dengan QRIS →</button>
    </div>
  </div>
</body></html>`;

const DEMO_DECK_HTML = `<!doctype html>
<html lang="id"><head><meta charset="utf-8"/><title>Deck Promo Kopi Susu</title>
<style>
  body{margin:0;background:#131110;color:#faf6f0;font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;min-height:100vh;padding:32px}
  section.slide{max-width:760px;width:100%;background:#1e1916;border:1px solid rgba(245,158,11,.28);border-radius:20px;padding:40px}
  h1{margin:0 0 12px;font-size:34px;color:#fbbf24}
  p{font-size:17px;line-height:1.55;color:#e7e0d6}
  .notes{display:none}
  .kpis{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;margin-top:24px}
  .kpi{background:rgba(255,255,255,.05);padding:14px;border-radius:12px}
</style></head>
<body>
  <section class="slide">
    <h1>Warung Kopi Bu Siti · Ekspansi 2027</h1>
    <p>Kopi arabika lokal sangrai segar dengan pembayaran QRIS instan &amp; langganan kantor.</p>
    <div class="kpis">
      <div class="kpi"><strong>34%</strong><div>Margin bersih</div></div>
      <div class="kpi"><strong>420+</strong><div>Cup per hari</div></div>
      <div class="kpi"><strong>Rp 24rb</strong><div>Harga favorit</div></div>
    </div>
    <aside class="notes">Buka presentasi dengan pertumbuhan cabang Braga bulan Oktober.</aside>
  </section>
  <section class="slide">
    <h2>Menu Andalan &amp; Paket Kantor</h2>
    <aside class="notes">Tunjukkan paket langganan pagi untuk tim 10–30 orang.</aside>
  </section>
  <section class="slide">
    <h2>Proyeksi Pendapatan Kuartal I</h2>
    <aside class="notes">Target Rp 45 juta/bulan dari 2 gerai dan pesanan online.</aside>
  </section>
</body></html>`;

const DEMO_VIDEO_HTML = `<!doctype html>
<html lang="id"><head><meta charset="utf-8"/><title>Reel Launching Kopi Gula Aren</title>
<style>
  body{margin:0;background:radial-gradient(circle at 30% 25%,#3b2314,#0d0b0a 72%);color:#fff7ed;font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;min-height:100vh}
  .frame{text-align:center;padding:36px;border-radius:20px;border:1px solid rgba(251,191,36,.3);background:rgba(0,0,0,.38)}
  .pill{display:inline-block;padding:4px 12px;border-radius:999px;background:#f59e0b;color:#1c1917;font-weight:700;font-size:12px;margin-bottom:12px}
  h1{margin:0 0 8px;font-size:32px}
  p{margin:0;color:#fed7aa;font-size:15px}
</style></head>
<body>
  <div data-composition-id="kopi-launch" data-duration="12" data-width="1920" data-height="1080" data-fps="30">
    <div data-composition-src="scene-1.html" data-composition-id="scene-1" data-name="1 · Espresso Pour" data-start="0" data-duration="4" data-notes="Shot close-up ekstraksi espresso Gayo."></div>
    <div data-composition-src="scene-2.html" data-composition-id="scene-2" data-name="2 · Gula Aren Swirl" data-start="4" data-duration="4" data-notes="Susu segar bertemu gula aren organik."></div>
    <div data-composition-src="scene-3.html" data-composition-id="scene-3" data-name="3 · Promo Rp 19.000" data-start="8" data-duration="4" data-notes="CTA pesan via QRIS di Warung Kopi Bu Siti."></div>
  </div>
  <div class="frame">
    <span class="pill">SCENE 1 · 00:00 / 00:12 · 1080p 30fps</span>
    <h1>Es Kopi Susu Gula Aren</h1>
    <p>Sangrai pagi ini di Braga · Promo Launching Rp 19.000</p>
  </div>
</body></html>`;

const PROJECT_FILES = {
	'index.html': DEMO_POS_HTML,
	'src/routes/+page.svelte': `<script lang="ts">\n\tlet cart = $state([{ name: 'Es Kopi Susu Gula Aren', qty: 2, price: 24000 }]);\n\tconst total = $derived(cart.reduce((s, i) => s + i.qty * i.price, 0));\n</script>\n\n<main class="pos-shell">\n\t<h1>Warung Kopi Bu Siti</h1>\n\t<p>Total: Rp {total.toLocaleString('id-ID')}</p>\n</main>\n`,
	'src/lib/qris.ts': `export async function createQrisCharge(orderId: string, amountIdr: number) {\n\treturn { orderId, amountIdr, qrString: '00020101021226590014ID.WARUNGKOPI.WWW', expiresInSec: 300 };\n}\n`,
	'relay/schema.sql': `create table public.orders (\n  id uuid primary key default gen_random_uuid(),\n  table_no text not null,\n  total_idr integer not null,\n  status text not null default 'paid',\n  created_at timestamptz not null default now()\n);\n`,
};

function startMockApi() {
	const server = createServer((req, res) => {
		const url = new URL(req.url || '/', 'http://127.0.0.1');
		const path = url.pathname;
		const json = (data, status = 200) => {
			res.writeHead(status, { 'content-type': 'application/json; charset=utf-8' });
			res.end(JSON.stringify(data));
		};
		const html = (markup, status = 200) => {
			res.writeHead(status, { 'content-type': 'text/html; charset=utf-8' });
			res.end(markup);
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
		if (path === '/demo-app/warung-kopi' || path.startsWith('/api/projects/p1/preview')) {
			return html(DEMO_POS_HTML);
		}
		if (path === '/api/maintenance') {
			return json({
				enabled: state.maintenance,
				message: state.maintenance
					? 'We are upgrading Nomi database and build sandboxes. Live published apps continue running normally.'
					: null,
				until: state.maintenance ? '2026-12-20T16:30:00Z' : null,
			});
		}
		if (path === '/api/waitlist/status') {
			return json({
				open: true,
				closed_message: '',
				launch_date: '2027-02-07',
				beta: state.betaClosed ? 'closed' : 'open',
			});
		}
		if (path === '/api/waitlist/verify' && req.method === 'POST') {
			return json({
				email: 'budi@warungkopi.id',
				already_verified: false,
				referral_code: 'WARUNG88',
				display_name: 'Budi · Warung Kopi',
				verified_referrals: 6,
				pending_referrals: 2,
				rank: 5,
				reward_tokens: 2_000_000,
				disqualified: false,
				total_participants: 1420,
				leaderboard: [
					{ rank: 1, display_name: 'Siti · Kopi Braga', verified_referrals: 28, reward_tokens: 100_000_000, is_viewer: false },
					{ rank: 2, display_name: 'Raka · Studio Kemang', verified_referrals: 19, reward_tokens: 50_000_000, is_viewer: false },
					{ rank: 3, display_name: 'Ayu · Batik Solo', verified_referrals: 14, reward_tokens: 10_000_000, is_viewer: false },
					{ rank: 4, display_name: 'Damar · Klinik Sehat', verified_referrals: 8, reward_tokens: 2_000_000, is_viewer: false },
					{ rank: 5, display_name: 'Budi · Warung Kopi', verified_referrals: 6, reward_tokens: 2_000_000, is_viewer: true },
				],
			});
		}
		if (path.startsWith('/api/waitlist/referrer/')) {
			return json({ valid: true, display_name: 'Siti Rahma' });
		}
		if (path === '/api/playground/status') {
			return json({
				open: true,
				full: false,
				used_tokens: 140_000,
				budget_tokens: 5_000_000,
				model: 'Gemini 2.5 Flash',
				keep_days: 7,
			});
		}
		if (path === '/api/platform/access' || path === '/api/me/access') {
			return json({
				beta: state.betaClosed ? 'closed' : 'open',
				playground: state.playgroundVisitor,
				blocked: state.betaClosed,
				launch_date: '2027-02-07',
				story: { apps_built: 14, builders: 1280, chats: 86 },
			});
		}
		if (path === '/api/auth/providers' || path === '/api/auth/google/available') {
			return json({ available: true, google: true, password: true });
		}
		if (path === '/api/auth/google') {
			return json({ configured: true, password: true, google_email: 'budi@warungkopi.id' });
		}
		if (path === '/api/release-notes/unread') return json({ notes: [] });
		if (path === '/api/devices') {
			if (req.method === 'POST') return res.writeHead(204).end();
			return json([
				{
					id: 'dev-1',
					platform: 'web',
					name: 'Chrome on MacBook Air',
					brand: 'Apple',
					model: 'MacBook Air',
					os_name: 'macOS',
					os_version: '15.2',
					app_version: '0.1.46',
					presence: 'online',
					last_seen_at: '2026-12-20T08:15:00Z',
					created_at: '2026-12-01T08:00:00Z',
					current: true,
				},
				{
					id: 'dev-2',
					platform: 'ios',
					name: 'iPhone 16 · Nomi iOS',
					brand: 'Apple',
					model: 'iPhone 16',
					os_name: 'iOS',
					os_version: '19.1',
					app_version: '0.1.46',
					presence: 'offline',
					last_seen_at: '2026-12-19T22:10:00Z',
					created_at: '2026-12-05T10:00:00Z',
					current: false,
				},
			]);
		}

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
					{ document: 'terms', current_version: '2026-01', accepted_version: '2026-01', accepted_at: '2026-12-01T08:00:00Z' },
					{ document: 'privacy', current_version: '2026-01', accepted_version: '2026-01', accepted_at: '2026-12-01T08:00:00Z' },
				],
			});
		}
		if (path === '/api/legal/documents') {
			return json([
				{
					slug: 'ketentuan',
					version: '2026-01',
					effective_at: '2026-12-01',
					requires_acceptance: true,
					titles: { id: 'Ketentuan Layanan', en: 'Terms of Service' },
					summaries: {
						id: 'Kode, aplikasi, dan data yang kamu buat di Nomi tetap sepenuhnya milikmu.',
						en: 'Every app, repository, and dataset you build in Nomi belongs to you, with full export anytime.',
					},
				},
				{
					slug: 'privasi',
					version: '2026-01',
					effective_at: '2026-12-01',
					requires_acceptance: true,
					titles: { id: 'Kebijakan Privasi (UU PDP)', en: 'Privacy Policy (UU PDP)' },
					summaries: {
						id: 'Bagaimana Nomi menyimpan memori kru, melindungi data pelanggan, dan mengekspor arsip penuh.',
						en: 'How Nomi stores crew memory, protects workspace data under UU PDP, and exports full archives.',
					},
				},
			]);
		}
		if (path.startsWith('/api/legal/documents/')) {
			const parts = path.replace('/api/legal/documents/', '').split('/');
			const slug = decodeURIComponent(parts[0] || 'ketentuan');
			const ver = parts[2] ? decodeURIComponent(parts[2]) : '2026-01';
			const lang = url.searchParams.get('lang') === 'en' ? 'en' : 'id';
			const isPrivacy = slug === 'privasi';
			return json({
				slug,
				lang,
				version: ver,
				title: isPrivacy ? 'Privacy Policy (UU PDP)' : 'Terms of Service',
				summary: isPrivacy
					? 'Your personal data, crew memories, and UU PDP portability rights explained in plain words.'
					: 'You own the apps and code you build with the Nomi Crew, and can export or leave anytime.',
				body_md: `## 1. Ownership & Code Portability\n\nEverything you build with **Nomi, Rena, Sora, and Koda** remains yours. You can download a complete \`.zip\` archive, push directly to GitHub, or dump your PostgreSQL \`.sql\` data at any time without upgrading.\n\n## 2. Crew Memory & UU PDP Rights\n\nYou can inspect, edit, export, or delete every remembered fact in **Settings → Memory**, and request a full \`nomi-data.zip\` archive under Indonesian UU PDP No. 27/2022.\n\n## 3. Billing in Rupiah & Fair Limits\n\nPlans are priced transparently in **IDR (Rp)** with clear monthly token allowances and zero surprise overage charges.`,
				effective_at: '2026-12-01',
				published_at: '2026-11-25',
				history: [
					{ version: '2026-01', effective_at: '2026-12-01', published_at: '2026-11-25', material: true },
					{ version: '2025-10', effective_at: '2025-10-15', published_at: '2025-10-10', material: false },
				],
			});
		}
		if (path === '/api/email/unsubscribe' && req.method === 'POST') {
			return json({ ok: true, email: 'budi@warungkopi.id' });
		}
		if (path === '/api/account/export') {
			return json({
				status: 'ready',
				created_at: '2026-12-20T06:00:00Z',
				expires_at: '2026-12-27T06:00:00Z',
				size_bytes: 4_820_480,
			});
		}

		if (path === '/api/plans') {
			return json({
				current_plan_id: 'plan-starter',
				monthly_tokens: 1_000_000,
				custom_quota: false,
				override_until: null,
				checkout_available: true,
				plans: [
					{
						id: 'plan-free',
						slug: 'free',
						name: 'Free',
						description: 'Try Nomi with core crew chat and starter apps.',
						monthly_tokens: 150_000,
						card_tone: 'neutral',
						price_label: 'Rp 0',
						price_idr: 0,
						promo_label: null,
						promo_price_label: null,
						promo_price_idr: null,
						promo_ends_at: null,
						is_active: true,
						is_default: true,
						sort_order: 1,
						features: ['Chat with Nomi & core crew', '2 starter apps per month', 'Full .zip & GitHub export'],
					},
					{
						id: 'plan-starter',
						slug: 'starter',
						name: 'Starter',
						description: 'For UMKM builders shipping live apps and custom domains.',
						monthly_tokens: 1_000_000,
						card_tone: 'accent',
						price_label: 'Rp 149.000 / bln',
						price_idr: 149000,
						promo_label: 'Launch offer',
						promo_price_label: 'Rp 99.000 / bln',
						promo_price_idr: 99000,
						promo_ends_at: '2027-03-01T00:00:00Z',
						is_active: true,
						is_default: false,
						sort_order: 2,
						features: ['1M monthly crew tokens', 'Custom crew members', '20 app builds & custom domains', 'Relay Postgres, Auth & Storage'],
					},
					{
						id: 'plan-pro',
						slug: 'pro',
						name: 'Pro',
						description: 'For teams collaborating live with Sora Studio and priority builds.',
						monthly_tokens: 4_000_000,
						card_tone: 'violet',
						price_label: 'Rp 349.000 / bln',
						price_idr: 349000,
						promo_label: null,
						promo_price_label: null,
						promo_price_idr: null,
						promo_ends_at: null,
						is_active: true,
						is_default: false,
						sort_order: 3,
						features: ['Team workspaces up to 10 builders', 'Priority build queue & Sora studios', '4M monthly token pool'],
					},
				],
			});
		}
		if (path === '/api/me/plan') {
			return json({ plan: { name: 'Starter' }, builds: { left: 17 } });
		}
		if (path === '/api/billing/terms') {
			return json([{ months: 12, discount_percent: 20, is_active: true }]);
		}
		if (path === '/api/usage/brief') {
			return json({
				plan: { id: 'plan-starter', name: 'Starter', monthly_tokens: 1_000_000, custom_quota: false },
				month: '2026-12',
				tokens_used: 382_000,
				can_upgrade: true,
			});
		}
		if (path === '/api/usage') {
			const byDay = Array.from({ length: 20 }, (_, i) => ({
				date: `2026-12-${String(i + 1).padStart(2, '0')}`,
				tokens: 9_000 + ((i * 7_300) % 28_000),
				spend_usd: 0.14,
			}));
			return json({
				plan: { id: 'plan-starter', name: 'Starter', card_tone: 'accent', monthly_tokens: 1_000_000, custom_quota: false },
				month: '2026-12',
				current_month: '2026-12',
				timezone: 'Asia/Jakarta',
				tokens_used: 382_000,
				input_tokens: 240_000,
				output_tokens: 142_000,
				cached_input_tokens: 95_000,
				own_key_tokens: 64_000,
				calls: 148,
				spend_usd: 2.85,
				by_day: byDay,
				by_model: [
					{ admin_model_id: 'm1', label: 'Claude Sonnet 4', provider: 'anthropic', model_id: 'claude-sonnet-4', source: 'nomi', tokens: 248_000, calls: 64, spend_usd: 2.15 },
					{ admin_model_id: 'm2', label: 'Gemini 2.5 Flash', provider: 'google', model_id: 'gemini-2.5-flash', source: 'nomi', tokens: 134_000, calls: 72, spend_usd: 0.7 },
					{ admin_model_id: null, label: 'GPT-4.1 (Own key)', provider: 'openai', model_id: 'gpt-4.1', source: 'own_key', tokens: 64_000, calls: 12, spend_usd: 0 },
				],
			});
		}

		if (path === '/api/profile') {
			const activity = Array.from({ length: 30 }, (_, i) => ({
				date: `2026-12-${String((i % 20) + 1).padStart(2, '0')}`,
				tokens: i % 4 === 0 ? 0 : 12_000 + ((i * 5_400) % 34_000),
			}));
			return json({
				display_name: 'Budi Santoso',
				username: 'budi',
				email: 'budi@warungkopi.id',
				avatar_url: null,
				location: 'Bandung, Indonesia',
				joined_at: '2026-11-15T08:00:00Z',
				plan_name: 'Starter',
				show_stats_publicly: true,
				show_crew_publicly: true,
				showcase_project_ids: ['p1'],
				showcase_projects: [
					{
						id: 'p1',
						name: 'Warung Kopi POS',
						description: 'Daily QRIS cashier & profit tracker',
						status: 'ready',
						deploy_url: 'https://warungkopi.apps.nomi.build',
						build_duration_secs: 94,
					},
				],
				stats: {
					lifetime_tokens: 1_420_000,
					peak_day_tokens: 118_000,
					peak_day_date: '2026-12-14',
					longest_task_secs: 185,
					longest_task_name: 'Warung Kopi POS v3 QRIS webhook',
					longest_streak_days: 12,
					longest_streak_range: '4–15 Dec',
					current_streak_days: 9,
					best_streak_target: 14,
				},
				activity,
				top_models: [
					{ label: 'Claude Sonnet 4', tokens: 248_000, percentage: 56 },
					{ label: 'Gemini 2.5 Flash', tokens: 134_000, percentage: 30 },
					{ label: 'GPT-4.1', tokens: 64_000, percentage: 14 },
				],
				crew_usage: [
					{ agent_id: 'coding', name: 'Koda', count: 38, kind: 'projects' },
					{ agent_id: 'planning', name: 'Rena', count: 16, kind: 'projects' },
					{ agent_id: 'design', name: 'Sora', count: 14, kind: 'projects' },
					{ agent_id: 'money', name: 'Dana', count: 22, kind: 'chats' },
				],
			});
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
					{ agent_type: 'chitchat', name: 'Nomi', role: 'Talks with you and routes work', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'planning', name: 'Rena', role: 'Plans scope, milestones and app briefs', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'design', name: 'Sora', role: 'Visual directions, decks and video studio', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'coding', name: 'Koda', role: 'Builds apps, Relay data and fixes code', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'inspector', name: 'Iris', role: 'Inspects live logs, tables and app health', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'money', name: 'Dana', role: 'Transactions, budgets, subscriptions', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'reminders', name: 'Kala', role: 'Reminders and recurring schedules', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'files', name: 'Maya', role: 'Reads PDFs, sheets and makes files', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'workspace', name: 'Tara', role: 'Gmail, Calendar, Docs and Drive', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'health', name: 'Raga', role: 'Workouts and routines via Hevy', is_dynamic: false, enabled: true, state: 'idle', status: '' },
					{ agent_type: 'dyn_kasir', name: 'Kasir Helper', role: 'Daily Warung Kopi reports', is_dynamic: true, shape: 'flower5', tone: 'citrus', is_own: true, enabled: true, state: 'idle', status: '' },
				],
			});
		}

		if (path === '/api/notifications/unread') {
			return json({ unread: 2, latest: null });
		}
		if (path === '/api/notifications') {
			const items = [
				{
					id: 'notif-1',
					kind: 'deploy',
					title: 'Warung Kopi POS v3 is live',
					body: 'Koda published version 3 to warungkopi.apps.nomi.build with QRIS daily export.',
					link: '/projects/p1',
					read: false,
					created_at: '2026-12-20T07:40:00Z',
				},
				{
					id: 'notif-2',
					kind: 'project',
					title: 'Tara awaits approval to send supplier email',
					body: 'Draft to Roastery Malabar (Rp 1.150.000) is ready for your review before sending.',
					link: `/chat/${SESSION_ID}`,
					read: false,
					created_at: '2026-12-20T06:20:00Z',
				},
				{
					id: 'notif-3',
					kind: 'account',
					title: 'Weekly Warung Kopi cashbook summary ready',
					body: 'Dana reconciled 142 transactions: net profit Rp 4.850.000 (+12% vs last week).',
					link: `/chat/${SESSION_ID}`,
					read: true,
					created_at: '2026-12-19T11:00:00Z',
				},
			];
			const onlyUnread = url.searchParams.get('filter') === 'unread';
			return json({
				items: onlyUnread ? items.filter((i) => !i.read) : items,
				unread: 2,
				page: 1,
				pages: 1,
				page_size: 20,
				total: items.length,
				counts: { all: items.length, unread: 2, read: 1, promo: 0 },
			});
		}
		if (path === '/api/reminders') {
			return json({
				timezone: 'Asia/Jakarta',
				upcoming: [
					{
						id: 'rem-1',
						session_id: SESSION_ID,
						title: 'Order 15kg Gayo Arabica beans from Roastery Malabar',
						notes: 'Confirm delivery before Friday morning rush',
						due_at: '2026-12-21T09:00:00Z',
						recurrence: 'weekly',
						recurrence_weekday: 1,
						recurrence_day_of_month: null,
						status: 'active',
						created_by: 'kala',
						last_fired_at: null,
						created_at: '2026-12-18T08:00:00Z',
					},
				],
				past: [
					{
						id: 'rem-0',
						session_id: SESSION_ID,
						title: 'Export October PPN receipt summary',
						notes: null,
						due_at: '2026-12-19T10:00:00Z',
						recurrence: null,
						recurrence_weekday: null,
						recurrence_day_of_month: null,
						status: 'done',
						created_by: 'kala',
						last_fired_at: '2026-12-19T10:00:00Z',
						created_at: '2026-12-15T08:00:00Z',
					},
				],
				scheduled_tasks: [
					{
						id: 'sched-1',
						label: 'Daily 21:00 WIB QRIS settlement digest',
						run_at: '2026-12-20T14:00:00Z',
						recurrence: 'daily',
						agent: 'money',
						session_id: SESSION_ID,
					},
				],
			});
		}
		if (path === '/api/notifications/preferences') {
			return json({ email_account: true, email_promos: false });
		}
		if (path === '/api/notifications/reminder-preferences') {
			return json({ push_reminders: true, quiet_hours: { start: '22:00', end: '06:00' } });
		}
		if (path === '/api/notifications/settings') {
			return json({
				quiet_hours: { start: '22:00', end: '06:00' },
				groups: [
					{
						key: 'projects',
						types: [
							{ key: 'deploy_failures', push: true, email: true, web: true, locked: ['web'], channels: ['push', 'email', 'web'] },
							{ key: 'deploy_ready', push: true, email: false, web: true, locked: [], channels: ['push', 'email', 'web'] },
							{ key: 'app_health', push: true, email: true, web: true, locked: [], channels: ['push', 'email', 'web'] },
							{ key: 'publish_requests', push: true, email: true, web: true, locked: ['web'], channels: ['push', 'email', 'web'] },
							{ key: 'project_transfers', push: false, email: true, web: true, locked: ['email', 'web'], channels: ['push', 'email', 'web'] },
						],
					},
					{
						key: 'crew',
						types: [
							{ key: 'chat_replies', push: true, email: false, web: true, locked: [], channels: ['push', 'web'] },
							{ key: 'reminders', push: true, email: false, web: true, locked: [], channels: ['push', 'web'] },
						],
					},
					{
						key: 'account',
						types: [
							{ key: 'billing', push: false, email: true, web: true, locked: ['email', 'web'], channels: ['email', 'web'] },
							{ key: 'usage', push: true, email: true, web: true, locked: [], channels: ['push', 'email', 'web'] },
							{ key: 'team_and_account', push: false, email: true, web: true, locked: ['email', 'web'], channels: ['email', 'web'] },
						],
					},
				],
			});
		}

		if (path === '/api/orgs') {
			return json({
				orgs: [
					{ id: 'org-1', name: 'Personal', role: 'owner', members: 1, projects: 2 },
					{ id: 'org-2', name: 'Warung Kopi Team', role: 'owner', members: 3, projects: 3 },
				],
				project_org_id: 'org-2',
			});
		}
		if (path === '/api/orgs/org-1' || path === '/api/orgs/org-2') {
			const isTeam = path.endsWith('org-2');
			return json({
				id: isTeam ? 'org-2' : 'org-1',
				name: isTeam ? 'Warung Kopi Team' : 'Personal',
				my_role: 'owner',
				me: 'u-budi',
				members: [
					{ user_id: 'u-budi', name: 'Budi Santoso', email: 'budi@warungkopi.id', avatar_url: null, role: 'owner', joined_at: '2026-11-15T08:00:00Z' },
					...(isTeam
						? [
								{ user_id: 'u-siti', name: 'Siti Rahma', email: 'siti@warungkopi.id', avatar_url: null, role: 'admin', joined_at: '2026-11-20T09:00:00Z' },
								{ user_id: 'u-andi', name: 'Andi Wijaya', email: 'andi@warungkopi.id', avatar_url: null, role: 'member', joined_at: '2026-12-02T10:00:00Z' },
							]
						: []),
				],
				invites: isTeam
					? [{ code: 'inv-kopi-9', email: 'rina@warungkopi.id', role: 'member', created_at: '2026-12-19T08:00:00Z', expires_at: '2026-12-26T08:00:00Z' }]
					: [],
			});
		}
		if (path.endsWith('/support/keys')) return json({ keys: [] });

		if (path === '/api/projects') {
			return json({
				org_id: 'org-2',
				base_domain: 'apps.nomi.build',
				projects: [
					{
						id: 'p1',
						session_id: PROJ_SESSION_ID,
						name: 'Warung Kopi POS',
						kind: 'web',
						description: 'Daily QRIS cashier, menu & profit tracker for Braga branch',
						status: 'ready',
						created_at: '2026-12-10T08:00:00Z',
						updated_at: '2026-12-20T07:40:00Z',
						created_by: 'Budi Santoso',
						open_issues: 2,
						chats_count: 3,
						deploys_count: 3,
						files_count: 14,
						deploy_url: `${API_ORIGIN}/demo-app/warung-kopi`,
						last_deploy: { status: 'ok', at: '2026-12-20T07:40:00Z' },
						live_status: 'up',
					},
					{
						id: 'p-deck',
						session_id: DECK_SESSION_ID,
						name: 'Deck Promo Kopi Susu',
						kind: 'presentation',
						description: '8-slide B2B office coffee subscription pitch deck',
						status: 'ready',
						created_at: '2026-12-14T09:00:00Z',
						updated_at: '2026-12-19T15:20:00Z',
						created_by: 'Siti Rahma',
						open_issues: 0,
						files_count: 4,
					},
					{
						id: 'p-video',
						session_id: VIDEO_SESSION_ID,
						name: 'Reel Launching Kopi Gula Aren',
						kind: 'video',
						description: '12s 1080p launch promo reel crafted with Sora',
						status: 'ready',
						created_at: '2026-12-16T11:00:00Z',
						updated_at: '2026-12-19T18:00:00Z',
						created_by: 'Budi Santoso',
						open_issues: 0,
						files_count: 5,
					},
				],
			});
		}

		if (path === '/api/projects/p1' || path === '/api/projects/p-deck' || path === '/api/projects/p-video') {
			const id = path.split('/').pop();
			if (id === 'p-deck') {
				return json({
					id: 'p-deck',
					name: 'Deck Promo Kopi Susu',
					kind: 'presentation',
					description: '8-slide B2B office coffee subscription pitch deck',
					plan: null,
					status: 'ready',
					stack: 'static',
					files_version: 3,
					version: 3,
					files: [{ path: 'index.html', content_type: 'text/html', size_bytes: 4200 }],
					session_id: DECK_SESSION_ID,
					org_id: 'org-2',
					org_name: 'Warung Kopi Team',
					open_issues: 0,
					backend: 'none',
				});
			}
			if (id === 'p-video') {
				return json({
					id: 'p-video',
					name: 'Reel Launching Kopi Gula Aren',
					kind: 'video',
					description: '12s 1080p launch promo reel crafted with Sora',
					plan: null,
					status: 'ready',
					stack: 'static',
					files_version: 2,
					version: 2,
					files: [{ path: 'index.html', content_type: 'text/html', size_bytes: 3800 }],
					session_id: VIDEO_SESSION_ID,
					org_id: 'org-2',
					org_name: 'Warung Kopi Team',
					open_issues: 0,
					backend: 'none',
				});
			}
			return json({
				id: 'p1',
				name: 'Warung Kopi POS',
				kind: 'web',
				description: 'Daily QRIS cashier, menu & profit tracker for Braga branch',
				plan: 'Build QRIS POS with menu cards, cart summary, Relay orders table, and CSV export.',
				status: 'ready',
				stack: 'static',
				files_version: 8,
				version: 3,
				files: [
					{ path: 'index.html', content_type: 'text/html', size_bytes: DEMO_POS_HTML.length },
					{ path: 'src/routes/+page.svelte', content_type: 'text/plain', size_bytes: PROJECT_FILES['src/routes/+page.svelte'].length },
					{ path: 'src/lib/qris.ts', content_type: 'text/plain', size_bytes: PROJECT_FILES['src/lib/qris.ts'].length },
					{ path: 'relay/schema.sql', content_type: 'text/plain', size_bytes: PROJECT_FILES['relay/schema.sql'].length },
				],
				session_id: PROJ_SESSION_ID,
				org_id: 'org-2',
				org_name: 'Warung Kopi Team',
				open_issues: 2,
				backend: 'relay',
				seo: {
					title: 'Warung Kopi Bu Siti · Kasir QRIS',
					description: 'Kasir harian & rekap otomatis cabang Braga',
					og_title: 'Warung Kopi Bu Siti',
					og_description: 'Kasir QRIS & menu kopi segar',
					og_image_url: null,
					twitter_card: 'summary_large_image',
				},
			});
		}

		if (path.startsWith('/api/projects/p1/files/')) {
			const fileRel = path.replace('/api/projects/p1/files/', '').split('/').map(decodeURIComponent).join('/');
			const content = PROJECT_FILES[fileRel] ?? PROJECT_FILES['src/routes/+page.svelte'];
			res.writeHead(200, { 'content-type': 'text/plain; charset=utf-8' });
			return res.end(content);
		}
		if (path.match(/^\/api\/projects\/[^/]+\/deploy$/)) {
			return json({
				available: true,
				role: 'owner',
				url: `${API_ORIGIN}/demo-app/warung-kopi`,
				unpublished_changes: 1,
				backend_setup: null,
				publishes: [
					{
						id: 'pub-3',
						environment: 'production',
						status: 'succeeded',
						url: 'https://warungkopi.apps.nomi.build',
						error: null,
						version: 3,
						rollback_of: null,
						rollback_of_version: null,
						can_roll_back: false,
						created_by: 'Budi Santoso',
						started_by_agent: 'coding',
						created_at: '2026-12-20T07:39:00Z',
						finished_at: '2026-12-20T07:40:00Z',
						is_live: true,
					},
					{
						id: 'pub-2',
						environment: 'production',
						status: 'succeeded',
						url: 'https://warungkopi.apps.nomi.build',
						error: null,
						version: 2,
						rollback_of: null,
						rollback_of_version: null,
						can_roll_back: true,
						created_by: 'Siti Rahma',
						started_by_agent: 'coding',
						created_at: '2026-12-18T14:10:00Z',
						finished_at: '2026-12-18T14:11:00Z',
						is_live: false,
					},
					{
						id: 'pub-1',
						environment: 'production',
						status: 'succeeded',
						url: 'https://warungkopi.apps.nomi.build',
						error: null,
						version: 1,
						rollback_of: null,
						rollback_of_version: null,
						can_roll_back: true,
						created_by: 'Budi Santoso',
						started_by_agent: 'planning',
						created_at: '2026-12-12T09:00:00Z',
						finished_at: '2026-12-12T09:01:00Z',
						is_live: false,
					},
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/deploy\/requests$/)) {
			return json({
				requests: state.showQueueAndPublishReq
					? [
							{
								id: 'prq-1',
								environment: 'production',
								note: 'Added Pisang Goreng Keju + automatic QRIS receipt print for weekend shift',
								status: 'pending',
								requested_by: 'u-siti',
								requested_by_name: 'Siti Rahma',
								decided_by_name: null,
								decided_at: null,
								publish_id: null,
								created_at: '2026-12-20T08:05:00Z',
							},
						]
					: [],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/deploy\/metrics$/)) {
			const buckets = Array.from({ length: 12 }, (_, i) => ({
				at: new Date(Date.now() - (11 - i) * 3600_000).toISOString(),
				visitors: 35 + i * 7,
				requests: 140 + i * 28,
				errors_5xx: i === 8 ? 2 : 0,
				errors_4xx: 3,
				p50_ms: 42,
				p95_ms: 118,
			}));
			return json({
				range: '24h',
				step: '2h',
				buckets,
				totals: { visitors: 684, requests: 2890, errors_5xx: 2, errors_4xx: 18, p50_ms: 42, p95_ms: 118 },
				previous_totals: { visitors: 590, requests: 2410, errors_5xx: 0, errors_4xx: 14, p50_ms: 46, p95_ms: 124 },
				sources: [
					{ name: 'QR Table Scan', share: 0.62 },
					{ name: 'Instagram Bio', share: 0.24 },
					{ name: 'Direct', share: 0.14 },
				],
				form_sends: 196,
				uptime: { share: 0.9994, since: '2026-12-12T09:01:00Z' },
				pageviews: 1840,
				unique_visitors: 684,
				top_pages: [
					{ path: '/', views: 1120 },
					{ path: '/qris/checkout', views: 520 },
					{ path: '/rekap-harian', views: 200 },
				],
				client_error_count: 2,
				client_errors: [
					{
						message: 'QRIS printer Bluetooth timeout after 5000ms on receipt retry',
						path: '/qris/checkout',
						count: 2,
						last_seen: '2026-12-20T07:12:00Z',
					},
				],
				p95_load_ms: 310,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/deploy\/usage$/)) {
			return json({
				containers: [
					{
						service: 'web-worker',
						container_id: 'cf- isolate-warungkopi',
						stats: {
							cpu_percent: 6.4,
							memory_usage_bytes: 48 * 1024 * 1024,
							memory_limit_bytes: 128 * 1024 * 1024,
							memory_percent: 37.5,
							net_rx_bytes: 14_200_000,
							net_tx_bytes: 38_900_000,
						},
					},
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/deploy\/logs$/)) {
			return json({
				lines: [
					'2026-12-20T07:40:01Z [worker] Live on https://warungkopi.apps.nomi.build (v3)',
					'2026-12-20T07:41:14Z [qris] Order #041 settled · Rp 56.000 (2 items)',
					'2026-12-20T07:44:08Z [qris] Order #042 created · Rp 98.000 (Meja 3)',
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/domain$/)) {
			return json({
				hostname: 'warungkopi.apps.nomi.build',
				subdomain: 'warungkopi',
				url: 'https://warungkopi.apps.nomi.build',
				can_edit: true,
				base_domain: 'apps.nomi.build',
				pending_hostname: null,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/domains$/)) {
			return json([
				{
					hostname: 'kasir.warungkopi.id',
					status: 'active',
					is_primary: true,
					verified_at: '2026-12-15T10:00:00Z',
					created_at: '2026-12-15T09:45:00Z',
					records: [{ kind: 'CNAME', name: 'kasir', target: 'apps.nomi.build', found: true }],
				},
			]);
		}
		if (path.match(/^\/api\/projects\/[^/]+\/members$/)) {
			return json({
				access: 'org',
				my_role: 'admin',
				me: 'u-budi',
				people: [
					{ user_id: 'u-budi', name: 'Budi Santoso', email: 'budi@warungkopi.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: '2026-12-10T08:00:00Z' },
					{ user_id: 'u-siti', name: 'Siti Rahma', email: 'siti@warungkopi.id', avatar_url: null, org_role: 'admin', project_role: 'member', is_owner: false, added_at: '2026-12-11T09:00:00Z' },
					{ user_id: 'u-andi', name: 'Andi Wijaya', email: 'andi@warungkopi.id', avatar_url: null, org_role: 'member', project_role: 'viewer', is_owner: false, added_at: '2026-12-12T10:00:00Z' },
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/presence$/)) {
			return json({
				me: 'u-budi',
				people: [
					{ user_id: 'u-siti', name: 'Siti Rahma', avatar_url: null, view: 'preview', path: '/' },
					{ user_id: 'u-andi', name: 'Andi Wijaya', avatar_url: null, view: 'code', path: 'src/routes/+page.svelte' },
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/secrets$/)) {
			return json({
				can_edit: true,
				secrets: [
					{ name: 'QRIS_MERCHANT_KEY', updated_at: '2026-12-15T08:30:00Z', updated_by_name: 'Budi Santoso' },
					{ name: 'WHATSAPP_RECEIPT_TOKEN', updated_at: '2026-12-18T11:20:00Z', updated_by_name: 'Siti Rahma' },
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/showcase$/)) {
			return json({
				showcase: true,
				blurb: 'QRIS POS & daily profit report for small coffee shops',
				url: 'https://warungkopi.apps.nomi.build',
				can_edit: true,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/sandbox$/)) {
			return json({
				runtime: 'sandbox',
				available: true,
				state: 'running',
				phase: 'running',
				preview_url: `${API_ORIGIN}/demo-app/warung-kopi`,
				error: null,
				preview_ready: true,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/sandbox\/logs$/)) {
			return json({
				text: 'vite v6.2.0 ready in 312 ms\n➜ Local: http://127.0.0.1:5173/\n[qris] Connected to Relay dev Postgres (3 tables)\n',
				next_offset: 120,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/export$/)) {
			return json({
				name: 'warung-kopi-pos',
				files: 14,
				bytes: 184_320,
				database: 'postgres',
				env: ['QRIS_MERCHANT_KEY', 'WHATSAPP_RECEIPT_TOKEN'],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/transfer\/orgs$/)) {
			return json([
				{ id: 'org-2', name: 'Warung Kopi Team', is_personal: false, owner_name: 'Budi Santoso', my_role: 'owner' },
			]);
		}
		if (path.match(/^\/api\/projects\/[^/]+\/board$/)) {
			return json({
				columns: [
					{
						id: 'col-backlog',
						name: 'Backlog',
						position: 0,
						fixed: 'backlog',
						issues: [
							{ number: 4, title: 'Add thermal Bluetooth 58mm receipt layout', kind: 'enhancement', severity: 'medium', status: 'open', column_id: 'col-backlog', position: 0, due_on: '2026-12-24', points: 2, crew_agent: 'coding', assigned_by_agent: 'planning', crew_state: null, session_id: null },
						],
					},
					{
						id: 'col-ready',
						name: 'Ready to dev',
						position: 1,
						fixed: 'ready',
						issues: [
							{ number: 3, title: 'Retry Bluetooth QRIS receipt print on 5s timeout', kind: 'bug', severity: 'high', status: 'open', column_id: 'col-ready', position: 0, due_on: '2026-12-21', points: 1, crew_agent: 'coding', assigned_by_agent: 'inspector', crew_state: 'working', session_id: PROJ_SESSION_ID },
						],
					},
					{
						id: 'col-done',
						name: 'Done',
						position: 2,
						fixed: 'done',
						issues: [
							{ number: 1, title: 'QRIS payment webhook & daily profit total', kind: 'task', severity: 'medium', status: 'closed', column_id: 'col-done', position: 0, due_on: null, points: 3, crew_agent: 'coding', assigned_by_agent: 'planning', crew_state: 'done', session_id: PROJ_SESSION_ID },
						],
					},
					{ id: 'col-closed', name: 'Closed', position: 3, fixed: 'closed', issues: [] },
				],
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/usage$/)) {
			return json({
				month: '2026-12',
				current_month: '2026-12',
				timezone: 'Asia/Jakarta',
				counted_since: '2026-12-10T08:00:00Z',
				tokens: 214_000,
				input_tokens: 138_000,
				output_tokens: 76_000,
				cached_input_tokens: 48_000,
				own_key_tokens: 0,
				calls: 62,
				spend_usd: 1.48,
				by_model: [
					{ admin_model_id: 'm1', label: 'Claude Sonnet 4', provider: 'anthropic', model_id: 'claude-sonnet-4', source: 'nomi', tokens: 214_000, calls: 62, spend_usd: 1.48 },
				],
				by_person: [
					{ user_id: 'u-budi', name: 'Budi Santoso', tokens: 154_000, calls: 44, spend_usd: 1.06 },
					{ user_id: 'u-siti', name: 'Siti Rahma', tokens: 60_000, calls: 18, spend_usd: 0.42 },
				],
				shows_people: true,
				usd_to_idr: 16000,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/database\/tables$/)) {
			return json([
				{ schema: 'public', name: 'orders', rows_estimate: 142, primary_key: ['id'] },
				{ schema: 'public', name: 'menu_items', rows_estimate: 18, primary_key: ['id'] },
				{ schema: 'public', name: 'qris_settlements', rows_estimate: 31, primary_key: ['id'] },
			]);
		}
		if (path.match(/^\/api\/projects\/[^/]+\/database\/query$/) && req.method === 'POST') {
			return json({
				columns: ['id', 'table_no', 'items_count', 'total_idr', 'status', 'created_at'],
				rows: [
					['ord-042', 'Meja 3', 4, 98000, 'paid', '2026-12-20 14:44 WIB'],
					['ord-041', 'Takeaway', 2, 56000, 'paid', '2026-12-20 14:41 WIB'],
					['ord-040', 'Meja 1', 3, 78000, 'paid', '2026-12-20 14:29 WIB'],
					['ord-039', 'Meja 5', 5, 134000, 'paid', '2026-12-20 14:12 WIB'],
				],
				truncated: false,
				rows_affected: null,
				took_ms: 4,
			});
		}
		if (path.match(/^\/api\/projects\/[^/]+\/relay$/)) {
			return json({
				backend: 'relay',
				url: 'https://p1-dev.relay.nomi.build',
				anon_key: 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.relay-anon-demo',
				tables: [
					{
						name: 'orders',
						rls_enabled: true,
						columns: [
							{ name: 'id', type: 'uuid', nullable: false },
							{ name: 'table_no', type: 'text', nullable: false },
							{ name: 'total_idr', type: 'int4', nullable: false },
							{ name: 'status', type: 'text', nullable: false },
						],
						policies: [{ name: 'cashiers_rw', command: 'ALL', using: 'auth.uid() is not null', check: null }],
					},
				],
				buckets: [{ name: 'menu-photos', public: true, read: 'anyone', write: 'signed_in', max_size_mb: 5, types: ['image/webp', 'image/png'] }],
				realtime: ['orders'],
				functions: { version: 3, functions: { 'qris-webhook': { auth: 'public', timeout: 15, schedule: null } } },
				auth: { methods: ['email', 'google'], redirect_urls: ['https://warungkopi.apps.nomi.build'], session_ttl_days: 30, smtp: null, missing_secrets: [] },
			});
		}

		if (path.match(/^\/api\/sessions\/[^/]+\/design$/)) {
			if (path.includes(DECK_SESSION_ID)) {
				return json({
					directions: null,
					previews: [
						{
							version: 3,
							direction_id: 'deck-v3',
							title: 'Deck Promo Kopi Susu · 2027',
							kind: 'deck',
							pages: [{ path: 'index.html', title: 'Slides' }],
							elements: [],
							preview_token: DECK_TOKEN,
							published_url: null,
							created_at: '2026-12-19T15:20:00Z',
						},
					],
					feedback: [],
					approval: { version: 3, note: 'Ready for client pitch', created_at: '2026-12-19T15:30:00Z' },
				});
			}
			if (path.includes(VIDEO_SESSION_ID)) {
				return json({
					directions: null,
					previews: [
						{
							version: 2,
							direction_id: 'video-v2',
							title: 'Reel Launching Kopi Gula Aren',
							kind: 'video',
							pages: [{ path: 'index.html', title: 'Composition' }],
							elements: [],
							preview_token: VIDEO_TOKEN,
							published_url: null,
							created_at: '2026-12-19T18:00:00Z',
						},
					],
					feedback: [],
					approval: null,
				});
			}
			return json({
				directions: {
					version: 1,
					brief_version: 1,
					directions: [
						{
							id: 'dir-1',
							name: 'Design 1 · Warm Braga Roastery',
							summary: 'Warm cream & espresso editorial cards tailored for table QR ordering.',
							rationale: 'High daylight readability for baristas.',
							trade_offs: ['Softer contrast in dim bars'],
							palette: [
								{ name: 'Cream', hex: '#FAF7F2' },
								{ name: 'Roast', hex: '#1C1917' },
								{ name: 'Amber', hex: '#B45309' },
							],
							typography: { heading: 'Fraunces', body: 'Geist' },
							layout: '2-column menu grid + sticky QRIS cart',
							recommended: false,
						},
						{
							id: 'dir-2',
							name: 'Design 2 · Obsidian Kasir Pro',
							summary: 'Crisp dark cashier grid with emerald QRIS status pills and big tap tiles.',
							rationale: 'Fastest thumb accuracy during morning rush.',
							trade_offs: ['Dark-first aesthetic'],
							palette: [
								{ name: 'Obsidian', hex: '#0F1216' },
								{ name: 'Ink', hex: '#F4F6F8' },
								{ name: 'Emerald', hex: '#22C55E' },
							],
							typography: { heading: 'Geist', body: 'Geist' },
							layout: 'Split product tiles + live receipt rail',
							recommended: true,
						},
						{
							id: 'dir-3',
							name: 'Design 3 · Botanical Matcha',
							summary: 'Calm sage surfaces with compact category tabs for 40+ SKUs.',
							rationale: 'Scales cleanly to multi-branch menus.',
							trade_offs: ['Denser item rows'],
							palette: [
								{ name: 'Sage', hex: '#F6F8F5' },
								{ name: 'Forest', hex: '#18241C' },
								{ name: 'Leaf', hex: '#2F6F4E' },
							],
							typography: { heading: 'Geist', body: 'Geist' },
							layout: 'Tabbed catalog + bottom summary bar',
							recommended: false,
						},
					],
				},
				previews: [
					{
						version: 1,
						direction_id: 'dir-1',
						title: 'Design 1 · Warm Braga Roastery',
						kind: 'design',
						pages: [{ path: 'index.html', title: 'Cashier' }],
						elements: [],
						preview_token: DESIGN_TOKEN_1,
						published_url: null,
						created_at: '2026-12-18T09:00:00Z',
					},
					{
						version: 2,
						direction_id: 'dir-2',
						title: 'Design 2 · Obsidian Kasir Pro',
						kind: 'design',
						pages: [{ path: 'index.html', title: 'Cashier' }],
						elements: [],
						preview_token: DESIGN_TOKEN_2,
						published_url: null,
						created_at: '2026-12-18T09:01:00Z',
					},
					{
						version: 3,
						direction_id: 'dir-3',
						title: 'Design 3 · Botanical Matcha',
						kind: 'design',
						pages: [{ path: 'index.html', title: 'Cashier' }],
						elements: [],
						preview_token: DESIGN_TOKEN_3,
						published_url: null,
						created_at: '2026-12-18T09:02:00Z',
					},
				],
				feedback: [],
				approval: null,
			});
		}
		if (path.startsWith(`/api/design/preview/${DECK_TOKEN}`)) return html(DEMO_DECK_HTML);
		if (path.startsWith(`/api/design/preview/${VIDEO_TOKEN}`)) return html(DEMO_VIDEO_HTML);
		if (
			path.startsWith(`/api/design/preview/${DESIGN_TOKEN_1}`) ||
			path.startsWith(`/api/design/preview/${DESIGN_TOKEN_2}`) ||
			path.startsWith(`/api/design/preview/${DESIGN_TOKEN_3}`)
		) {
			return html(DEMO_POS_HTML);
		}

		if (path === '/api/showcase') {
			return json([
				{ id: 'sc-1', name: 'Warung Kopi Kasir', blurb: 'QRIS POS & daily profit report for small coffee shops', url: 'https://warungkopi.apps.nomi.build', stack: 'SvelteKit', team: 'Bu Siti', showcased_at: '2026-12-14T08:00:00Z' },
				{ id: 'sc-2', name: 'Invoice Studio ID', blurb: 'Client invoices with automatic IDR totals and PDF export', url: 'https://invoice.apps.nomi.build', stack: 'SvelteKit', team: 'Budi Santoso', showcased_at: '2026-12-12T08:00:00Z' },
				{ id: 'sc-3', name: 'Antrean Klinik Sehat', blurb: 'Walk-in queue board and WhatsApp appointment reminders', url: 'https://klinik.apps.nomi.build', stack: 'SvelteKit', team: 'Klinik Sehat', showcased_at: '2026-12-10T08:00:00Z' },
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
		if (path === '/api/llm/models') {
			return json({
				admin_models: [
					{ id: 'm1', label: 'Claude Sonnet 4', provider: 'anthropic', provider_label: 'Nomi credits', model_id: 'claude-sonnet-4' },
					{ id: 'm2', label: 'Gemini 2.5 Flash', provider: 'google', provider_label: 'Nomi credits', model_id: 'gemini-2.5-flash' },
				],
				coding: { kind: 'admin', admin_model_id: 'm1' },
				default_coding_model_id: 'm1',
			});
		}
		if (path === '/api/llm/connections') {
			return json([
				{
					id: 'conn-openai-1',
					provider_id: 'openai',
					label: 'OpenAI · Warung Kopi Key',
					auth_type: 'api_key',
					kind: 'openai',
					base_url: null,
					api_key_masked: 'sk-proj-••••••••8a2f',
					created_at: '2026-12-08T09:00:00Z',
				},
			]);
		}
		if (path === '/api/llm/providers') {
			return json([
				{ id: 'openai', name: 'OpenAI', description: 'GPT-4.1 and o3 reasoning models with your own API key.', has_logo: true, category: 'popular', recommended: true, auth_type: 'api_key', kind: 'openai', default_base_url: null, doc_url: 'https://platform.openai.com/api-keys', model_count: 6 },
				{ id: 'anthropic', name: 'Anthropic', description: 'Claude Sonnet 4 and Opus 4 with your own API key.', has_logo: true, category: 'popular', recommended: true, auth_type: 'api_key', kind: 'anthropic', default_base_url: null, doc_url: 'https://console.anthropic.com', model_count: 4 },
				{ id: 'google', name: 'Google Gemini', description: 'Gemini 2.5 Pro and Flash via Google AI Studio key.', has_logo: true, category: 'popular', recommended: false, auth_type: 'api_key', kind: 'google', default_base_url: null, doc_url: 'https://aistudio.google.com', model_count: 4 },
			]);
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

		if (path === '/api/memory') {
			return json({
				memories: [
					{
						id: 'mem-1',
						content: 'Runs Warung Kopi Bu Siti on Jl. Braga, Bandung with 4 baristas and QRIS settlement at 21:00 WIB.',
						weight: 4.2,
						kind: 'fact',
						created_at: '2026-12-02T08:00:00Z',
						updated_at: '2026-12-18T08:00:00Z',
						uses: 19,
						last_used_at: '2026-12-20T07:35:00Z',
						needs_check: false,
						learned_by: 'planning',
					},
					{
						id: 'mem-2',
						content: 'Prefers financial summaries in Rupiah (Rp) with net margin percentage and CSV export.',
						weight: 3.8,
						kind: 'preference',
						created_at: '2026-12-05T10:00:00Z',
						updated_at: '2026-12-17T01:00:00Z',
						uses: 14,
						last_used_at: '2026-12-19T11:00:00Z',
						needs_check: false,
						learned_by: 'money',
					},
					{
						id: 'mem-3',
						content: 'Orders 15kg Gayo Arabica beans every Monday from Roastery Malabar.',
						weight: 3.1,
						kind: 'routine',
						created_at: '2026-12-10T09:00:00Z',
						updated_at: '2026-12-18T08:00:00Z',
						uses: 6,
						last_used_at: '2026-12-18T08:00:00Z',
						needs_check: true,
						learned_by: 'reminders',
					},
				],
			});
		}
		if (path === '/api/memory/settings') {
			return json({
				learn_from_chats: true,
				keep_profile: true,
				search_past_chats: true,
				memory_budget: 2000,
				profile_budget: 600,
				memory_used: 412,
				profile_used: 42,
			});
		}
		if (path === '/api/memory/profile') {
			return json({
				text: 'Owner of Warung Kopi Bu Siti (F&B UMKM, team of 1–5 in Bandung). Builds internal QRIS cashier & inventory tools with Koda and tracks monthly cashflow with Dana.',
				tokens: 42,
				updated_at: '2026-12-18T08:00:00Z',
			});
		}
		if (path === '/api/personality/history') {
			return json([
				{ version: 2, description: 'Concise Bahasa Indonesia & English business partner, direct numbers first', created_at: '2026-12-12T09:00:00Z', is_current: true },
				{ version: 1, description: 'Warm default Nomi tone', created_at: '2026-12-01T08:00:00Z', is_current: false },
			]);
		}
		if (path === '/api/connections') {
			return json({
				google: { configured: true, email: 'budi@warungkopi.id', services: ['gmail', 'calendar', 'drive', 'sheets'] },
				hevy: { provider: 'hevy', account_name: 'budi_kopi', connected_at: '2026-12-06T07:00:00Z', last_used_at: '2026-12-19T06:30:00Z' },
			});
		}
		if (path === '/api/connections/github') {
			return json({
				oauth: true,
				connection: { login: 'budi-warungkopi', kind: 'oauth', created_at: '2026-12-04T08:00:00Z', last_used_at: '2026-12-20T07:45:00Z' },
			});
		}
		if (path === '/api/gen-ui-sources') {
			return json({
				selected_id: 'genui-1',
				max_sources: 10,
				max_content_bytes: 65536,
				sources: [
					{
						id: 'genui-1',
						name: 'Warung Kopi Brand Kit (llms.txt)',
						kind: 'llms_txt',
						url: 'https://warungkopi.id/llms.txt',
						size_bytes: 12_480,
						preview: 'Buttons: rounded-10px emerald CTA; Prices formatted in Rp with tabular-nums...',
						fetched_at: '2026-12-19T09:00:00Z',
						updated_at: '2026-12-19T09:00:00Z',
					},
				],
			});
		}

		if (path === `/api/sessions/${PROJ_SESSION_ID}/messages`) {
			return json({
				has_more: false,
				messages: [
					{
						id: 'm-proj-1',
						sender: 'user',
						content: 'Buatkan kasir QRIS Warung Kopi Bu Siti dengan daftar menu, keranjang pesanan, dan tabel orders di Relay.',
						content_blocks: null,
						created_at: '2026-12-20T07:35:00Z',
						my_feedback: null,
						agent_display_name: null,
						memory_count: 0,
					},
					{
						id: 'm-proj-2',
						sender: 'assistant',
						content: 'Versi **v3** sudah siap di preview! Saya menambahkan grid menu kopi, hitung otomatis keranjang Meja 3, tabel `public.orders` dengan RLS di Relay, dan tombol **Bayar dengan QRIS**.',
						content_blocks: null,
						created_at: '2026-12-20T07:38:00Z',
						my_feedback: 'up',
						agent_display_name: 'Koda',
						memory_count: 1,
						steps: [
							{ tool: 'write_files', detail: 'src/routes/+page.svelte, src/lib/qris.ts', ok: true },
							{ tool: 'apply_migration', detail: 'relay/schema.sql (orders, menu_items)', ok: true },
						],
					},
				],
			});
		}
		if (path === `/api/sessions/${DECK_SESSION_ID}/messages`) {
			return json({
				has_more: false,
				messages: [
					{
						id: 'm-deck-1',
						sender: 'user',
						content: 'Buat slide deck penawaran langganan kopi pagi untuk kantor 10–30 orang di Bandung.',
						content_blocks: null,
						created_at: '2026-12-19T15:18:00Z',
						my_feedback: null,
						agent_display_name: null,
						memory_count: 0,
					},
					{
						id: 'm-deck-2',
						sender: 'assistant',
						content: 'Deck **Warung Kopi Bu Siti · Ekspansi 2027** sudah siap dengan highlight margin 34%, paket kantor, dan proyeksi Q1. Gunakan tombol panah untuk cek tiap slide atau klik **Export** ke PDF/PPTX.',
						content_blocks: null,
						created_at: '2026-12-19T15:20:00Z',
						my_feedback: null,
						agent_display_name: 'Sora',
						memory_count: 0,
					},
				],
			});
		}
		if (path === `/api/sessions/${VIDEO_SESSION_ID}/messages`) {
			return json({
				has_more: false,
				messages: [
					{
						id: 'm-vid-1',
						sender: 'user',
						content: 'Buatkan video promo 12 detik untuk menu baru Es Kopi Susu Gula Aren Rp 19.000.',
						content_blocks: null,
						created_at: '2026-12-19T17:58:00Z',
						my_feedback: null,
						agent_display_name: null,
						memory_count: 0,
					},
					{
						id: 'm-vid-2',
						sender: 'assistant',
						content: 'Video 3 scene (**12 detik · 1080p 30fps**) sudah siap diputar per scene dan diekspor ke **MP4**.',
						content_blocks: null,
						created_at: '2026-12-19T18:00:00Z',
						my_feedback: null,
						agent_display_name: 'Sora',
						memory_count: 0,
					},
				],
			});
		}
		if (path.match(/^\/api\/sessions\/[^/]+\/queue$/)) {
			return json({
				asks: state.showQueueAndPublishReq
					? [
							{ id: 'q-1', text: 'Tambahkan cetak struk QRIS otomatis untuk shift akhir pekan', who: 'Siti Rahma', mine: false, state: 'running', created_at: '2026-12-20T08:08:00Z' },
							{ id: 'q-2', text: 'Tambahkan filter rekap mingguan per metode bayar', who: 'Budi Santoso', mine: true, state: 'next', created_at: '2026-12-20T08:09:00Z' },
						]
					: [],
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
			return json({
				since: '2026-12-19T00:00:00Z',
				timezone: 'Asia/Jakarta',
				while_you_were_out: [
					{ kind: 'deploy', agent: 'coding', title: 'Warung Kopi POS v3 is live', detail: 'QRIS daily export deployed', session_id: PROJ_SESSION_ID, at: '2026-12-20T07:40:00Z' },
				],
				today: [
					{ id: 'rem-1', run_at: '2026-12-20T14:00:00Z', label: 'Daily 21:00 WIB QRIS settlement digest', agent: 'money', recurrence: 'daily' },
				],
				plans: [],
				while_you_were_out_total: 1,
				today_total: 1,
				plans_total: 0,
			});
		}
		if (path === '/api/search') {
			return json({ chats: [], projects: [{ id: 'p1', name: 'Warung Kopi POS' }], files: [] });
		}
		return res.writeHead(404).end();
	});
	return new Promise((resolveServer) => server.listen(API_PORT, '127.0.0.1', () => resolveServer(server)));
}

function startWebServer() {
	const proc = spawn('node', ['server.js'], {
		cwd: frontendDir,
		env: {
			...process.env,
			PORT: String(WEB_PORT),
			HOST: '127.0.0.1',
			API_URL: `http://127.0.0.1:${API_PORT}`,
			ORIGIN: WEB_ORIGIN,
			PUBLIC_SHOW_DEMO: '1',
			PUBLIC_WAITLIST_VIDEO_STAGE: '1',
		},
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

async function stopWebServer(proc) {
	if (!proc || proc.killed) return;
	await new Promise((resolveStop) => {
		proc.once('exit', () => resolveStop());
		proc.kill();
		setTimeout(resolveStop, 1500);
	});
}

async function launchBrowser() {
	try {
		return await chromium.launch({ headless: true });
	} catch {
		try {
			return await chromium.launch({ channel: 'chrome', headless: true });
		} catch {
			return await chromium.launch({ channel: 'msedge', headless: true });
		}
	}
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

async function openContext(browser, { width, height, theme, auth = true, extraCookies = [], mobileUa = false }) {
	state.theme = theme;
	const context = await browser.newContext({
		viewport: { width, height },
		colorScheme: theme,
		deviceScaleFactor: 1,
		...(mobileUa
			? {
					userAgent:
						'Mozilla/5.0 (iPhone; CPU iPhone OS 18_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.2 Mobile/15E148 Safari/604.1',
					isMobile: true,
					hasTouch: true,
				}
			: {}),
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

async function clickToolButton(page, pattern) {
	const navBtn = page.getByRole('button', { name: pattern });
	if (await navBtn.count()) {
		await navBtn.first().click();
		await page.waitForTimeout(320);
	}
}

const CAPTURE_SPECS = [
	// ── AUTH-01 (/welcome) ──
	{ key: 'AUTH-01/welcome-desktop', width: 1280, height: 800, auth: false, path: '/welcome' },
	{ key: 'AUTH-01/welcome-mobile', width: 390, height: 844, auth: false, path: '/welcome' },

	// ── AUTH-02..06 ──
	{ key: 'AUTH-02/register-desktop', width: 1280, height: 800, auth: false, path: '/register' },
	{
		key: 'AUTH-02/verify-desktop',
		width: 1280,
		height: 800,
		auth: false,
		path: '/verify',
		extraCookies: [{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) }],
	},
	{
		key: 'AUTH-02/verify-error',
		width: 1280,
		height: 800,
		auth: false,
		path: '/verify',
		before: () => { state.challengeExpired = true; },
		after: () => { state.challengeExpired = false; },
		extraCookies: [{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) }],
	},
	{ key: 'AUTH-02/register-mobile', width: 390, height: 844, auth: false, path: '/register' },
	{
		key: 'AUTH-02/verify-mobile',
		width: 390,
		height: 844,
		auth: false,
		path: '/verify',
		extraCookies: [{ name: 'pending_sign_in', value: JSON.stringify({ challengeId: 'chg-demo', email: 'budi@warungkopi.id', isNew: true, redirectTo: '/', from: 'register' }) }],
	},
	{ key: 'AUTH-03/signin-desktop', width: 1280, height: 800, auth: false, path: '/sign-in' },
	{ key: 'AUTH-03/signin-password', width: 1280, height: 800, auth: false, path: '/sign-in?with=password' },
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
	{ key: 'AUTH-03/signin-mobile', width: 390, height: 844, auth: false, path: '/sign-in' },
	{ key: 'AUTH-04/forgot-desktop', width: 1280, height: 800, auth: false, path: '/forgot-password' },
	{ key: 'AUTH-04/reset-desktop', width: 1280, height: 800, auth: false, path: '/reset-password?token=demo-reset-token' },
	{ key: 'AUTH-04/reset-expired', width: 1280, height: 800, auth: false, path: '/reset-password' },
	{ key: 'AUTH-04/forgot-mobile', width: 390, height: 844, auth: false, path: '/forgot-password' },
	{ key: 'AUTH-05/invite-signedout', width: 1280, height: 800, auth: false, path: '/invite/demo-warung' },
	{ key: 'AUTH-05/invite-signedin', width: 1280, height: 800, auth: true, path: '/invite/demo-warung' },
	{ key: 'AUTH-05/invite-mobile', width: 390, height: 844, auth: true, path: '/invite/demo-warung' },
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

	// ── AUTH-07 & AUTH-08 (Legal & Unsubscribe) ──
	{ key: 'AUTH-07/legal-settings-desktop', width: 1280, height: 800, auth: true, path: '/settings/legal' },
	{ key: 'AUTH-07/legal-settings-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/legal' },
	{ key: 'AUTH-08/legal-hub', width: 1280, height: 800, auth: false, path: '/legal' },
	{ key: 'AUTH-08/legal-doc', width: 1280, height: 800, auth: false, path: '/legal/ketentuan?lang=en' },
	{ key: 'AUTH-08/unsubscribe-desktop', width: 1280, height: 800, auth: false, path: `/unsubscribe/${UNSUB_TOKEN}` },
	{ key: 'AUTH-08/legal-doc-mobile', width: 390, height: 844, auth: false, path: '/legal/ketentuan?lang=en' },

	// ── MARKET-01..04 (Logged-out Waitlist, Manifesto, Beta-closed, Demo) ──
	{ key: 'MARKET-01/waitlist-desktop', width: 1280, height: 800, auth: false, path: '/waitlist' },
	{
		key: 'MARKET-01/waitlist-joined',
		width: 1280,
		height: 800,
		auth: false,
		path: '/waitlist/joined',
		extraCookies: [{ name: 'nm_wl_joined', value: encodeURIComponent(JSON.stringify({ email: 'budi@warungkopi.id', building: 'QRIS cashier & stock tracker' })) }],
	},
	{ key: 'MARKET-01/waitlist-verified', width: 1280, height: 800, auth: false, path: `/waitlist/verify/${VERIFY_TOKEN}` },
	{ key: 'MARKET-01/waitlist-mobile', width: 390, height: 844, auth: false, path: '/waitlist' },
	{ key: 'MARKET-02/manifesto-desktop', width: 1280, height: 800, auth: false, path: '/manifesto' },
	{ key: 'MARKET-02/manifesto-mobile', width: 390, height: 844, auth: false, path: '/manifesto' },
	{
		key: 'MARKET-03/beta-closed-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/beta-closed',
		before: () => { state.betaClosed = true; },
		after: () => { state.betaClosed = false; },
	},
	{
		key: 'MARKET-03/beta-closed-mobile',
		width: 390,
		height: 844,
		auth: true,
		path: '/beta-closed',
		before: () => { state.betaClosed = true; },
		after: () => { state.betaClosed = false; },
	},
	{ key: 'MARKET-04/play-desktop', width: 1280, height: 800, auth: false, path: '/play' },
	{ key: 'MARKET-04/play-mobile', width: 390, height: 844, auth: false, path: '/play' },

	// ── HOME-01..05 ──
	{ key: 'HOME-01/home-desktop', width: 1280, height: 800, auth: true, path: '/' },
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
	{ key: 'HOME-01/home-mobile', width: 390, height: 844, auth: true, path: '/' },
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
	{ key: 'HOME-02/crew-desktop', width: 1280, height: 800, auth: true, path: '/chats' },
	{ key: 'HOME-02/crew-mobile', width: 390, height: 844, auth: true, path: '/chats' },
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
			const wsBtn = page.getByRole('button', { name: /Personal|Warung Kopi/i });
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
			const newBtn = page.getByRole('button', { name: /^New$/i });
			if (await newBtn.count()) {
				await newBtn.first().click();
				await page.waitForTimeout(160);
				const item = page.getByRole('menuitem', { name: /New crew/i });
				if (await item.count()) await item.first().click();
				await page.waitForTimeout(280);
			}
		},
	},
	{
		key: 'HOME-05/new-crew-step2',
		width: 1280,
		height: 800,
		auth: true,
		path: '/chats',
		act: async (page) => {
			const newBtn = page.getByRole('button', { name: /^New$/i });
			if (await newBtn.count()) {
				await newBtn.first().click();
				await page.waitForTimeout(160);
				const item = page.getByRole('menuitem', { name: /New crew/i });
				if (await item.count()) await item.first().click();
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
			}
		},
	},
	{ key: 'HOME-05/crew-settings-desktop', width: 1280, height: 800, auth: true, path: '/settings/crew' },

	// ── CHAT-01..08 ──
	{ key: 'CHAT-01/chat-empty', width: 1280, height: 800, auth: true, path: '/chat/new?agent=money' },
	{ key: 'CHAT-01/chat-populated', width: 1280, height: 800, auth: true, path: `/chat/${SESSION_ID}` },
	{ key: 'CHAT-01/chat-mobile', width: 390, height: 844, auth: true, path: `/chat/${SESSION_ID}` },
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
	{ key: 'CHAT-06/chat-group-desktop', width: 1280, height: 800, auth: true, path: `/chat/${GROUP_SESSION_ID}` },
	{ key: 'CHAT-06/chat-group-mobile', width: 390, height: 844, auth: true, path: `/chat/${GROUP_SESSION_ID}` },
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
	{ key: 'CHAT-08/shared-public', width: 1280, height: 800, auth: true, path: '/shared/qa-share-token' },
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
	{ key: 'CHAT-08/shared-mobile', width: 390, height: 844, auth: true, path: '/shared/qa-share-token' },

	// ── APPS-01..04 (/projects & /projects/p1) ──
	{ key: 'APPS-01/projects-desktop', width: 1280, height: 800, auth: true, path: '/projects' },
	{ key: 'APPS-01/projects-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/projects' },
	{
		key: 'APPS-02/projects-new-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects',
		act: async (page) => {
			const btn = page.getByRole('button', { name: /New app|Create|New project|\+/i });
			if (await btn.count()) await btn.first().click();
			await page.waitForTimeout(280);
		},
	},
	{
		key: 'APPS-03/projects-manage-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1?open=settings',
	},
	{
		key: 'APPS-04/monitor-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Monitor/i),
	},
	{
		key: 'APPS-04/issues-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Issues/i),
	},

	// ── BUILD-01..09 (Build Workspace, Sora Studios, Code, Data, Publish/Rollback/Export, Collab) ──
	{ key: 'BUILD-01/workspace-desktop', width: 1280, height: 800, auth: true, path: '/projects/p1' },
	{ key: 'BUILD-01/workspace-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/projects/p1' },
	{ key: 'BUILD-02/sora-studio-desktop', width: 1280, height: 800, auth: true, path: `/chat/${SESSION_ID}/design` },
	{ key: 'BUILD-02/sora-studio-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: `/chat/${SESSION_ID}/design` },
	{ key: 'BUILD-03/deck-studio-desktop', width: 1280, height: 800, auth: true, path: '/projects/p-deck' },
	{ key: 'BUILD-03/deck-studio-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/projects/p-deck' },
	{ key: 'BUILD-04/video-studio-desktop', width: 1280, height: 800, auth: true, path: '/projects/p-video' },
	{ key: 'BUILD-04/video-studio-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/projects/p-video' },
	{ key: 'BUILD-05/code-desktop', width: 1280, height: 800, auth: true, path: '/projects/p1?open=code&file=src/routes/+page.svelte' },
	{
		key: 'BUILD-05/terminal-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1?open=code&file=src/lib/qris.ts',
	},
	{
		key: 'BUILD-06/database-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Database/i),
	},
	{
		key: 'BUILD-06/usage-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Usage/i),
	},
	{
		key: 'BUILD-07/deployments-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Deployments/i),
	},
	{
		key: 'BUILD-07/domain-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => clickToolButton(page, /Domain/i),
	},
	{
		key: 'BUILD-07/export-dialog',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1?open=export',
		act: async (page) => page.waitForTimeout(260),
	},
	{
		key: 'BUILD-08/presence-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		act: async (page) => {
			const presBtn = page.locator('button[aria-haspopup="dialog"]').first();
			if (await presBtn.count()) {
				await presBtn.click();
				await page.waitForTimeout(240);
			}
		},
	},
	{
		key: 'BUILD-09/queue-requests-desktop',
		width: 1280,
		height: 800,
		auth: true,
		path: '/projects/p1',
		before: () => { state.showQueueAndPublishReq = true; },
		after: () => { state.showQueueAndPublishReq = false; },
		act: async (page) => page.waitForTimeout(300),
	},

	// ── INBOX-01..02 ──
	{ key: 'INBOX-01/inbox-desktop', width: 1280, height: 800, auth: true, path: '/inbox' },
	{ key: 'INBOX-01/inbox-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/inbox' },
	{ key: 'INBOX-02/notifications-desktop', width: 1280, height: 800, auth: true, path: '/settings/notifications' },
	{ key: 'INBOX-02/notifications-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/notifications' },

	// ── SET-01..07 ──
	{ key: 'SET-01/profile-desktop', width: 1280, height: 800, auth: true, path: '/settings/profile' },
	{ key: 'SET-01/general-desktop', width: 1280, height: 800, auth: true, path: '/settings/general' },
	{ key: 'SET-01/settings-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings' },
	{ key: 'SET-02/models-desktop', width: 1280, height: 800, auth: true, path: '/settings/models' },
	{ key: 'SET-02/models-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/models' },
	{ key: 'SET-03/memory-desktop', width: 1280, height: 800, auth: true, path: '/settings/memory' },
	{ key: 'SET-03/memory-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/memory' },
	{ key: 'SET-04/connections-desktop', width: 1280, height: 800, auth: true, path: '/settings/connections' },
	{ key: 'SET-04/connections-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/connections' },
	{ key: 'SET-05/plan-desktop', width: 1280, height: 800, auth: true, path: '/settings/plan' },
	{ key: 'SET-05/plan-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/plan' },
	{ key: 'SET-06/workspaces-desktop', width: 1280, height: 800, auth: true, path: '/settings/workspaces' },
	{ key: 'SET-06/workspace-detail-desktop', width: 1280, height: 800, auth: true, path: '/settings/workspaces/org-2' },
	{ key: 'SET-06/workspaces-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/workspaces/org-2' },
	{ key: 'SET-07/genui-desktop', width: 1280, height: 800, auth: true, path: '/settings/gen-ui' },
	{ key: 'SET-07/genui-mobile', width: 390, height: 844, auth: true, mobileUa: true, path: '/settings/gen-ui' },

	// ── SYS-01 (run in dedicated fresh server pass so 30s maintenance cache is clean) ──
	{ key: 'SYS-01/maintenance-desktop', width: 1280, height: 800, auth: false, maintenancePass: true, path: '/maintenance' },
	{ key: 'SYS-01/maintenance-mobile', width: 390, height: 844, auth: false, maintenancePass: true, path: '/maintenance' },
];

const cap = (key) => ({
	dark: `docs/ux/flows/captures/${key}-dark.webp`,
	light: `docs/ux/flows/captures/${key}-light.webp`,
});

function buildCapturedManifests(capturedAt) {
	return {
		'AUTH-01': {
			version: 1,
			storyId: 'AUTH-01',
			route: '/welcome',
			capturedAt,
			sections: [
				{ id: 'auth-01-main', title: 'AUTH-01 — Logged-Out Landing & Prompt Handoff', frameIds: ['auth-01-desktop', 'auth-01-mobile'] },
			],
			frames: [
				{ id: 'auth-01-desktop', name: '1 · Welcome landing & try-a-prompt', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/welcome', agents: [], caption: 'Logged-out visitor explores UMKM showcase apps, Rp plans, and types a first prompt (?q= stashed into sign-up).', captures: cap('AUTH-01/welcome-desktop') },
				{ id: 'auth-01-mobile', name: 'Mobile · Welcome landing (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/welcome', agents: [], caption: '390px single-column landing with 44px Sign in / Try free CTAs.', captures: cap('AUTH-01/welcome-mobile') },
			],
			edges: [
				{ id: 'auth-01-e1', fromFrameId: 'auth-01-desktop', toFrameId: 'auth-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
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
				{ id: 'auth-02-e1', fromFrameId: 'auth-02-register', toFrameId: 'auth-02-verify', fromSide: 'right', toSide: 'left', label: 'Create account', kind: 'happy' },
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
				{ id: 'auth-03-e2', fromFrameId: 'auth-03-password', toFrameId: 'auth-03-error', fromSide: 'bottom', toSide: 'top', label: 'Sign in', kind: 'error' },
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
				{ id: 'auth-04-e1', fromFrameId: 'auth-04-forgot', toFrameId: 'auth-04-reset', fromSide: 'right', toSide: 'left', label: 'Send reset link', kind: 'happy' },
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
				{ id: 'auth-06-desktop', title: 'AUTH-06 — First-run Onboarding (Seeds Crew Profile Memory)', frameIds: ['auth-06-name', 'auth-06-business', 'auth-06-finish'] },
				{ id: 'auth-06-mobile', title: 'Mobile 390px Onboarding', frameIds: ['auth-06-business-mob', 'auth-06-finish-mob'] },
			],
			frames: [
				{ id: 'auth-06-name', name: '1 · Name your profile', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=name', agents: ['nomi'], caption: 'First-run display name step on OnboardingShell.', captures: cap('AUTH-06/step-name') },
				{ id: 'auth-06-business', name: '2 · Workspace & live preview', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=business', agents: ['nomi', 'rena', 'koda'], caption: 'Workspace name + category + team size written to PUT /api/memory/profile for all crew.', captures: cap('AUTH-06/step-business') },
				{ id: 'auth-06-finish', name: '3 · Plan offer & finish', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/first-run?step=finish', agents: ['nomi'], caption: 'Accordion Rp plan comparison with Start free or Upgrade CTA.', captures: cap('AUTH-06/step-finish') },
				{ id: 'auth-06-business-mob', name: 'Mobile · Workspace setup', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/first-run?step=business', caption: '390px mobile workspace setup.', captures: cap('AUTH-06/step-business-mobile') },
				{ id: 'auth-06-finish-mob', name: 'Mobile · Plan offer', x: 1940, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/first-run?step=finish', caption: '390px mobile accordion paywall.', captures: cap('AUTH-06/step-finish-mobile') },
			],
			edges: [
				{ id: 'auth-06-e1', fromFrameId: 'auth-06-name', toFrameId: 'auth-06-business', fromSide: 'right', toSide: 'left', label: 'Continue', kind: 'happy' },
				{ id: 'auth-06-e2', fromFrameId: 'auth-06-business', toFrameId: 'auth-06-finish', fromSide: 'right', toSide: 'left', label: 'Continue', kind: 'happy' },
				{ id: 'auth-06-e3', fromFrameId: 'auth-06-business-mob', toFrameId: 'auth-06-finish-mob', fromSide: 'right', toSide: 'left', label: 'Continue on phone', kind: 'happy' },
			],
		},
		'AUTH-07': {
			version: 1,
			storyId: 'AUTH-07',
			route: '/(app)/settings/legal',
			capturedAt,
			sections: [
				{ id: 'auth-07-main', title: 'AUTH-07 — Explicit Terms, UU PDP Privacy & Versioned Consent', frameIds: ['auth-07-register', 'auth-07-settings', 'auth-07-mobile'] },
			],
			frames: [
				{ id: 'auth-07-register', name: '1 · Sign-up legal & 18+ consent', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/register', caption: 'Explicit Terms, Privacy Policy (UU PDP), and 18+ links during account creation.', captures: cap('AUTH-02/register-desktop') },
				{ id: 'auth-07-settings', name: '2 · Accepted versions & portability (/settings/legal)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/legal', caption: 'Shows exact accepted versions, acceptance timestamps, and UU PDP export/delete options.', captures: cap('AUTH-07/legal-settings-desktop') },
				{ id: 'auth-07-mobile', name: 'Mobile · Legal & consent status', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/legal', caption: '390px Settings › Legal screen.', captures: cap('AUTH-07/legal-settings-mobile') },
			],
			edges: [
				{ id: 'auth-07-e1', fromFrameId: 'auth-07-register', toFrameId: 'auth-07-settings', fromSide: 'right', toSide: 'left', label: 'Accept & inspect in Settings', kind: 'happy' },
				{ id: 'auth-07-e2', fromFrameId: 'auth-07-settings', toFrameId: 'auth-07-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'AUTH-08': {
			version: 1,
			storyId: 'AUTH-08',
			route: '/legal',
			capturedAt,
			sections: [
				{ id: 'auth-08-main', title: 'AUTH-08 — Logged-Out Legal Hub, Version Archive & 1-Click Unsubscribe', frameIds: ['auth-08-hub', 'auth-08-doc', 'auth-08-unsub', 'auth-08-mobile'] },
			],
			frames: [
				{ id: 'auth-08-hub', name: '1 · Public Legal Hub (/legal)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/legal', caption: 'All published policies with plain-language summaries and effective dates (logged out).', captures: cap('AUTH-08/legal-hub') },
				{ id: 'auth-08-doc', name: '2 · Versioned Policy Reader (/legal/ketentuan)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/legal/ketentuan?lang=en', caption: '68ch reader with ID/EN switch, version archive, and downloadable PDF.', captures: cap('AUTH-08/legal-doc') },
				{ id: 'auth-08-unsub', name: '3 · One-click Unsubscribe (/unsubscribe/[token])', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/unsubscribe/${UNSUB_TOKEN}`, caption: 'Stop marketing/digest emails without signing in.', captures: cap('AUTH-08/unsubscribe-desktop') },
				{ id: 'auth-08-mobile', name: 'Mobile · Policy Reader (390px)', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/legal/ketentuan?lang=en', caption: '390px mobile legal document with zero horizontal overflow.', captures: cap('AUTH-08/legal-doc-mobile') },
			],
			edges: [
				{ id: 'auth-08-e1', fromFrameId: 'auth-08-hub', toFrameId: 'auth-08-doc', fromSide: 'right', toSide: 'left', label: 'Open document', kind: 'happy' },
				{ id: 'auth-08-e2', fromFrameId: 'auth-08-doc', toFrameId: 'auth-08-unsub', fromSide: 'right', toSide: 'left', label: 'Email footer link', kind: 'branch' },
				{ id: 'auth-08-e3', fromFrameId: 'auth-08-doc', toFrameId: 'auth-08-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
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
				{ id: 'home-01-desktop', name: '1 · Home workspace', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', agents: ['nomi', 'rena'], caption: 'Sidebar with crew grid + groups, greeting, PromptComposer, and Today strip.', captures: cap('HOME-01/home-desktop') },
				{ id: 'home-01-mention', name: '2 · @ Crew summon picker', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', agents: ['nomi', 'dana', 'koda', 'sora'], caption: 'Clicking @ opens crew mention picker to route directly or start a group chat.', captures: cap('HOME-01/home-mention') },
				{ id: 'home-01-mobile', name: 'Mobile · Home composer', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', agents: ['nomi'], caption: '390px home with Continue strip and sticky composer.', captures: cap('HOME-01/home-mobile') },
				{ id: 'home-01-drawer', name: 'Mobile · Minimalist drawer', x: 520, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Slide-in minimalist MobileDrawer with Crew, Apps, Inbox, and profile.', captures: cap('HOME-01/home-mobile-drawer') },
			],
			edges: [
				{ id: 'home-01-e1', fromFrameId: 'home-01-desktop', toFrameId: 'home-01-mention', fromSide: 'right', toSide: 'left', label: 'Mention crew', kind: 'happy' },
				{ id: 'home-01-e2', fromFrameId: 'home-01-mobile', toFrameId: 'home-01-drawer', fromSide: 'right', toSide: 'left', label: 'Open menu', kind: 'branch' },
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
				{ id: 'home-02-desktop', name: '1 · Crew directory (Desktop)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', agents: ['nomi', 'rena', 'sora', 'koda', 'iris', 'dana'], caption: 'Direct 1:1 crew cards, active multi-crew groups, and + New crew trigger.', captures: cap('HOME-02/crew-desktop') },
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
				{ id: 'home-03-e1', fromFrameId: 'home-03-home', toFrameId: 'home-03-palette', fromSide: 'right', toSide: 'left', label: 'Search', kind: 'happy' },
			],
		},
		'HOME-04': {
			version: 1,
			storyId: 'HOME-04',
			route: '/(app)',
			capturedAt,
			sections: [
				{ id: 'home-04-main', title: 'HOME-04 — Switch Workspace', frameIds: ['home-04-switcher', 'home-04-settings', 'home-04-mobile'] },
			],
			frames: [
				{ id: 'home-04-switcher', name: '1 · Workspace switcher popover', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/', caption: 'Switch between Personal and Warung Kopi Team from the sidebar header.', captures: cap('HOME-04/workspace-switcher') },
				{ id: 'home-04-settings', name: '2 · Workspaces settings (/settings/workspaces)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/workspaces', caption: 'Create new workspaces and inspect member/project counts.', captures: cap('SET-06/workspaces-desktop') },
				{ id: 'home-04-mobile', name: 'Mobile · Drawer workspace switcher', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/', caption: 'Workspace switcher inside the minimalist mobile drawer.', captures: cap('HOME-01/home-mobile-drawer') },
			],
			edges: [
				{ id: 'home-04-e1', fromFrameId: 'home-04-switcher', toFrameId: 'home-04-settings', fromSide: 'right', toSide: 'left', label: 'Manage workspaces', kind: 'happy' },
				{ id: 'home-04-e2', fromFrameId: 'home-04-settings', toFrameId: 'home-04-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'HOME-05': {
			version: 1,
			storyId: 'HOME-05',
			route: '/(app)/settings/crew',
			capturedAt,
			sections: [
				{ id: 'home-05-main', title: 'HOME-05 — Create & Tune Custom Crew Members', frameIds: ['home-05-step1', 'home-05-step2', 'home-05-tune'] },
			],
			frames: [
				{ id: 'home-05-step1', name: '1 · Describe custom crew job', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'Step 1: Describe the custom crew member job in plain words.', captures: cap('HOME-05/new-crew-step1') },
				{ id: 'home-05-step2', name: '2 · Name, mascot shape & palette', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/chats', caption: 'Step 2: Pick a custom name, animated mascot shape, and color tone.', captures: cap('HOME-05/new-crew-step2') },
				{ id: 'home-05-tune', name: '3 · Tune soul, skills & permissions (/settings/crew)', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/crew', caption: 'Enable/disable crew members and configure custom dynamic_agents skills.', captures: cap('HOME-05/crew-settings-desktop') },
			],
			edges: [
				{ id: 'home-05-e1', fromFrameId: 'home-05-step1', toFrameId: 'home-05-step2', fromSide: 'right', toSide: 'left', label: 'Next', kind: 'happy' },
				{ id: 'home-05-e2', fromFrameId: 'home-05-step2', toFrameId: 'home-05-tune', fromSide: 'right', toSide: 'left', label: 'Create & tune crew', kind: 'happy' },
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
				{ id: 'chat-01-empty', name: '1 · Empty 1:1 DM (Construct style)', x: 0, y: 0, width: 1280, height: 800, state: 'empty', viewport: 'desktop', platform: 'web', liveRoute: '/chat/new?agent=money', agents: ['dana'], caption: 'Clean centered mascot intro with persistent memory before first message.', captures: cap('CHAT-01/chat-empty') },
				{ id: 'chat-01-populated', name: '2 · Active conversation', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['dana'], caption: 'Clean borderless top bar, user bubble + Dana reply, and PromptComposer.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-01-mobile', name: '3 · Mobile 390px chat', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['dana'], caption: 'Native-feeling 390px mobile thread with floating pill header and composer.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-01-e1', fromFrameId: 'chat-01-empty', toFrameId: 'chat-01-populated', fromSide: 'right', toSide: 'left', label: 'Send', kind: 'happy' },
				{ id: 'chat-01-e2', fromFrameId: 'chat-01-populated', toFrameId: 'chat-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-02': {
			version: 1,
			storyId: 'CHAT-02',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-02-main', title: 'CHAT-02 — Rena Discovery, Plan Review & Run Plan', frameIds: ['chat-02-desktop', 'chat-02-build', 'chat-02-mobile'] },
			],
			frames: [
				{ id: 'chat-02-desktop', name: '1 · Crew plan & structured scope', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['rena'], caption: 'Rena clarifies scope (ask_user) and posts Stage::PlanReview before execution.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-02-build', name: '2 · Approved plan executes in Build', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['rena', 'sora', 'koda'], caption: 'Clicking Run Plan transitions to Stage::PlanAgreed and dispatches Sora / Koda.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'chat-02-mobile', name: 'Mobile · Plan thread', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['rena'], caption: '390px mobile chat review.', captures: cap('CHAT-01/chat-mobile') },
			],
			edges: [
				{ id: 'chat-02-e1', fromFrameId: 'chat-02-desktop', toFrameId: 'chat-02-build', fromSide: 'right', toSide: 'left', label: 'Run Plan → Build', kind: 'happy' },
				{ id: 'chat-02-e2', fromFrameId: 'chat-02-build', toFrameId: 'chat-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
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
				{ id: 'chat-03-desktop', name: '1 · Formatted crew response', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['dana'], caption: 'Readable typography, bulleted IDR numbers, bold totals, and reply action bar.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-03-mobile', name: '2 · Mobile formatted response', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['dana'], caption: '390px mobile readable prose.', captures: cap('CHAT-01/chat-mobile') },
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
				{ id: 'chat-04-main', title: 'CHAT-04 — Files, Attachments & Voice Notes (Maya)', frameIds: ['chat-04-desktop', 'chat-04-mobile'] },
			],
			frames: [
				{ id: 'chat-04-desktop', name: '1 · PDF attachment read by Maya / Dana', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['maya', 'dana'], caption: 'Uploaded PDF chip in user message + attach/voice buttons in composer.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-04-mobile', name: '2 · Mobile attachments & voice', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['maya'], caption: '390px mobile composer with + attach and mic controls.', captures: cap('CHAT-01/chat-mobile') },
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
				{ id: 'chat-06-group', name: '1 · Dana & Koda group chat', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, agents: ['dana', 'koda'], caption: 'Multiple crew members collaborate inside one group session via delegate_to_agent.', captures: cap('CHAT-06/chat-group-desktop') },
				{ id: 'chat-06-mobile', name: '2 · Mobile group chat', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, agents: ['dana', 'koda'], caption: '390px mobile multi-crew thread.', captures: cap('CHAT-06/chat-group-mobile') },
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
				{ id: 'chat-08-public', name: '2 · Public shared page (Logged out OK)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', caption: 'Owner view counter banner, readable messages, and shared file chips.', captures: cap('CHAT-08/shared-public') },
				{ id: 'chat-08-report', name: '3 · Report shared page', x: 2840, y: 0, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', caption: 'Inline abuse/privacy report dialog on /shared/[token].', captures: cap('CHAT-08/shared-report') },
				{ id: 'chat-08-mobile', name: 'Mobile · Public shared page', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/shared/qa-share-token', caption: '390px mobile shared chat view.', captures: cap('CHAT-08/shared-mobile') },
			],
			edges: [
				{ id: 'chat-08-e1', fromFrameId: 'chat-08-dialog', toFrameId: 'chat-08-public', fromSide: 'right', toSide: 'left', label: 'Create link', kind: 'happy' },
				{ id: 'chat-08-e2', fromFrameId: 'chat-08-public', toFrameId: 'chat-08-report', fromSide: 'right', toSide: 'left', label: 'Report this page', kind: 'error' },
				{ id: 'chat-08-e3', fromFrameId: 'chat-08-public', toFrameId: 'chat-08-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'CHAT-09': {
			version: 1,
			storyId: 'CHAT-09',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-09-main', title: 'CHAT-09 — Specialist Crew Results & Handoffs', frameIds: ['chat-09-group', 'chat-09-mobile'] },
			],
			frames: [
				{ id: 'chat-09-group', name: '1 · Dana & Koda specialist turns', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, agents: ['dana', 'koda', 'tara', 'raga'], caption: 'Specialist mascots answer sequentially with distinct structured identities.', captures: cap('CHAT-06/chat-group-desktop') },
				{ id: 'chat-09-mobile', name: '2 · Mobile specialist replies', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${GROUP_SESSION_ID}`, agents: ['dana', 'koda'], caption: '390px mobile specialist thread.', captures: cap('CHAT-06/chat-group-mobile') },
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
				{ id: 'chat-10-main', title: 'CHAT-10 — Artifact, Studio & Build Responses', frameIds: ['chat-10-chat', 'chat-10-shared', 'chat-10-build'] },
			],
			frames: [
				{ id: 'chat-10-chat', name: '1 · Reply with crew-generated artifact', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['maya', 'dana'], caption: 'Crew attaches generated CSV/PDF files and ProjectLink cards directly inside replies.', captures: cap('CHAT-01/chat-populated') },
				{ id: 'chat-10-shared', name: '2 · Downloadable crew files', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/shared/qa-share-token', agents: ['maya'], caption: 'Made-by-crew CSV and PDF artifacts with clean size/page metadata.', captures: cap('CHAT-08/shared-public') },
				{ id: 'chat-10-build', name: '3 · Open built app in Workspace', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'ProjectLink card opens the live Build workspace directly.', captures: cap('BUILD-01/workspace-desktop') },
			],
			edges: [
				{ id: 'chat-10-e1', fromFrameId: 'chat-10-chat', toFrameId: 'chat-10-shared', fromSide: 'right', toSide: 'left', label: 'Open file artifact', kind: 'happy' },
				{ id: 'chat-10-e2', fromFrameId: 'chat-10-shared', toFrameId: 'chat-10-build', fromSide: 'right', toSide: 'left', label: 'Open app workspace', kind: 'branch' },
			],
		},
		'CHAT-11': {
			version: 1,
			storyId: 'CHAT-11',
			route: '/(app)/chat/[id]',
			capturedAt,
			sections: [
				{ id: 'chat-11-main', title: 'CHAT-11 — Honest Failures, Supervisor Stop & Recovery', frameIds: ['chat-11-offline', 'chat-11-retry'] },
			],
			frames: [
				{ id: 'chat-11-offline', name: '1 · Plain-language network notice', x: 0, y: 0, width: 1280, height: 800, state: 'error', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['supervisor'], caption: 'Zero raw HTTP status codes — clear human message with draft intact.', captures: cap('CHAT-07/chat-offline-desktop') },
				{ id: 'chat-11-retry', name: '2 · Retry with another model', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}`, agents: ['nomi'], caption: 'Recover immediately via Retry or Try another model.', captures: cap('CHAT-05/chat-regen') },
			],
			edges: [
				{ id: 'chat-11-e1', fromFrameId: 'chat-11-offline', toFrameId: 'chat-11-retry', fromSide: 'right', toSide: 'left', label: 'Reconnect & retry', kind: 'happy' },
			],
		},

		// ── BUILD-01..09 ──
		'BUILD-01': {
			version: 1,
			storyId: 'BUILD-01',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-01-main', title: 'BUILD-01 — Build App with Koda & Live Preview', frameIds: ['build-01-desktop', 'build-01-mobile'] },
			],
			frames: [
				{ id: 'build-01-desktop', name: '1 · Split Koda Chat + Live App Preview', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'Koda writes files, configures Relay Postgres, and streams live Warung Kopi POS v3 preview.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'build-01-mobile', name: 'Mobile · Chat | Preview Workspace (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: '390px PhoneWorkspace with one-tap Chat | Preview toggle and Publish bar.', captures: cap('BUILD-01/workspace-mobile') },
			],
			edges: [
				{ id: 'build-01-e1', fromFrameId: 'build-01-desktop', toFrameId: 'build-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-02': {
			version: 1,
			storyId: 'BUILD-02',
			route: '/(app)/chat/[id]/design',
			capturedAt,
			sections: [
				{ id: 'build-02-main', title: 'BUILD-02 — Compare 3 Visual Directions with Sora → Handoff to Koda', frameIds: ['build-02-desktop', 'build-02-handoff', 'build-02-mobile'] },
			],
			frames: [
				{ id: 'build-02-desktop', name: '1 · Sora 3-Direction Design Studio', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/chat/${SESSION_ID}/design`, agents: ['sora'], caption: 'Compare Design 1, Design 2, Design 3 side by side, swap palettes (0 LLM), and select direction.', captures: cap('BUILD-02/sora-studio-desktop') },
				{ id: 'build-02-handoff', name: '2 · Koda Builds Selected Direction', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['sora', 'koda'], caption: 'Atomic design-system.json handoff dispatches Koda to build the approved design.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'build-02-mobile', name: 'Mobile · Sora Direction Picker (390px)', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: `/chat/${SESSION_ID}/design`, agents: ['sora'], caption: '390px horizontal direction picker with 44px Build with Design CTA.', captures: cap('BUILD-02/sora-studio-mobile') },
			],
			edges: [
				{ id: 'build-02-e1', fromFrameId: 'build-02-desktop', toFrameId: 'build-02-handoff', fromSide: 'right', toSide: 'left', label: 'Build with Design 2 →', kind: 'happy' },
				{ id: 'build-02-e2', fromFrameId: 'build-02-desktop', toFrameId: 'build-02-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-03': {
			version: 1,
			storyId: 'BUILD-03',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-03-main', title: 'BUILD-03 — Sora Presentation Deck Studio & PDF/PPTX Export', frameIds: ['build-03-desktop', 'build-03-mobile'] },
			],
			frames: [
				{ id: 'build-03-desktop', name: '1 · Deck Studio (Sora End-to-End)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p-deck', agents: ['sora'], caption: 'Sora crafts and edits 16:9 HTML slides with speaker notes and PDF/PPTX export.', captures: cap('BUILD-03/deck-studio-desktop') },
				{ id: 'build-03-mobile', name: 'Mobile · Deck Studio (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p-deck', agents: ['sora'], caption: '390px slide viewer and Sora chat switcher.', captures: cap('BUILD-03/deck-studio-mobile') },
			],
			edges: [
				{ id: 'build-03-e1', fromFrameId: 'build-03-desktop', toFrameId: 'build-03-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-04': {
			version: 1,
			storyId: 'BUILD-04',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-04-main', title: 'BUILD-04 — Sora Video Maker Studio & MP4 Export', frameIds: ['build-04-desktop', 'build-04-mobile'] },
			],
			frames: [
				{ id: 'build-04-desktop', name: '1 · Video Studio Scene Timeline (Sora)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p-video', agents: ['sora'], caption: 'Sora composes multi-scene 1080p 30fps motion video with per-scene scrubbing and MP4 export.', captures: cap('BUILD-04/video-studio-desktop') },
				{ id: 'build-04-mobile', name: 'Mobile · Video Studio (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p-video', agents: ['sora'], caption: '390px mobile scene playback and Sora revision chat.', captures: cap('BUILD-04/video-studio-mobile') },
			],
			edges: [
				{ id: 'build-04-e1', fromFrameId: 'build-04-desktop', toFrameId: 'build-04-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-05': {
			version: 1,
			storyId: 'BUILD-05',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-05-main', title: 'BUILD-05 — Read Code, Quote Files to Koda & Inspect Logs', frameIds: ['build-05-svelte', 'build-05-ts', 'build-05-mobile'] },
			],
			frames: [
				{ id: 'build-05-svelte', name: '1 · File Tree & Svelte Route Code', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1?open=code&file=src/routes/+page.svelte', agents: ['koda'], caption: 'Browse ProjectStore files, quote lines into Koda chat, and inspect sandbox logs.', captures: cap('BUILD-05/code-desktop') },
				{ id: 'build-05-ts', name: '2 · QRIS Module & Runtime Logs', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1?open=code&file=src/lib/qris.ts', agents: ['koda', 'iris'], caption: 'Inspect backend/helper modules and runtime output.', captures: cap('BUILD-05/terminal-desktop') },
				{ id: 'build-05-mobile', name: 'Mobile · Build Tools & Code', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: '390px mobile workspace tools.', captures: cap('BUILD-01/workspace-mobile') },
			],
			edges: [
				{ id: 'build-05-e1', fromFrameId: 'build-05-svelte', toFrameId: 'build-05-ts', fromSide: 'right', toSide: 'left', label: 'Select src/lib/qris.ts', kind: 'happy' },
				{ id: 'build-05-e2', fromFrameId: 'build-05-ts', toFrameId: 'build-05-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-06': {
			version: 1,
			storyId: 'BUILD-06',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-06-main', title: 'BUILD-06 — Relay Database Studio, Secrets & Usage (Iris & Koda)', frameIds: ['build-06-db', 'build-06-usage', 'build-06-mobile'] },
			],
			frames: [
				{ id: 'build-06-db', name: '1 · Database Studio (Tables, SQL, RLS, Buckets, Auth)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda', 'iris'], caption: 'Dev vs Prod tables (orders, menu_items), SQL editor, Relay storage buckets, and Auth.', captures: cap('BUILD-06/database-desktop') },
				{ id: 'build-06-usage', name: '2 · Project Token Usage & Spend in Rp', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['iris'], caption: 'Per-model and per-collaborator build spend converted to IDR.', captures: cap('BUILD-06/usage-desktop') },
				{ id: 'build-06-mobile', name: 'Mobile · Workspace Tools Sheet', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p1', agents: ['iris'], caption: '390px mobile access to Database and Monitor sheets.', captures: cap('BUILD-01/workspace-mobile') },
			],
			edges: [
				{ id: 'build-06-e1', fromFrameId: 'build-06-db', toFrameId: 'build-06-usage', fromSide: 'right', toSide: 'left', label: 'Open Usage', kind: 'happy' },
				{ id: 'build-06-e2', fromFrameId: 'build-06-usage', toFrameId: 'build-06-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-07': {
			version: 1,
			storyId: 'BUILD-07',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-07-deploy', title: 'BUILD-07 — Publish Live, 1s Rollback, Custom Domain & Full Repo Export', frameIds: ['build-07-deployments', 'build-07-domain', 'build-07-export', 'build-07-mobile'] },
			],
			frames: [
				{ id: 'build-07-deployments', name: '1 · Deployments & 1s Zero-Rebuild Rollback', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda', 'rena'], caption: 'Cloudflare Workers for Platforms / Shipyard publish history (v3 Live, 1-click Roll back to v2/v1).', captures: cap('BUILD-07/deployments-desktop') },
				{ id: 'build-07-domain', name: '2 · Subdomain & Custom Domain DNS', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', caption: 'Manage warungkopi.apps.nomi.build and verified custom domain kasir.warungkopi.id.', captures: cap('BUILD-07/domain-desktop') },
				{ id: 'build-07-export', name: '3 · Take My Code With Me (.zip, GitHub Push, .sql)', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1?open=export', caption: 'Deterministic streaming .zip download, commit to GitHub repo, and Postgres .sql dump.', captures: cap('BUILD-07/export-dialog') },
				{ id: 'build-07-mobile', name: 'Mobile · Publish & Tools Bar (390px)', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: '390px mobile Publish CTA and bottom-sheet Deployments/Export.', captures: cap('BUILD-01/workspace-mobile') },
			],
			edges: [
				{ id: 'build-07-e1', fromFrameId: 'build-07-deployments', toFrameId: 'build-07-domain', fromSide: 'right', toSide: 'left', label: 'Configure Domain', kind: 'happy' },
				{ id: 'build-07-e2', fromFrameId: 'build-07-domain', toFrameId: 'build-07-export', fromSide: 'right', toSide: 'left', label: 'Export .zip / GitHub', kind: 'happy' },
				{ id: 'build-07-e3', fromFrameId: 'build-07-deployments', toFrameId: 'build-07-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-08': {
			version: 1,
			storyId: 'BUILD-08',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-08-main', title: 'BUILD-08 — Multiplayer Presence, Live Cursors & Follow Mode', frameIds: ['build-08-presence', 'build-08-mobile'] },
			],
			frames: [
				{ id: 'build-08-presence', name: '1 · Active Collaborators & Follow Popover', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'See Siti Rahma (Preview) and Andi Wijaya (Code) live in the bar and click to Follow.', captures: cap('BUILD-08/presence-desktop') },
				{ id: 'build-08-mobile', name: 'Mobile · Collaborator Presence', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects/p1', caption: '390px mobile workspace presence.', captures: cap('BUILD-01/workspace-mobile') },
			],
			edges: [
				{ id: 'build-08-e1', fromFrameId: 'build-08-presence', toFrameId: 'build-08-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'BUILD-09': {
			version: 1,
			storyId: 'BUILD-09',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'build-09-main', title: 'BUILD-09 — Ordered Koda Turn Queue & Owner Publish Approvals', frameIds: ['build-09-queue', 'build-09-deployed'] },
			],
			frames: [
				{ id: 'build-09-queue', name: '1 · FIFO Prompt Queue & Publish Request Card', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'Prompts queue sequentially for Koda while owner reviews Siti Rahma publish request.', captures: cap('BUILD-09/queue-requests-desktop') },
				{ id: 'build-09-deployed', name: '2 · Approved & Published to Live URL', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'Owner approval triggers live production deploy recorded in Deployments.', captures: cap('BUILD-07/deployments-desktop') },
			],
			edges: [
				{ id: 'build-09-e1', fromFrameId: 'build-09-queue', toFrameId: 'build-09-deployed', fromSide: 'right', toSide: 'left', label: 'Approve & Publish', kind: 'happy' },
			],
		},

		// ── APPS-01..04 ──
		'APPS-01': {
			version: 1,
			storyId: 'APPS-01',
			route: '/(app)/projects',
			capturedAt,
			sections: [
				{ id: 'apps-01-main', title: 'APPS-01 — Apps Hub: Search, Filter & Open Workspace', frameIds: ['apps-01-desktop', 'apps-01-mobile'] },
			],
			frames: [
				{ id: 'apps-01-desktop', name: '1 · Apps Grid (Web, Presentation, Video)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', agents: ['koda', 'sora'], caption: 'Filter All / Live / Building apps with live status badges and instant Open or Export.', captures: cap('APPS-01/projects-desktop') },
				{ id: 'apps-01-mobile', name: 'Mobile · Apps Hub (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects', caption: '390px single-column v4 app cards with bottom search pill.', captures: cap('APPS-01/projects-mobile') },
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
				{ id: 'apps-02-main', title: 'APPS-02 — Create Web / Deck / Video App or Import GitHub Repo', frameIds: ['apps-02-create', 'apps-02-workspace', 'apps-02-mobile'] },
			],
			frames: [
				{ id: 'apps-02-create', name: '1 · Start New App or Import Repo', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', agents: ['rena', 'sora', 'koda'], caption: 'Pick Web app (Rena/Koda), Presentation or Video (Sora), or import from GitHub.', captures: cap('APPS-02/projects-new-desktop') },
				{ id: 'apps-02-workspace', name: '2 · Opens in Build Workspace', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'Koda scaffolds or reviews the imported repo in /projects/[id].', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'apps-02-mobile', name: 'Mobile · Create App Sheet (390px)', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects', caption: '390px Apps screen with + trigger.', captures: cap('APPS-01/projects-mobile') },
			],
			edges: [
				{ id: 'apps-02-e1', fromFrameId: 'apps-02-create', toFrameId: 'apps-02-workspace', fromSide: 'right', toSide: 'left', label: 'Start building', kind: 'happy' },
				{ id: 'apps-02-e2', fromFrameId: 'apps-02-create', toFrameId: 'apps-02-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'APPS-03': {
			version: 1,
			storyId: 'APPS-03',
			route: '/(app)/projects',
			capturedAt,
			sections: [
				{ id: 'apps-03-main', title: 'APPS-03 — Rename, Move Workspace, Transfer Ownership or Delete App', frameIds: ['apps-03-list', 'apps-03-settings', 'apps-03-mobile'] },
			],
			frames: [
				{ id: 'apps-03-list', name: '1 · App Card Housekeeping Actions', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects', caption: 'Card menu for Rename, Duplicate, Move workspace, or Delete.', captures: cap('APPS-01/projects-desktop') },
				{ id: 'apps-03-settings', name: '2 · Project Settings, Transfer, Takedown & Typed Delete', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1?open=settings', caption: 'States exact impact on live URL, database, and collaborators before typed confirmation.', captures: cap('APPS-03/projects-manage-desktop') },
				{ id: 'apps-03-mobile', name: 'Mobile · App Management (390px)', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/projects', caption: '390px mobile card actions.', captures: cap('APPS-01/projects-mobile') },
			],
			edges: [
				{ id: 'apps-03-e1', fromFrameId: 'apps-03-list', toFrameId: 'apps-03-settings', fromSide: 'right', toSide: 'left', label: 'Project settings', kind: 'happy' },
				{ id: 'apps-03-e2', fromFrameId: 'apps-03-settings', toFrameId: 'apps-03-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'APPS-04': {
			version: 1,
			storyId: 'APPS-04',
			route: '/(app)/projects/[id]',
			capturedAt,
			sections: [
				{ id: 'apps-04-main', title: 'APPS-04 — Live App Traffic, Health & Kanban Issues (Iris → Koda)', frameIds: ['apps-04-monitor', 'apps-04-issues'] },
			],
			frames: [
				{ id: 'apps-04-monitor', name: '1 · Live Traffic, Uptime & Client Errors (Monitor)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['iris', 'koda'], caption: 'Visitors, p95 latency, container memory/CPU, runtime errors, and Ask Koda to fix.', captures: cap('APPS-04/monitor-desktop') },
				{ id: 'apps-04-issues', name: '2 · Project Issue Board (Ready to dev → Koda)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['iris', 'koda'], caption: 'Moving an issue to Ready to dev dispatches Koda via issue_worker.rs.', captures: cap('APPS-04/issues-desktop') },
			],
			edges: [
				{ id: 'apps-04-e1', fromFrameId: 'apps-04-monitor', toFrameId: 'apps-04-issues', fromSide: 'right', toSide: 'left', label: 'Track & dispatch fix', kind: 'happy' },
			],
		},

		// ── INBOX-01..02 ──
		'INBOX-01': {
			version: 1,
			storyId: 'INBOX-01',
			route: '/(app)/inbox',
			capturedAt,
			sections: [
				{ id: 'inbox-01-main', title: 'INBOX-01 — Unified Inbox: Approvals, Kala Reminders & Build Updates', frameIds: ['inbox-01-desktop', 'inbox-01-mobile'] },
			],
			frames: [
				{ id: 'inbox-01-desktop', name: '1 · Inbox (Needs You, Reminders, Scheduled Crew)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/inbox', agents: ['tara', 'kala', 'koda', 'dana'], caption: 'Filter All / Needs you / Reminders / Updates and add quick natural-language reminders.', captures: cap('INBOX-01/inbox-desktop') },
				{ id: 'inbox-01-mobile', name: 'Mobile · Inbox (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/inbox', agents: ['kala'], caption: '390px mobile Inbox with snap-scrolling tabs and quick-reminder sheet.', captures: cap('INBOX-01/inbox-mobile') },
			],
			edges: [
				{ id: 'inbox-01-e1', fromFrameId: 'inbox-01-desktop', toFrameId: 'inbox-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'INBOX-02': {
			version: 1,
			storyId: 'INBOX-02',
			route: '/(app)/settings/notifications',
			capturedAt,
			sections: [
				{ id: 'inbox-02-main', title: 'INBOX-02 — Notification Channels (Push, Email, Inbox) & Quiet Hours', frameIds: ['inbox-02-inbox', 'inbox-02-settings', 'inbox-02-mobile'] },
			],
			frames: [
				{ id: 'inbox-02-inbox', name: '1 · Live Background Work Notifications (/inbox)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/inbox', agents: ['nomi', 'koda', 'kala'], caption: 'Every notification deep-links straight to the exact build, approval, or chat.', captures: cap('INBOX-01/inbox-desktop') },
				{ id: 'inbox-02-settings', name: '2 · Channel Matrix & Quiet Hours (/settings/notifications)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/notifications', caption: 'Per-category Push, Email, and Web toggles plus 22:00–06:00 WIB Quiet Hours.', captures: cap('INBOX-02/notifications-desktop') },
				{ id: 'inbox-02-mobile', name: 'Mobile · Notification Settings (390px)', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/notifications', caption: '390px mobile notification channel controls.', captures: cap('INBOX-02/notifications-mobile') },
			],
			edges: [
				{ id: 'inbox-02-e1', fromFrameId: 'inbox-02-inbox', toFrameId: 'inbox-02-settings', fromSide: 'right', toSide: 'left', label: 'Notification settings', kind: 'happy' },
				{ id: 'inbox-02-e2', fromFrameId: 'inbox-02-settings', toFrameId: 'inbox-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},

		// ── SET-01..07 ──
		'SET-01': {
			version: 1,
			storyId: 'SET-01',
			route: '/(app)/settings/profile',
			capturedAt,
			sections: [
				{ id: 'set-01-main', title: 'SET-01 — Profile, Builder Stats, Language, Theme & Timezone', frameIds: ['set-01-profile', 'set-01-general', 'set-01-mobile'] },
			],
			frames: [
				{ id: 'set-01-profile', name: '1 · Builder Profile & Activity Heatmap (/settings/profile)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/profile', caption: 'Profile identity, token heatmap, crew usage breakdown, and showcased apps.', captures: cap('SET-01/profile-desktop') },
				{ id: 'set-01-general', name: '2 · Language, Theme, Timezone & Devices (/settings/general)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/general', caption: 'Instant ID/EN locale, Light/Dark/System theme, Asia/Jakarta WIB, and active devices.', captures: cap('SET-01/general-desktop') },
				{ id: 'set-01-mobile', name: 'Mobile · Settings Hub (/settings · 390px)', x: 2840, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings', caption: '390px grouped Settings hub with profile card, usage meter, and Log out.', captures: cap('SET-01/settings-mobile') },
			],
			edges: [
				{ id: 'set-01-e1', fromFrameId: 'set-01-profile', toFrameId: 'set-01-general', fromSide: 'right', toSide: 'left', label: 'Open General', kind: 'happy' },
				{ id: 'set-01-e2', fromFrameId: 'set-01-general', toFrameId: 'set-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile hub', kind: 'branch' },
			],
		},
		'SET-02': {
			version: 1,
			storyId: 'SET-02',
			route: '/(app)/settings/models',
			capturedAt,
			sections: [
				{ id: 'set-02-main', title: 'SET-02 — Default Models, Koda Build Model & Bring Your Own Key', frameIds: ['set-02-desktop', 'set-02-mobile'] },
			],
			frames: [
				{ id: 'set-02-desktop', name: '1 · Models & BYOK Provider Keys (/settings/models)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/models', agents: ['koda'], caption: 'Pick Nomi-credit models vs verified masked BYOK keys (sk-proj-••••8a2f).', captures: cap('SET-02/models-desktop') },
				{ id: 'set-02-mobile', name: 'Mobile · Models & Keys (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/models', caption: '390px single-column model & provider key settings.', captures: cap('SET-02/models-mobile') },
			],
			edges: [
				{ id: 'set-02-e1', fromFrameId: 'set-02-desktop', toFrameId: 'set-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'SET-03': {
			version: 1,
			storyId: 'SET-03',
			route: '/(app)/settings/memory',
			capturedAt,
			sections: [
				{ id: 'set-03-main', title: 'SET-03 — Crew Memory Inspector, JSON Export & Personality Tuning', frameIds: ['set-03-desktop', 'set-03-mobile'] },
			],
			frames: [
				{ id: 'set-03-desktop', name: '1 · Memory & Profile Context (/settings/memory)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/memory', agents: ['personality', 'nomi'], caption: 'Edit or forget remembered facts, toggle auto-memory, export JSON, and roll back personality.', captures: cap('SET-03/memory-desktop') },
				{ id: 'set-03-mobile', name: 'Mobile · Memory Inspector (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/memory', caption: '390px mobile memory list and controls.', captures: cap('SET-03/memory-mobile') },
			],
			edges: [
				{ id: 'set-03-e1', fromFrameId: 'set-03-desktop', toFrameId: 'set-03-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'SET-04': {
			version: 1,
			storyId: 'SET-04',
			route: '/(app)/settings/connections',
			capturedAt,
			sections: [
				{ id: 'set-04-main', title: 'SET-04 — Connected Tools: Google Workspace (Tara), GitHub (Koda), Hevy (Raga) & MCP', frameIds: ['set-04-desktop', 'set-04-mobile'] },
			],
			frames: [
				{ id: 'set-04-desktop', name: '1 · Integrations & Custom MCP (/settings/connections)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/connections', agents: ['tara', 'koda', 'raga'], caption: 'Shows linked accounts, granted scopes, and which crew features rely on each tool.', captures: cap('SET-04/connections-desktop') },
				{ id: 'set-04-mobile', name: 'Mobile · Connections (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/connections', caption: '390px mobile integration cards with full-width Connect/Disconnect actions.', captures: cap('SET-04/connections-mobile') },
			],
			edges: [
				{ id: 'set-04-e1', fromFrameId: 'set-04-desktop', toFrameId: 'set-04-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'SET-05': {
			version: 1,
			storyId: 'SET-05',
			route: '/(app)/settings/plan',
			capturedAt,
			sections: [
				{ id: 'set-05-main', title: 'SET-05 — Plan, Monthly Token Usage & IDR Billing', frameIds: ['set-05-desktop', 'set-05-mobile'] },
			],
			frames: [
				{ id: 'set-05-desktop', name: '1 · Plan & Token Usage (/settings/plan)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/plan', caption: '38% monthly credits used, daily breakdown by model, and Rp plan upgrade cards.', captures: cap('SET-05/plan-desktop') },
				{ id: 'set-05-mobile', name: 'Mobile · Plan & Usage (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/plan', caption: '390px mobile usage meter and Rp plans.', captures: cap('SET-05/plan-mobile') },
			],
			edges: [
				{ id: 'set-05-e1', fromFrameId: 'set-05-desktop', toFrameId: 'set-05-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'SET-06': {
			version: 1,
			storyId: 'SET-06',
			route: '/(app)/settings/workspaces',
			capturedAt,
			sections: [
				{ id: 'set-06-main', title: 'SET-06 — Workspaces, UU PDP Full Data Export (nomi-data.zip) & Account Deletion', frameIds: ['set-06-list', 'set-06-detail', 'set-06-export', 'set-06-mobile'] },
			],
			frames: [
				{ id: 'set-06-list', name: '1 · Workspaces Directory (/settings/workspaces)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/workspaces', caption: 'All personal and team workspaces with roles and project counts.', captures: cap('SET-06/workspaces-desktop') },
				{ id: 'set-06-detail', name: '2 · Team Members & Roles (/settings/workspaces/org-2)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/workspaces/org-2', caption: 'Invite teammates, adjust owner/admin/member roles, and manage pending invites.', captures: cap('SET-06/workspace-detail-desktop') },
				{ id: 'set-06-export', name: '3 · UU PDP Data Export & 30-Day Grace Deletion (/settings/legal)', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/legal', caption: 'Download async nomi-data.zip archive or initiate 30-day restorable account deletion.', captures: cap('AUTH-07/legal-settings-desktop') },
				{ id: 'set-06-mobile', name: 'Mobile · Workspace Members (390px)', x: 1420, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/workspaces/org-2', caption: '390px mobile workspace member management.', captures: cap('SET-06/workspaces-mobile') },
			],
			edges: [
				{ id: 'set-06-e1', fromFrameId: 'set-06-list', toFrameId: 'set-06-detail', fromSide: 'right', toSide: 'left', label: 'Open Warung Kopi Team', kind: 'happy' },
				{ id: 'set-06-e2', fromFrameId: 'set-06-detail', toFrameId: 'set-06-export', fromSide: 'right', toSide: 'left', label: 'Export data / Delete account', kind: 'branch' },
				{ id: 'set-06-e3', fromFrameId: 'set-06-detail', toFrameId: 'set-06-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'SET-07': {
			version: 1,
			storyId: 'SET-07',
			route: '/(app)/settings/gen-ui',
			capturedAt,
			sections: [
				{ id: 'set-07-main', title: 'SET-07 — Generative UI Component Catalog Source', frameIds: ['set-07-desktop', 'set-07-mobile'] },
			],
			frames: [
				{ id: 'set-07-desktop', name: '1 · Gen UI Catalog Selector (/settings/gen-ui)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/settings/gen-ui', agents: ['nomi', 'sora', 'koda'], caption: 'Select Nomi default or custom Markdown / URL / llms.txt catalog injected into all crew turns.', captures: cap('SET-07/genui-desktop') },
				{ id: 'set-07-mobile', name: 'Mobile · Gen UI Source (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/settings/gen-ui', caption: '390px mobile Gen UI source selector.', captures: cap('SET-07/genui-mobile') },
			],
			edges: [
				{ id: 'set-07-e1', fromFrameId: 'set-07-desktop', toFrameId: 'set-07-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},

		// ── SYS-01 ──
		'SYS-01': {
			version: 1,
			storyId: 'SYS-01',
			route: '/maintenance',
			capturedAt,
			sections: [
				{ id: 'sys-01-main', title: 'SYS-01 — Honest Maintenance & Recovery Screens', frameIds: ['sys-01-desktop', 'sys-01-mobile'] },
			],
			frames: [
				{ id: 'sys-01-desktop', name: '1 · Scheduled Maintenance (/maintenance)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/maintenance', caption: 'Shows expected return time in local timezone and one-click Check again.', captures: cap('SYS-01/maintenance-desktop') },
				{ id: 'sys-01-mobile', name: 'Mobile · Maintenance Recovery (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/maintenance', caption: '390px calm recovery card.', captures: cap('SYS-01/maintenance-mobile') },
			],
			edges: [
				{ id: 'sys-01-e1', fromFrameId: 'sys-01-desktop', toFrameId: 'sys-01-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},

		// ── MARKET-01..04 ──
		'MARKET-01': {
			version: 1,
			storyId: 'MARKET-01',
			route: '/(public)/waitlist',
			capturedAt,
			sections: [
				{ id: 'market-01-main', title: 'MARKET-01 — Pre-Launch Waitlist, Crew Notes & Launch Quest Leaderboard', frameIds: ['market-01-waitlist', 'market-01-joined', 'market-01-verified', 'market-01-mobile'] },
			],
			frames: [
				{ id: 'market-01-waitlist', name: '1 · Public Waitlist Landing (/waitlist)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/waitlist', caption: 'Logged-out waitlist hero, launch video stage, FAQ accordion, and 1-step email join.', captures: cap('MARKET-01/waitlist-desktop') },
				{ id: 'market-01-joined', name: '2 · Crew Welcome Notes (/waitlist/joined)', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/waitlist/joined', agents: ['nomi', 'kala', 'koda', 'rena', 'sora', 'dana'], caption: 'Confirmation thread with .ics launch calendar link and typo-fix option.', captures: cap('MARKET-01/waitlist-joined') },
				{ id: 'market-01-verified', name: '3 · Launch Quest & Top-10 Leaderboard (/waitlist/verify/[token])', x: 2840, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: `/waitlist/verify/${VERIFY_TOKEN}`, caption: 'Personal referral URL, 4-step milestone track, and 174M token leaderboard podium.', captures: cap('MARKET-01/waitlist-verified') },
				{ id: 'market-01-mobile', name: 'Mobile · Waitlist Landing (390px)', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/waitlist', caption: '390px mobile waitlist form and product stages.', captures: cap('MARKET-01/waitlist-mobile') },
			],
			edges: [
				{ id: 'market-01-e1', fromFrameId: 'market-01-waitlist', toFrameId: 'market-01-joined', fromSide: 'right', toSide: 'left', label: 'Join the waitlist', kind: 'happy' },
				{ id: 'market-01-e2', fromFrameId: 'market-01-joined', toFrameId: 'market-01-verified', fromSide: 'right', toSide: 'left', label: 'Verify email link', kind: 'happy' },
				{ id: 'market-01-e3', fromFrameId: 'market-01-waitlist', toFrameId: 'market-01-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'MARKET-02': {
			version: 1,
			storyId: 'MARKET-02',
			route: '/(public)/manifesto',
			capturedAt,
			sections: [
				{ id: 'market-02-main', title: 'MARKET-02 — Read the Nomi Manifesto as a Book', frameIds: ['market-02-desktop', 'market-02-mobile'] },
			],
			frames: [
				{ id: 'market-02-desktop', name: '1 · Manifesto Book Spread (/manifesto)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/manifesto', caption: 'Logged-out book spread explaining why software should belong to small businesses.', captures: cap('MARKET-02/manifesto-desktop') },
				{ id: 'market-02-mobile', name: 'Mobile · Manifesto Reader (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/manifesto', caption: '390px single-page book reader.', captures: cap('MARKET-02/manifesto-mobile') },
			],
			edges: [
				{ id: 'market-02-e1', fromFrameId: 'market-02-desktop', toFrameId: 'market-02-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'MARKET-03': {
			version: 1,
			storyId: 'MARKET-03',
			route: '/(public)/beta-closed',
			capturedAt,
			sections: [
				{ id: 'market-03-main', title: 'MARKET-03 — Closed Beta Letter & Full Data Portability', frameIds: ['market-03-desktop', 'market-03-mobile'] },
			],
			frames: [
				{ id: 'market-03-desktop', name: '1 · Beta Closed Thank-You & Export (/beta-closed)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/beta-closed', caption: 'Personal build stats, launch countdown (7 Feb 2027), and deterministic data/repo export.', captures: cap('MARKET-03/beta-closed-desktop') },
				{ id: 'market-03-mobile', name: 'Mobile · Beta Closed Letter (390px)', x: 1420, y: 0, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/beta-closed', caption: '390px mobile letter and export action.', captures: cap('MARKET-03/beta-closed-mobile') },
			],
			edges: [
				{ id: 'market-03-e1', fromFrameId: 'market-03-desktop', toFrameId: 'market-03-mobile', fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
			],
		},
		'MARKET-04': {
			version: 1,
			storyId: 'MARKET-04',
			route: '/(play)/play',
			capturedAt,
			sections: [
				{ id: 'market-04-main', title: 'MARKET-04 — No-Login Demo Playground (Rena → Koda)', frameIds: ['market-04-play', 'market-04-built', 'market-04-mobile'] },
			],
			frames: [
				{ id: 'market-04-play', name: '1 · No-Login Demo Builder (/play)', x: 0, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/play', agents: ['rena', 'koda'], caption: 'Visitors try building a real app without an account under a fair token budget.', captures: cap('MARKET-04/play-desktop') },
				{ id: 'market-04-built', name: '2 · Live Demo App Workspace', x: 1420, y: 0, width: 1280, height: 800, state: 'populated', viewport: 'desktop', platform: 'web', liveRoute: '/projects/p1', agents: ['koda'], caption: 'Koda builds and previews the demo app; signing up claims and keeps the project.', captures: cap('BUILD-01/workspace-desktop') },
				{ id: 'market-04-mobile', name: 'Mobile · Demo Playground (390px)', x: 0, y: 940, width: 390, height: 844, state: 'mobile', viewport: 'mobile', platform: 'web', liveRoute: '/play', agents: ['rena', 'koda'], caption: '390px mobile demo composer.', captures: cap('MARKET-04/play-mobile') },
			],
			edges: [
				{ id: 'market-04-e1', fromFrameId: 'market-04-play', toFrameId: 'market-04-built', fromSide: 'right', toSide: 'left', label: 'Build demo app', kind: 'happy' },
				{ id: 'market-04-e2', fromFrameId: 'market-04-play', toFrameId: 'market-04-mobile', fromSide: 'bottom', toSide: 'top', label: 'Mobile viewport', kind: 'branch' },
			],
		},
	};
}

function attachAutoHotspots(manifest) {
	if (!manifest || !Array.isArray(manifest.frames) || !Array.isArray(manifest.edges)) return manifest;
	const frameById = new Map(manifest.frames.map((f) => [f.id, f]));
	for (const edge of manifest.edges) {
		if (edge.fromHotspot || edge.kind === 'branch' && /mobile viewport/i.test(edge.label || '')) continue;
		const fromFrame = frameById.get(edge.fromFrameId);
		const darkRel = fromFrame?.captures?.dark;
		if (!fromFrame || !darkRel) continue;
		const inspectAbs = join(repoRoot, darkRel.replace(/\.webp$/, '.inspect.json'));
		if (!existsSync(inspectAbs)) continue;
		try {
			const elements = JSON.parse(readFileSync(inspectAbs, 'utf8'));
			if (!Array.isArray(elements) || elements.length === 0) continue;
			const words = String(edge.label || '')
				.toLowerCase()
				.replace(/[^a-z0-9\s]/g, ' ')
				.split(/\s+/)
				.filter((w) => w.length >= 3 && !['the', 'and', 'for', 'with', 'open', 'into'].includes(w));
			if (words.length === 0) continue;

			let best = null;
			let bestScore = 0;
			for (const el of elements) {
				const isAction = ['button', 'a', 'input', 'textarea'].includes(el.tag) || el.role === 'button' || el.role === 'menuitem' || el.component === 'Button' || el.component === 'PromptComposer';
				if (!isAction) continue;
				const hay = `${el.label || ''} ${el.component || ''}`.toLowerCase();
				let score = 0;
				for (const w of words) {
					if (hay.includes(w)) score += 3;
				}
				if (el.props?.variant === 'primary') score += 1;
				if (score > bestScore && score >= 3) {
					bestScore = score;
					best = el;
				}
			}
			if (best && fromFrame.width > 0 && fromFrame.height > 0) {
				const cx = Math.min(fromFrame.width - 12, Math.max(12, best.x + Math.min(best.w * 0.78, best.w - 10)));
				const cy = Math.min(fromFrame.height - 12, Math.max(12, best.y + best.h * 0.5));
				edge.fromHotspot = {
					rx: Math.round((cx / fromFrame.width) * 1000) / 1000,
					ry: Math.round((cy / fromFrame.height) * 1000) / 1000,
					targetLabel: best.label,
				};
			}
		} catch {
			/* ignore inspect parse errors */
		}
	}
	return manifest;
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

async function runCaptureSpec(browser, spec) {
	for (const theme of ['dark', 'light']) {
		spec.before?.();
		const { context, page } = await openContext(browser, {
			width: spec.width,
			height: spec.height,
			theme,
			auth: spec.auth,
			extraCookies: spec.extraCookies,
			mobileUa: Boolean(spec.mobileUa),
		});
		try {
			page.on('pageerror', (err) => console.error(`[pageerror] ${spec.key} (${theme}): ${err.message}`));
			await page.goto(`${WEB_ORIGIN}${spec.path}`, { waitUntil: 'domcontentloaded', timeout: 25000 });
			await page.waitForLoadState('networkidle', { timeout: 3500 }).catch(() => {});
			await page.waitForTimeout(380);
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

async function main() {
	const args = process.argv.slice(2);
	const filterIdx = args.indexOf('--story');
	const onlyStory = filterIdx >= 0 ? (args[filterIdx + 1] ?? '').toUpperCase() : null;
	const onlyMissing = args.includes('--missing');
	const manifestsOnly = args.includes('--manifests-only');

	mkdirSync(capturesRoot, { recursive: true });

	if (!manifestsOnly) {
		const candidateSpecs = CAPTURE_SPECS.filter((s) => {
			if (onlyStory && !s.key.startsWith(`${onlyStory}/`)) return false;
			if (onlyMissing) {
				const darkOk = existsSync(join(capturesRoot, `${s.key}-dark.webp`));
				const lightOk = existsSync(join(capturesRoot, `${s.key}-light.webp`));
				if (darkOk && lightOk) return false;
			}
			return true;
		});

		const normalSpecs = candidateSpecs.filter((s) => !s.maintenancePass);
		const maintSpecs = candidateSpecs.filter((s) => s.maintenancePass);

		if (candidateSpecs.length > 0) {
			const apiServer = await startMockApi();
			const browser = await launchBrowser();
			let webServer = null;
			try {
				if (normalSpecs.length > 0) {
					state.maintenance = false;
					webServer = await startWebServer();
					for (const spec of normalSpecs) {
						await runCaptureSpec(browser, spec);
					}
					await stopWebServer(webServer);
					webServer = null;
				}
				if (maintSpecs.length > 0) {
					state.maintenance = true;
					webServer = await startWebServer();
					for (const spec of maintSpecs) {
						await runCaptureSpec(browser, spec);
					}
					state.maintenance = false;
					await stopWebServer(webServer);
					webServer = null;
				}
			} finally {
				await browser.close();
				await stopWebServer(webServer);
				apiServer.close();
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
		if (onlyStory && story.id !== onlyStory) continue;
		const flowFile = file.replace(/\.md$/, '.flow.json');
		const flowRel = `docs/ux/flows/${flowFile}`;
		const flowAbs = join(flowsDir, flowFile);

		if (capturedManifests[story.id]) {
			const enriched = attachAutoHotspots(capturedManifests[story.id]);
			writeFileSync(flowAbs, `${JSON.stringify(enriched, null, 2)}\n`);
			written += 1;
		} else if (!existsSync(flowAbs)) {
			const starter = buildStarterFlow({
				id: story.id,
				title: story.title,
				routes: story.routes,
				previewUrl: story.previewUrl,
				happyPath: story.happyPath,
				states: story.states,
			});
			writeFileSync(flowAbs, `${JSON.stringify(starter, null, 2)}\n`);
			written += 1;
		}
		linkFlowField(join(flowsDir, file), flowRel);
	}

	console.log(`Synced ${written} .flow.json manifests in docs/ux/flows/`);
}

main().catch((err) => {
	console.error(err);
	process.exit(1);
});
