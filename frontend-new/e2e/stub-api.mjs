// A stand-in for the backend API, for the e2e smoke tests: it accepts the access token
// `e2e-token`, renews `e2e-refresh` into it, and serves the person's activity feed.
import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';

const port = Number(process.env.STUB_API_PORT ?? 4180);
/** The device id that sees Nomi down for maintenance (smoke.e2e.ts). */
const MAINTENANCE_DEVICE = '00000000-0000-4000-8000-00000000d0e5';
const BETA_CLOSED_DEVICE = '00000000-0000-4000-8000-0000000be7a0';
const stubReferralState = {
	displayName: 'Alice W.',
	disqualified: false,
	reason: '',
	campaigns: [
		{
			id: 'camp-1',
			wave: 1,
			subject: 'Kenalan dulu, gua Trian dari Nomi',
			body: 'Makasih udah gabung daftar tunggu Nomi.',
			action_label: 'Baca manifestonya',
			action_url: '/manifesto',
			sender: 'ceo',
			audience: {},
			status: 'draft',
			created_at: '2026-12-18T08:00:00Z',
			sent_at: null,
			queued: 0,
			sent: 0,
			failed: 0,
			unsubscribed: 0,
		},
	],
};

const LEGAL = {
	privasi: {
		slug: 'privasi',
		titles: { id: 'Kebijakan Privasi', en: 'Privacy Policy' },
		summaries: { id: 'Data pribadi apa yang diproses Nomi.', en: 'What personal data Nomi processes.' },
		body: { id: '## Ringkasan\n\nKami memproses data yang Anda berikan. Lihat [Syarat dan Ketentuan](/legal/ketentuan).\n\n## 1. Siapa kami\n\nPT Gak Kemahalan Gak Kemurahan.', en: '## Summary\n\nWe process the data you give us. See the [Terms](/legal/ketentuan).\n\n## 1. Who we are\n\nPT Gak Kemahalan Gak Kemurahan.' },
	},
	ketentuan: {
		slug: 'ketentuan',
		titles: { id: 'Syarat dan Ketentuan', en: 'Terms of Service' },
		summaries: { id: 'Aturan memakai Nomi.', en: 'The rules for using Nomi.' },
		body: { id: '## 1. Akun\n\nSatu akun per orang.', en: '## 1. Accounts\n\nOne account per person.' },
	},
};

const BUILD_ORG_ID = '11111111-1111-4111-8111-111111111111';
const BUILD_ORG_SECOND_ID = '22222222-2222-4222-8222-222222222222';
const WEB_PROJECT_ID = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
const WEB_SESSION_ID = 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb';
const DECK_PROJECT_ID = 'cccccccc-cccc-4ccc-8ccc-cccccccccccc';
const DECK_SESSION_ID = 'dddddddd-dddd-4ddd-8ddd-dddddddddddd';
const VIDEO_PROJECT_ID = 'eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee';
const VIDEO_SESSION_ID = 'ffffffff-ffff-4fff-8fff-ffffffffffff';
const WEB_DESIGN_TOKEN = '11'.repeat(32);
const DECK_PREVIEW_TOKEN = 'ab'.repeat(32);
const VIDEO_PREVIEW_TOKEN = 'cd'.repeat(32);

const PROJECT_SLUG_ALIASES = new Map([
	['warung-kopi-menu', WEB_PROJECT_ID],
	['warung-kopi-pitch', DECK_PROJECT_ID],
	['warung-kopi-reel', VIDEO_PROJECT_ID],
]);

let buildProjectOrgId = BUILD_ORG_ID;
let createdSeq = 1;
let stubPlanModels = null;
const stubPreferences = {
	theme: 'system',
	language: 'en',
	timezone: 'Asia/Jakarta',
	default_agent: '',
	enter_sends: true,
};
const stubPreferencesByDevice = new Map();

const buildOrgs = [
	{
		id: BUILD_ORG_ID,
		name: 'Kopi Kita Studio',
		role: 'owner',
		members: 3,
		projects: 3,
		memberList: [
			{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, role: 'owner', joined_at: '2026-10-01T08:00:00Z' },
			{ user_id: 'u-2', name: 'Sari Wulandari', email: 'sari@kopikita.id', avatar_url: null, role: 'admin', joined_at: '2026-10-12T08:00:00Z' },
			{ user_id: 'u-3', name: 'Budi Santoso', email: 'budi@kopikita.id', avatar_url: null, role: 'member', joined_at: '2026-11-05T08:00:00Z' },
		],
	},
	{
		id: BUILD_ORG_SECOND_ID,
		name: 'Kedai Malam Team',
		role: 'admin',
		members: 4,
		projects: 1,
		memberList: [
			{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, role: 'admin', joined_at: '2026-10-10T08:00:00Z' },
			{ user_id: 'u-4', name: 'Dina Larasati', email: 'dina@kedaimlm.id', avatar_url: null, role: 'owner', joined_at: '2026-09-20T08:00:00Z' },
		],
	},
];

const WEB_INDEX_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<meta name="viewport" content="width=device-width, initial-scale=1" />
	<title>Warung Kopi Bu Siti</title>
	<style>
		body { margin: 0; font-family: system-ui, sans-serif; background: #faf7f2; color: #1c1917; padding: 24px; }
		header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; }
		.badge { background: #0f766e; color: #fff; padding: 4px 10px; border-radius: 999px; font-size: 12px; }
		.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; }
		.card { background: #fff; border: 1px solid #e7e5e4; border-radius: 12px; padding: 16px; }
		.price { font-weight: 700; color: #0f766e; margin-top: 8px; }
	</style>
</head>
<body>
	<header>
		<div>
			<h1>Warung Kopi Bu Siti</h1>
			<p>Daily menu and quick table order</p>
		</div>
		<span class="badge">Open now</span>
	</header>
	<main class="grid">
		<article class="card"><h2>Es Kopi Susu Gula Aren</h2><p>House espresso, creamy milk, palm sugar.</p><p class="price">Rp 18.000</p></article>
		<article class="card"><h2>Kopi Tubruk Robusta</h2><p>Slow-brewed Temanggung roast.</p><p class="price">Rp 12.000</p></article>
		<article class="card"><h2>Pisang Goreng Madu</h2><p>Warm crispy banana with honey drizzle.</p><p class="price">Rp 15.000</p></article>
	</main>
</body>
</html>`;

const WEB_APP_SVELTE = `<script lang="ts">
	const items = [
		{ id: 1, name: 'Es Kopi Susu Gula Aren', price: 18000, available: true },
		{ id: 2, name: 'Kopi Tubruk Robusta', price: 12000, available: true },
		{ id: 3, name: 'Pisang Goreng Madu', price: 15000, available: true },
	];
</script>

<main class="menu">
	<h1>Warung Kopi Bu Siti</h1>
	{#each items as item (item.id)}
		<article>
			<h2>{item.name}</h2>
			<span>Rp {item.price.toLocaleString('id-ID')}</span>
		</article>
	{/each}
</main>
`;

const WEB_PACKAGE_JSON = JSON.stringify(
	{
		name: 'warung-kopi-menu',
		private: true,
		version: '1.2.0',
		type: 'module',
		scripts: { dev: 'vite dev', build: 'vite build' },
	},
	null,
	2,
);

const WEB_MENU_JSON = JSON.stringify(
	[
		{ id: 1, name: 'Es Kopi Susu Gula Aren', category: 'Coffee', price_idr: 18000, stock: 42 },
		{ id: 2, name: 'Kopi Tubruk Robusta', category: 'Coffee', price_idr: 12000, stock: 68 },
		{ id: 3, name: 'Pisang Goreng Madu', category: 'Snack', price_idr: 15000, stock: 24 },
	],
	null,
	2,
);

const WEB_DESIGN_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<meta name="viewport" content="width=device-width, initial-scale=1" />
	<title>Warung Kopi — Warm Editorial</title>
	<style>
		* { box-sizing: border-box; }
		html, body { min-height: 100%; }
		body { margin: 0; min-height: 100vh; display: flex; flex-direction: column; font-family: Georgia, 'Times New Roman', serif; background: #faf6f0; color: #261e18; }
		.top-quote { padding: 36px 24px 28px; text-align: center; border-bottom: 1px solid #e7dfd4; }
		.top-quote p { margin: 0 auto; max-width: 28ch; font-size: clamp(18px, 4.5vw, 24px); line-height: 1.35; }
		.ticker { padding: 10px 16px; font-family: system-ui, sans-serif; font-size: 11px; letter-spacing: 0.08em; text-transform: uppercase; color: #78695b; border-bottom: 1px solid #e7dfd4; text-align: center; }
		.band { padding: 36px 24px; background: #2c2017; color: #faf6f0; }
		.band h1 { margin: 0 0 12px; font-size: clamp(22px, 6vw, 32px); line-height: 1.15; overflow-wrap: break-word; }
		.band p { margin: 0 0 16px; font-family: system-ui, sans-serif; font-size: 14px; line-height: 1.5; color: #d6c9bc; }
		.cta { display: inline-block; padding: 8px 16px; border-radius: 6px; background: #a86b42; color: #fff; font-family: system-ui, sans-serif; font-size: 13px; font-weight: 600; }
		.menu { padding: 28px 24px; display: grid; gap: 16px; flex: 1; align-content: start; }
		.menu h2 { margin: 0; font-size: 22px; line-height: 1.2; }
		.row { display: flex; justify-content: space-between; align-items: baseline; padding: 12px 0; border-bottom: 1px solid #e7dfd4; font-family: system-ui, sans-serif; font-size: 14px; }
		.price { font-weight: 600; color: #2c2017; }
		footer { margin-top: auto; padding: 24px; background: #2c2017; color: #d6c9bc; font-family: system-ui, sans-serif; font-size: 12px; }
	</style>
</head>
<body>
	<section class="top-quote" data-nomi-id="hero-section">
		<p>“Pas buat berhenti sebentar sebelum lanjut jalan. Kopinya tinggal ambil dan bawa.”</p>
	</section>
	<div class="ticker">Warung Kopi Bu Siti · Buka 06:30 · Pre-Order QRIS</div>
	<section class="band">
		<h1>Ambil jedamu, bawa kopinya.</h1>
		<p>Warm neighbourhood coffee counter built for morning queues and quick QRIS orders.</p>
		<span class="cta">Order Es Kopi</span>
	</section>
	<section class="menu">
		<h2>Di pinggir perjalananmu</h2>
		<div class="row"><span>Es Kopi Susu Gula Aren</span><span class="price">Rp 18.000</span></div>
		<div class="row"><span>Kopi Tubruk Robusta</span><span class="price">Rp 12.000</span></div>
		<div class="row"><span>Pisang Goreng Madu</span><span class="price">Rp 15.000</span></div>
	</section>
	<footer>Warung Kopi Bu Siti · Morning Counter & Table Order</footer>
</body>
</html>`;

const WEB_DESIGN_2_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<meta name="viewport" content="width=device-width, initial-scale=1" />
	<title>Warung Kopi — Terracotta Craft</title>
	<style>
		* { box-sizing: border-box; }
		html, body { min-height: 100%; }
		body { margin: 0; min-height: 100vh; display: flex; flex-direction: column; font-family: Georgia, serif; background: #fdf9f4; color: #362218; }
		.hero { padding: 32px 24px; background: #d69c84; color: #362218; }
		.hero h1 { margin: 0 0 20px; font-size: 28px; line-height: 1.15; }
		.circles { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
		.circle { aspect-ratio: 1; border-radius: 999px; background: linear-gradient(135deg, #f3e4d8, #b57b63); display: grid; place-items: center; font-family: system-ui, sans-serif; font-size: 13px; font-weight: 600; color: #362218; }
		.list { padding: 28px 24px; flex: 1; }
		.list h2 { margin: 0 0 16px; font-size: 24px; line-height: 1.2; }
		.item { display: flex; align-items: center; gap: 12px; padding: 14px 0; border-top: 1px solid #eadad0; font-family: system-ui, sans-serif; }
		.num { font-weight: 700; color: #b57b63; }
		.story { margin-top: auto; padding: 32px 24px; background: #d69c84; color: #362218; }
		.story h3 { margin: 0 0 8px; font-size: 22px; }
		.story p { margin: 0; font-family: system-ui, sans-serif; font-size: 13px; line-height: 1.5; }
	</style>
</head>
<body>
	<section class="hero">
		<h1>Satu untuk kopi, satu lagi untuk camilan.</h1>
		<div class="circles">
			<div class="circle">Es Kopi Aren</div>
			<div class="circle">Pisang Madu</div>
		</div>
	</section>
	<section class="list">
		<h2>Mau yang mana dulu?</h2>
		<div class="item"><span class="num">01</span><strong>Kopi Susu & Tubruk</strong></div>
		<div class="item"><span class="num">02</span><strong>Camilan Hangat Pagi</strong></div>
		<div class="item"><span class="num">03</span><strong>Paket Langganan Harian</strong></div>
	</section>
	<section class="story">
		<h3>Jeda kecil di sudut pagi</h3>
		<p>Pesan dari meja atau ambil langsung di counter tanpa antre panjang.</p>
	</section>
</body>
</html>`;

const WEB_DESIGN_3_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<meta name="viewport" content="width=device-width, initial-scale=1" />
	<title>Warung Kopi — Clean Swiss</title>
	<style>
		* { box-sizing: border-box; }
		html, body { min-height: 100%; }
		body { margin: 0; min-height: 100vh; display: flex; flex-direction: column; font-family: system-ui, -apple-system, sans-serif; background: #f4f3f1; color: #18181b; }
		.gallery { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; padding: 16px; background: #e7e5e0; }
		.tile { height: 84px; border-radius: 6px; background: #fff; border: 1px solid #d4d1cb; display: grid; place-items: center; font-size: 11px; font-weight: 600; color: #52525b; }
		.dark-band { padding: 28px 20px; background: #6b6865; color: #fff; }
		.dark-band h1 { margin: 0 0 8px; font-size: 22px; line-height: 1.25; }
		.dark-band p { margin: 0; font-size: 13px; color: #e4e4e7; line-height: 1.5; }
		.cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; padding: 20px; background: #c59b87; flex: 1; align-content: start; }
		.card { background: #fff; border-radius: 10px; padding: 16px; }
		.card h2 { margin: 0 0 8px; font-size: 15px; }
		.card p { margin: 0; font-size: 12px; color: #52525b; line-height: 1.45; }
		footer { margin-top: auto; padding: 20px; background: #27272a; color: #a1a1aa; font-size: 12px; }
	</style>
</head>
<body>
	<div class="gallery">
		<div class="tile">Espresso</div>
		<div class="tile">Pour Over</div>
		<div class="tile">Bakery</div>
	</div>
	<section class="dark-band">
		<h1>Singgahnya sebentar, enaknya ikut jalan.</h1>
		<p>Menu ringkas dengan harga jelas, stok harian, dan konfirmasi bayar QRIS seketika.</p>
	</section>
	<section class="cards">
		<div class="card"><h2>Lewat pagi? Mampir.</h2><p>Buka setiap hari 06:30–20:00 WIB dengan pickup cepat.</p></div>
		<div class="card"><h2>Ada yang ingin ditanyakan?</h2><p>Pesan katering kopi atau langganan kantor lewat WhatsApp.</p></div>
	</section>
	<footer>Warung Kopi Bu Siti · Clean Swiss System</footer>
</body>
</html>`;

const DECK_PREVIEW_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<title>Warung Kopi Pitch Deck</title>
	<style>
		* { box-sizing: border-box; }
		body { margin: 0; font-family: 'Inter', system-ui, -apple-system, sans-serif; background: #faf7f2; color: #1f1914; }
		section.slide { display: none; min-height: 100vh; padding: 64px 72px; flex-direction: column; justify-content: space-between; }
		section.slide.active { display: flex; }
		section.slide.espresso { background: linear-gradient(145deg, #241b15 0%, #15110e 100%); color: #faf7f2; }
		section.slide.warm { background: linear-gradient(145deg, #faf7f2 0%, #f1e9dd 100%); color: #1f1914; }
		.top { display: flex; align-items: center; justify-content: space-between; font-size: 13px; font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; opacity: 0.65; }
		.pill { display: inline-flex; align-items: center; gap: 8px; padding: 6px 14px; border-radius: 999px; background: rgba(16, 185, 129, 0.14); color: #10b981; font-size: 13px; font-weight: 600; letter-spacing: 0; text-transform: none; }
		.hero { display: flex; flex-direction: column; gap: 18px; max-width: 780px; }
		h1 { margin: 0; font-size: clamp(36px, 5.2vw, 60px); line-height: 1.06; letter-spacing: -0.03em; font-weight: 700; }
		p { margin: 0; font-size: clamp(18px, 2.1vw, 24px); line-height: 1.45; opacity: 0.78; max-width: 56ch; }
		.metrics { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin-top: 8px; }
		.metric { padding: 20px 24px; border-radius: 16px; border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.05); }
		.warm .metric { border-color: rgba(31, 25, 20, 0.1); background: rgba(255, 255, 255, 0.78); }
		.metric strong { display: block; font-size: 28px; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
		.metric span { display: block; margin-top: 4px; font-size: 13px; opacity: 0.7; }
		.foot { display: flex; justify-content: space-between; font-size: 13px; opacity: 0.55; }
		.notes { display: none; }
	</style>
</head>
<body>
	<section class="slide espresso active">
		<div class="top"><span>Warung Kopi Bu Siti · Seed Deck</span><span class="pill">01 · Overview</span></div>
		<div class="hero">
			<h1>Warung Kopi Bu Siti</h1>
			<p>Morning queue to repeat neighbourhood subscription — built for 06:30 commuters with instant QRIS pickup.</p>
			<div class="metrics">
				<div class="metric"><strong>340+</strong><span>Daily morning cups</span></div>
				<div class="metric"><strong>68%</strong><span>Weekly repeat guests</span></div>
				<div class="metric"><strong>12 sec</strong><span>Average order time</span></div>
			</div>
		</div>
		<div class="foot"><span>Kopi Kita Studio</span><span>01 / 03</span></div>
		<aside class="notes">Open with the 06:30 queue story and daily cup count.</aside>
	</section>
	<section class="slide warm">
		<div class="top"><span>Customer Experience</span><span class="pill">02 · Product</span></div>
		<div class="hero">
			<h1>Read from the queue</h1>
			<p>Customers decide in 12 seconds using the mobile menu board, pay with QRIS, and pick up straight at the counter.</p>
			<div class="metrics">
				<div class="metric"><strong>−90 sec</strong><span>Faster per cup</span></div>
				<div class="metric"><strong>3 taps</strong><span>Menu to QRIS receipt</span></div>
				<div class="metric"><strong>0 app</strong><span>Works in any browser</span></div>
			</div>
		</div>
		<div class="foot"><span>Warung Kopi Bu Siti</span><span>02 / 03</span></div>
		<aside class="notes">Point out how QRIS ordering shaved 90 seconds per cup.</aside>
	</section>
	<section class="slide espresso">
		<div class="top"><span>Unit Economics</span><span class="pill">03 · Expansion</span></div>
		<div class="hero">
			<h1>Rp 18.000 a cup</h1>
			<p>Healthy gross margin with direct WhatsApp pre-orders funding two new neighbourhood kiosks in Q3.</p>
			<div class="metrics">
				<div class="metric"><strong>64%</strong><span>Gross margin per cup</span></div>
				<div class="metric"><strong>Rp 5.4M</strong><span>Daily kiosk run-rate</span></div>
				<div class="metric"><strong>2 kiosks</strong><span>Next expansion phase</span></div>
			</div>
		</div>
		<div class="foot"><span>Warung Kopi Bu Siti</span><span>03 / 03</span></div>
		<aside class="notes">Close with the expansion plan for two new kiosks.</aside>
	</section>
	<script>
		const slides = Array.from(document.querySelectorAll('section.slide'));
		function show(i) {
			const idx = Math.max(0, Math.min(slides.length - 1, i));
			slides.forEach((el, n) => el.classList.toggle('active', n === idx));
		}
		const initial = (Number(new URLSearchParams(location.search).get('preview')) || 1) - 1;
		show(initial);
		window.addEventListener('message', (event) => {
			if (event.data && event.data.type === 'preview-goto' && typeof event.data.idx === 'number') {
				show(event.data.idx);
			}
		});
	</script>
</body>
</html>`;

const VIDEO_PREVIEW_HTML = `<!doctype html>
<html lang="en">
<head>
	<meta charset="utf-8" />
	<title>Warung Kopi Promo Reel</title>
	<style>
		* { box-sizing: border-box; }
		body { margin: 0; font-family: 'Inter', system-ui, -apple-system, sans-serif; background: #1c1510; color: #faf6f0; min-height: 100vh; overflow: hidden; }
		#root { position: relative; width: 100vw; height: 100vh; display: flex; flex-direction: column; justify-content: space-between; padding: 36px 28px 32px; background: radial-gradient(circle at 25% 18%, rgba(214, 156, 132, 0.32), transparent 55%), linear-gradient(175deg, #2d2018 0%, #17110d 100%); }
		.badge { display: inline-flex; align-items: center; gap: 8px; align-self: flex-start; padding: 6px 12px; border-radius: 999px; background: rgba(250, 246, 240, 0.12); backdrop-filter: blur(8px); font-size: 12px; font-weight: 600; letter-spacing: 0.03em; }
		.dot { width: 7px; height: 7px; border-radius: 999px; background: #34d399; }
		.center { display: flex; flex-direction: column; gap: 14px; }
		.kicker { font-size: 12px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: #e2b89b; }
		h1 { margin: 0; font-size: clamp(28px, 8.5vw, 42px); line-height: 1.08; letter-spacing: -0.03em; font-weight: 700; }
		p { margin: 0; font-size: 15px; line-height: 1.45; color: rgba(250, 246, 240, 0.8); }
		.card { padding: 16px 18px; border-radius: 16px; background: rgba(250, 246, 240, 0.08); border: 1px solid rgba(250, 246, 240, 0.14); display: flex; justify-content: space-between; align-items: center; }
		.card strong { font-size: 15px; }
		.card span { font-size: 13px; color: #34d399; font-weight: 600; }
	</style>
</head>
<body>
	<div id="root" data-composition-id="reel" data-duration="12" data-width="1080" data-height="1920" data-fps="30">
		<div data-composition-id="opening-pour" data-composition-src="scenes/open.html" data-start="0" data-duration="4" data-name="Opening pour" data-notes="Steam rising off fresh espresso over palm sugar ice."></div>
		<div data-composition-id="menu-highlights" data-composition-src="scenes/menu.html" data-start="4" data-duration="4" data-name="Menu highlights" data-notes="Quick cuts of Es Kopi Susu and Pisang Goreng Madu."></div>
		<div data-composition-id="order-cta" data-composition-src="scenes/cta.html" data-start="8" data-duration="4" data-name="Order CTA" data-notes="Close with QR code and WhatsApp pre-order link."></div>
		<div class="badge"><span class="dot"></span><span id="scene-pill">Scene 1 · Opening pour</span></div>
		<div class="center">
			<span class="kicker" id="scene-kicker">Warung Kopi Bu Siti · 06:30</span>
			<h1 id="scene-title">Fresh espresso over palm sugar ice.</h1>
			<p id="scene-copy">Hand-poured every morning for quick neighbourhood pickup.</p>
		</div>
		<div class="card">
			<strong id="card-item">Es Kopi Susu Gula Aren</strong>
			<span id="card-price">Rp 18.000</span>
		</div>
	</div>
	<script>
		const scenes = [
			{ id: 'opening-pour', name: 'Opening pour', start: 0, duration: 4000, notes: 'Steam rising off fresh espresso over palm sugar ice.', kicker: 'Warung Kopi Bu Siti · 06:30', title: 'Fresh espresso over palm sugar ice.', copy: 'Hand-poured every morning for quick neighbourhood pickup.', item: 'Es Kopi Susu Gula Aren', price: 'Rp 18.000' },
			{ id: 'menu-highlights', name: 'Menu highlights', start: 4000, duration: 4000, notes: 'Quick cuts of Es Kopi Susu and Pisang Goreng Madu.', kicker: 'Best Sellers Today', title: 'Warm snacks straight off the pan.', copy: 'Pair house espresso with crispy honey banana fritters.', item: 'Pisang Goreng Madu', price: 'Rp 15.000' },
			{ id: 'order-cta', name: 'Order CTA', start: 8000, duration: 4000, notes: 'Close with QR code and WhatsApp pre-order link.', kicker: 'Skip the Morning Line', title: 'Order ahead with QRIS in 12s.', copy: 'Scan from the queue or message WhatsApp before you arrive.', item: 'warung-kopi.nomi.build', price: 'Order now →' },
		];
		let time = 0;
		let playing = false;
		let timer = null;
		function render() {
			const idx = Math.max(0, scenes.findLastIndex((s) => time >= s.start));
			const s = scenes[idx];
			document.getElementById('scene-pill').textContent = 'Scene ' + (idx + 1) + ' · ' + s.name;
			document.getElementById('scene-kicker').textContent = s.kicker;
			document.getElementById('scene-title').textContent = s.title;
			document.getElementById('scene-copy').textContent = s.copy;
			document.getElementById('card-item').textContent = s.item;
			document.getElementById('card-price').textContent = s.price;
			window.parent.postMessage({ type: 'nomi-video-state', time, duration: 12000, playing, scene: s.id, width: 1080, height: 1920, fps: 30, scenes }, '*');
		}
		function stop() {
			playing = false;
			if (timer) { clearInterval(timer); timer = null; }
		}
		window.addEventListener('message', (event) => {
			const d = event.data;
			if (!d || d.type !== 'nomi-video') return;
			if (d.action === 'seek' && typeof d.ms === 'number') {
				time = Math.max(0, Math.min(12000, d.ms));
				render();
			} else if (d.action === 'play') {
				if (time >= 12000) time = 0;
				playing = true;
				if (!timer) {
					timer = setInterval(() => {
						time += 200;
						if (time >= 12000) { time = 12000; stop(); }
						render();
					}, 200);
				}
				render();
			} else if (d.action === 'pause') {
				stop();
				render();
			} else if (d.action === 'state') {
				render();
			}
		});
		render();
	</script>
</body>
</html>`;

function createWebProjectFiles() {
	return new Map([
		['index.html', { contentType: 'text/html; charset=utf-8', content: WEB_INDEX_HTML }],
		['package.json', { contentType: 'application/json; charset=utf-8', content: WEB_PACKAGE_JSON }],
		['src/App.svelte', { contentType: 'text/plain; charset=utf-8', content: WEB_APP_SVELTE }],
		['menu/items.json', { contentType: 'application/json; charset=utf-8', content: WEB_MENU_JSON }],
	]);
}

const STUB_MODEL_GROUPS = [
	{
		id: 'nomi-credits',
		source: 'nomi',
		provider_id: 'nomi',
		has_logo: false,
		label: 'Nomi Credits',
		connection_id: null,
		error: null,
		models: [
			{
				key: 'admin:deepseek-v4',
				label: 'DeepSeek V4 Flash',
				model_id: 'deepseek-v4-flash',
				free: true,
				enabled: true,
				capabilities: ['vision', 'tools'],
				context: 128000,
			},
			{
				key: 'admin:claude-sonnet',
				label: 'Claude Sonnet 4.5',
				model_id: 'claude-sonnet-4-5',
				free: false,
				enabled: true,
				capabilities: ['vision', 'tools'],
				context: 200000,
			},
		],
	},
];

const STUB_MODEL_CHOICES = new Map([
	[
		'admin:deepseek-v4',
		{
			key: 'admin:deepseek-v4',
			label: 'DeepSeek V4 Flash',
			model_id: 'deepseek-v4-flash',
			provider_id: 'nomi',
			provider_label: 'Nomi Credits',
			has_logo: false,
			chat_only: false,
		},
	],
	[
		'admin:claude-sonnet',
		{
			key: 'admin:claude-sonnet',
			label: 'Claude Sonnet 4.5',
			model_id: 'claude-sonnet-4-5',
			provider_id: 'nomi',
			provider_label: 'Nomi Credits',
			has_logo: false,
			chat_only: false,
		},
	],
]);

const DEFAULT_STUB_MODEL = STUB_MODEL_CHOICES.get('admin:deepseek-v4');

const buildSessions = new Map([
	[
		WEB_SESSION_ID,
		{
			id: WEB_SESSION_ID,
			channel: 'web',
			chat_type: 'project',
			title: 'warung-kopi-menu',
			updated_at: '2026-12-18T10:20:00Z',
			project_id: WEB_PROJECT_ID,
			pinned: false,
			in_project_id: WEB_PROJECT_ID,
			agent_active: false,
			agents: ['coding', 'design'],
			messages: [
				{
					id: 'msg-web-1',
					sender: 'user',
					content: 'Build a clean menu and daily order board for Warung Kopi Bu Siti.',
					content_blocks: null,
					created_at: '2026-12-18T09:00:00Z',
					my_feedback: null,
					agent_display_name: null,
					memory_count: 0,
				},
				{
					id: 'msg-web-2',
					sender: 'assistant',
					content: 'I built the Warung Kopi menu app with live pricing, daily stock, and a ready-to-publish preview.',
					content_blocks: null,
					created_at: '2026-12-18T09:01:00Z',
					my_feedback: 'up',
					agent_display_name: 'Koda',
					memory_count: 1,
				},
			],
			queue: [
				{
					id: 'job-q-1',
					text: 'Add a promo banner for morning coffee bundle.',
					who: 'Mario Prasetyo',
					mine: true,
					state: 'queued',
					created_at: '2026-12-18T10:18:00Z',
				},
			],
		},
	],
	[
		DECK_SESSION_ID,
		{
			id: DECK_SESSION_ID,
			channel: 'web',
			chat_type: 'project',
			title: 'warung-kopi-pitch',
			updated_at: '2026-12-18T09:45:00Z',
			project_id: DECK_PROJECT_ID,
			pinned: false,
			in_project_id: DECK_PROJECT_ID,
			agent_active: false,
			agents: ['design'],
			messages: [
				{
					id: 'msg-deck-1',
					sender: 'assistant',
					content: 'Your 3-slide pitch deck for Warung Kopi Bu Siti is ready to review.',
					content_blocks: null,
					created_at: '2026-12-18T09:44:00Z',
					my_feedback: null,
					agent_display_name: 'Sora',
					memory_count: 0,
				},
			],
			queue: [],
		},
	],
	[
		VIDEO_SESSION_ID,
		{
			id: VIDEO_SESSION_ID,
			channel: 'web',
			chat_type: 'project',
			title: 'warung-kopi-reel',
			updated_at: '2026-12-18T09:30:00Z',
			project_id: VIDEO_PROJECT_ID,
			pinned: false,
			in_project_id: VIDEO_PROJECT_ID,
			agent_active: false,
			agents: ['design'],
			messages: [
				{
					id: 'msg-video-1',
					sender: 'assistant',
					content: 'Your 12-second promo reel with 3 scenes is ready to preview.',
					content_blocks: null,
					created_at: '2026-12-18T09:29:00Z',
					my_feedback: null,
					agent_display_name: 'Sora',
					memory_count: 0,
				},
			],
			queue: [],
		},
	],
]);

const buildProjects = new Map([
	[
		WEB_PROJECT_ID,
		{
			id: WEB_PROJECT_ID,
			name: 'warung-kopi-menu',
			kind: 'web',
			description: 'Daily coffee menu and QRIS ordering board for Warung Kopi Bu Siti.',
			plan: '1. Menu catalog\n2. Daily stock table\n3. Publish to custom domain',
			status: 'ready',
			stack: 'static',
			files_version: 3,
			version: 3,
			session_id: WEB_SESSION_ID,
			org_id: BUILD_ORG_ID,
			org_name: 'Kopi Kita Studio',
			open_issues: 2,
			backend: 'postgres',
			created_at: '2026-12-16T08:00:00Z',
			updated_at: '2026-12-18T10:20:00Z',
			created_by: 'Mario Prasetyo',
			deploy_url: 'https://warung-kopi-menu.apps.nomi.build',
			subdomain: 'warung-kopi-menu',
			deploys_count: 3,
			last_deploy: { status: 'ok', at: '2026-12-18T09:50:00Z' },
			live_status: 'up',
			waiting_on_you: 1,
			unpublished_changes: 2,
			access: 'org',
			showcase: {
				showcase: false,
				blurb: 'Fast mobile menu for neighbourhood coffee counters.',
				url: 'https://warung-kopi-menu.apps.nomi.build',
				can_edit: true,
				remixable: false,
				name: 'Warung Kopi Bu Siti',
				subtitle: 'Fast mobile menu for neighbourhood coffee counters.',
				category: 'Food & Beverage',
				description: 'Order specialty iced coffee, manual brews, and warm snacks straight from the counter with QRIS checkout.',
				screenshots: [],
				profile_url: 'nomi.build/@mario',
			},
			seo: {
				title: 'Warung Kopi Bu Siti — Daily Menu',
				description: 'Fresh iced coffee and warm snacks ready to order.',
				og_title: 'Warung Kopi Bu Siti',
				og_description: 'Order directly from the morning counter.',
				og_image_url: null,
				twitter_card: 'summary_large_image',
				favicon_url: null,
				branding_theme: 'system',
				branding_accent: '#10b981',
				show_nomi_badge: true,
			},
			files: createWebProjectFiles(),
			secrets: [
				{ name: 'QRIS_KEY', updated_at: '2026-12-18T09:00:00Z', updated_by_name: 'Mario Prasetyo' },
				{ name: 'WHATSAPP_TOKEN', updated_at: '2026-12-17T14:20:00Z', updated_by_name: 'Sari Wulandari' },
			],
			ownDomains: [
				{
					hostname: 'menu.kopikita.id',
					primary: false,
					status: 'pending',
					records: [{ type: 'CNAME', name: 'menu', value: 'apps.nomi.build', found: false }],
					checked_at: '2026-12-18T10:00:00Z',
				},
			],
			publishes: [
				{
					id: 'pub-3',
					environment: 'production',
					status: 'succeeded',
					url: 'https://warung-kopi-menu.apps.nomi.build',
					error: null,
					version: 3,
					rollback_of: null,
					rollback_of_version: null,
					can_roll_back: false,
					created_by: 'Mario Prasetyo',
					started_by_agent: 'koda',
					created_at: '2026-12-18T09:49:00Z',
					finished_at: '2026-12-18T09:50:00Z',
					is_live: true,
					failure: null,
				},
				{
					id: 'pub-2',
					environment: 'production',
					status: 'succeeded',
					url: 'https://warung-kopi-menu.apps.nomi.build',
					error: null,
					version: 2,
					rollback_of: null,
					rollback_of_version: null,
					can_roll_back: true,
					created_by: 'Sari Wulandari',
					started_by_agent: null,
					created_at: '2026-12-17T16:10:00Z',
					finished_at: '2026-12-17T16:11:00Z',
					is_live: false,
					failure: null,
				},
				{
					id: 'pub-1',
					environment: 'production',
					status: 'failed',
					url: null,
					error: 'Build could not complete. Check the log and try again.',
					version: 1,
					rollback_of: null,
					rollback_of_version: null,
					can_roll_back: false,
					created_by: 'Mario Prasetyo',
					started_by_agent: 'koda',
					created_at: '2026-12-16T09:00:00Z',
					finished_at: '2026-12-16T09:01:00Z',
					is_live: false,
					failure: { step: 'build', phase: 'compile', message: 'Missing asset reference', tail: ['vite build', 'asset check failed'], runtime_logs: [] },
				},
			],
			requests: [
				{
					id: 'req-1',
					requester_id: 'u-3',
					requester_name: 'Budi Santoso',
					status: 'open',
					created_at: '2026-12-18T10:15:00Z',
					resolved_at: null,
					resolved_by: null,
				},
			],
			members: [
				{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: '2026-12-16T08:00:00Z' },
				{ user_id: 'u-2', name: 'Sari Wulandari', email: 'sari@kopikita.id', avatar_url: null, org_role: 'admin', project_role: 'member', is_owner: false, added_at: '2026-12-16T09:00:00Z' },
				{ user_id: 'u-3', name: 'Budi Santoso', email: 'budi@kopikita.id', avatar_url: null, org_role: 'member', project_role: 'viewer', is_owner: false, added_at: '2026-12-17T10:00:00Z' },
			],
			tables: [
				{ schema: 'public', name: 'menu_items', rows_estimate: 3, primary_key: ['id'] },
				{ schema: 'public', name: 'orders', rows_estimate: 2, primary_key: ['id'] },
			],
			tableRows: {
				'public.menu_items': {
					columns: ['id', 'name', 'category', 'price_idr', 'stock'],
					rows: [
						[1, 'Es Kopi Susu Gula Aren', 'Coffee', 18000, 42],
						[2, 'Kopi Tubruk Robusta', 'Coffee', 12000, 68],
						[3, 'Pisang Goreng Madu', 'Snack', 15000, 24],
					],
				},
				'public.orders': {
					columns: ['id', 'customer', 'item_name', 'qty', 'total_idr'],
					rows: [
						[101, 'Rina', 'Es Kopi Susu Gula Aren', 2, 36000],
						[102, 'Agus', 'Kopi Tubruk Robusta', 1, 12000],
					],
				},
			},
			board: {
				columns: [
					{
						id: 'col-backlog',
						name: 'Backlog',
						position: 0,
						fixed: 'backlog',
						issues: [
							{ number: 12, title: 'Add morning bundle discount badge', kind: 'enhancement', severity: 'low', status: 'open', column_id: 'col-backlog', position: 0, due_on: '2026-12-22', points: 2, crew_agent: 'coding', assigned_by_agent: 'nomi', crew_state: null, session_id: null },
						],
					},
					{
						id: 'col-ready',
						name: 'Ready to dev',
						position: 1,
						fixed: 'ready',
						issues: [
							{ number: 11, title: 'Show sold-out label when stock hits zero', kind: 'bug', severity: 'medium', status: 'open', column_id: 'col-ready', position: 0, due_on: '2026-12-20', points: 1, crew_agent: 'coding', assigned_by_agent: 'nomi', crew_state: 'queued', session_id: WEB_SESSION_ID },
						],
					},
					{
						id: 'col-done',
						name: 'Done',
						position: 2,
						fixed: 'done',
						issues: [
							{ number: 10, title: 'Render menu cards on mobile', kind: 'task', severity: 'medium', status: 'open', column_id: 'col-done', position: 0, due_on: null, points: 3, crew_agent: 'coding', assigned_by_agent: null, crew_state: 'done', session_id: WEB_SESSION_ID },
						],
					},
					{ id: 'col-closed', name: 'Closed', position: 3, fixed: 'closed', issues: [] },
				],
			},
			design: {
				directions: {
					version: 1,
					brief_version: 1,
					directions: [
						{
							id: 'warm-editorial',
							name: 'Warm Editorial',
							summary: 'Calm parchment surface with crisp espresso typography.',
							rationale: 'Fits a neighbourhood morning coffee counter.',
							trade_offs: ['Softer contrast for dark venues'],
							palette: [
								{ name: 'Cream', hex: '#FAF7F2' },
								{ name: 'Espresso', hex: '#1C1917' },
								{ name: 'Emerald', hex: '#10B981' },
							],
							typography: { heading: 'Plus Jakarta Sans', body: 'Inter' },
							layout: 'Airy two-column menu grid',
							recommended: true,
						},
						{
							id: 'terracotta-craft',
							name: 'Terracotta Craft',
							summary: 'Warm terracotta rhythm with circular drink highlights.',
							rationale: 'Inviting neighbourhood coffee bar warmth.',
							trade_offs: ['Warmer tone for minimal brands'],
							palette: [
								{ name: 'Blush Cream', hex: '#FDF9F4' },
								{ name: 'Terracotta', hex: '#D69C84' },
								{ name: 'Roast', hex: '#362218' },
							],
							typography: { heading: 'Fraunces', body: 'Inter' },
							layout: 'Editorial visual hero with numbered menu rows',
						},
						{
							id: 'clean-swiss',
							name: 'Clean Swiss',
							summary: 'High-contrast menu board with bold price alignment.',
							rationale: 'Easy to scan from a queue on small phones.',
							trade_offs: ['Feels more clinical'],
							palette: [
								{ name: 'Paper', hex: '#FFFFFF' },
								{ name: 'Ink', hex: '#09090B' },
								{ name: 'Cobalt', hex: '#2563EB' },
							],
							typography: { heading: 'Inter', body: 'Inter' },
							layout: 'Compact tabular rows',
						},
					],
				},
				previews: [
					{
						version: 1,
						direction_id: 'warm-editorial',
						title: 'Warung Kopi Menu',
						kind: 'design',
						pages: [
							{ path: 'index.html', title: 'Menu home' },
							{ path: 'design-2.html', title: 'Terracotta Craft' },
							{ path: 'design-3.html', title: 'Clean Swiss' },
						],
						elements: [{ id: 'hero-section', kind: 'section', label: 'Hero banner', pages: ['index.html'] }],
						preview_token: WEB_DESIGN_TOKEN,
						published_url: null,
						created_at: '2026-12-18T09:10:00Z',
					},
				],
				feedback: [],
				approval: null,
			},
		},
	],
	[
		DECK_PROJECT_ID,
		{
			id: DECK_PROJECT_ID,
			name: 'warung-kopi-pitch',
			kind: 'presentation',
			description: 'Investor pitch deck for Warung Kopi Bu Siti kiosk expansion.',
			plan: null,
			status: 'ready',
			stack: 'static',
			files_version: 1,
			version: 1,
			session_id: DECK_SESSION_ID,
			org_id: BUILD_ORG_ID,
			org_name: 'Kopi Kita Studio',
			open_issues: 0,
			backend: 'none',
			created_at: '2026-12-17T08:00:00Z',
			updated_at: '2026-12-18T09:45:00Z',
			created_by: 'Mario Prasetyo',
			deploy_url: null,
			subdomain: null,
			deploys_count: 0,
			last_deploy: null,
			live_status: null,
			waiting_on_you: 0,
			unpublished_changes: 0,
			access: 'org',
			showcase: { showcase: false, blurb: null, url: null, can_edit: true },
			seo: null,
			files: new Map(),
			secrets: [],
			ownDomains: [],
			publishes: [],
			requests: [],
			members: [
				{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: '2026-12-17T08:00:00Z' },
			],
			tables: [],
			tableRows: {},
			board: { columns: [] },
			design: {
				directions: null,
				previews: [
					{
						version: 1,
						direction_id: 'deck-v1',
						title: 'Warung Kopi Pitch',
						kind: 'deck',
						pages: [{ path: 'index.html', title: 'Deck' }],
						elements: [],
						preview_token: DECK_PREVIEW_TOKEN,
						published_url: null,
						created_at: '2026-12-18T09:44:00Z',
					},
				],
				feedback: [],
				approval: null,
			},
		},
	],
	[
		VIDEO_PROJECT_ID,
		{
			id: VIDEO_PROJECT_ID,
			name: 'warung-kopi-reel',
			kind: 'video',
			description: '12-second promo reel for Instagram and WhatsApp status.',
			plan: null,
			status: 'ready',
			stack: 'static',
			files_version: 1,
			version: 1,
			session_id: VIDEO_SESSION_ID,
			org_id: BUILD_ORG_ID,
			org_name: 'Kopi Kita Studio',
			open_issues: 0,
			backend: 'none',
			created_at: '2026-12-17T10:00:00Z',
			updated_at: '2026-12-18T09:30:00Z',
			created_by: 'Mario Prasetyo',
			deploy_url: null,
			subdomain: null,
			deploys_count: 0,
			last_deploy: null,
			live_status: null,
			waiting_on_you: 0,
			unpublished_changes: 0,
			access: 'org',
			showcase: { showcase: false, blurb: null, url: null, can_edit: true },
			seo: null,
			files: new Map(),
			secrets: [],
			ownDomains: [],
			publishes: [],
			requests: [],
			members: [
				{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: '2026-12-17T10:00:00Z' },
			],
			tables: [],
			tableRows: {},
			board: { columns: [] },
			design: {
				directions: null,
				previews: [
					{
						version: 1,
						direction_id: 'video-v1',
						title: 'Warung Kopi Promo Reel',
						kind: 'video',
						pages: [{ path: 'index.html', title: 'Video' }],
						elements: [],
						preview_token: VIDEO_PREVIEW_TOKEN,
						published_url: null,
						created_at: '2026-12-18T09:29:00Z',
					},
				],
				feedback: [],
				approval: null,
			},
		},
	],
]);

function readJsonBody(req, callback) {
	let body = '';
	req.on('data', (chunk) => (body += chunk));
	req.on('end', () => {
		try {
			callback(body ? JSON.parse(body) : {});
		} catch {
			callback({});
		}
	});
}

function sendJson(res, status, payload) {
	res.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(payload));
}

function resolveProject(rawId) {
	const key = PROJECT_SLUG_ALIASES.get(rawId) ?? rawId;
	return buildProjects.get(key) ?? null;
}

function projectSummary(project) {
	return {
		id: project.id,
		session_id: project.session_id,
		name: project.name,
		kind: project.kind,
		description: project.description,
		status: project.status,
		created_at: project.created_at,
		updated_at: project.updated_at,
		created_by: project.created_by,
		open_issues: project.open_issues,
		chats_count: 1,
		deploys_count: project.deploys_count,
		files_count: project.files.size,
		deploy_url: project.deploy_url,
		waiting_on_you: project.waiting_on_you,
		last_deploy: project.last_deploy,
		live_status: project.live_status,
	};
}

function projectDetail(project) {
	const files = Array.from(project.files.entries()).map(([path, entry]) => ({
		path,
		content_type: entry.contentType,
		size_bytes: Buffer.byteLength(entry.content, 'utf8'),
	}));
	return {
		id: project.id,
		name: project.name,
		kind: project.kind,
		description: project.description,
		plan: project.plan,
		status: project.status,
		stack: project.stack,
		files_version: project.files_version,
		version: project.version,
		files,
		session_id: project.session_id,
		org_id: project.org_id,
		org_name: project.org_name,
		open_issues: project.open_issues,
		backend: project.backend,
		seo: project.seo ?? undefined,
	};
}

function sessionSummary(session) {
	const last = session.messages[session.messages.length - 1] ?? null;
	return {
		id: session.id,
		channel: session.channel,
		chat_type: session.chat_type,
		title: session.title,
		last_message: last ? { content: last.content, created_at: last.created_at, agent_type: last.sender === 'assistant' ? 'coding' : null } : null,
		updated_at: session.updated_at,
		project_id: session.project_id,
		pinned: session.pinned,
		in_project_id: session.in_project_id,
		agent_active: session.agent_active,
		agents: session.agents,
	};
}

function createStubUuid(prefix) {
	const tail = String(createdSeq++).padStart(12, '0');
	return `${prefix}-0000-4000-8000-${tail}`;
}

const deletedUserModels = {};
const server = createServer((req, res) => {
	if (req.method === 'POST' && req.url === '/api/auth/refresh') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { refresh_token } = JSON.parse(body || '{}');
			if (refresh_token !== 'e2e-refresh') return res.writeHead(401).end();
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ access_token: 'e2e-token' }));
		});
		return;
	}
	if (req.url === '/health') return res.writeHead(200).end('ok');
	if (req.url?.startsWith('/shared-app')) return res.writeHead(200, { 'content-type': 'text/html' }).end('<!doctype html><title>Kasir</title><h1>The shared app</h1>');
	// Down for maintenance, but only for the browser whose device id says so (the frontend sends
	// X-Device-Id on every call), so the other tests run as usual.
	if (req.url === '/api/maintenance') {
		const down = req.headers['x-device-id'] === MAINTENANCE_DEVICE;
		const state = down ? { enabled: true, message: 'Moving to a bigger database.', until: '2026-11-10T14:00:00Z' } : { enabled: false, message: null, until: null };
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(state));
	}
	if (req.url === '/api/waitlist/status') {
		const beta = req.headers['x-device-id'] === BETA_CLOSED_DEVICE ? 'closed' : 'open';
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ open: true, closed_message: '', launch_date: '2027-02-07', beta }));
	}
	if (req.method === 'GET' && req.url?.startsWith('/api/waitlist/referrer/')) {
		const code = decodeURIComponent(req.url.slice('/api/waitlist/referrer/'.length)).toUpperCase();
		const valid = code === 'ALICE123';
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ valid, display_name: valid ? 'Alice W.' : '' }));
	}
	if (req.method === 'POST' && req.url === '/api/waitlist/verify') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { token = '' } = JSON.parse(body || '{}');
			if (token !== 'a'.repeat(64) && token !== 'b'.repeat(64)) {
				return res.writeHead(404, { 'content-type': 'application/json' }).end(JSON.stringify({ error: 'invalid_token' }));
			}
			const emptyBoard = token === 'b'.repeat(64);
			const payload = {
				email: emptyBoard ? 'baru@warungkopi.id' : 'alice@kopisenja.id',
				status: 'waiting',
				already_verified: false,
				referral_code: emptyBoard ? 'BARU2027' : 'ALICE123',
				display_name: emptyBoard ? 'Baru B.' : stubReferralState.displayName,
				verified_referrals: emptyBoard ? 0 : 12,
				pending_referrals: emptyBoard ? 0 : 3,
				rank: emptyBoard ? null : 1,
				reward_tokens: emptyBoard ? 0 : 100_000_000,
				disqualified: false,
				total_participants: emptyBoard ? 1 : 482,
				prize_tiers: [
					{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
					{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
					{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
					{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
				],
				leaderboard: emptyBoard
					? []
					: [
							{ rank: 1, display_name: stubReferralState.displayName, verified_referrals: 12, reward_tokens: 100_000_000, is_you: true },
							{ rank: 2, display_name: 'Citra L.', verified_referrals: 9, reward_tokens: 50_000_000, is_you: false },
							{ rank: 3, display_name: 'Doni P.', verified_referrals: 6, reward_tokens: 10_000_000, is_you: false },
							{ rank: 4, display_name: 'Kopi Senja', verified_referrals: 4, reward_tokens: 2_000_000, is_you: false },
						],
			};
			return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(payload));
		});
		return;
	}
	if (req.method === 'PATCH' && req.url === '/api/waitlist/profile') {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { display_name = '' } = JSON.parse(body || '{}');
			stubReferralState.displayName = String(display_name).trim() || 'Alice W.';
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ display_name: stubReferralState.displayName }));
		});
		return;
	}
	if (req.method === 'POST' && (req.url === '/api/waitlist' || req.url === '/api/waitlist/events')) {
		let body = '';
		req.on('data', (chunk) => (body += chunk));
		req.on('end', () => {
			const { email = '' } = JSON.parse(body || '{}');
			if (req.url === '/api/waitlist/events') return res.writeHead(204).end();
			if (email.endsWith('@mailinator.com')) return res.writeHead(400, { 'content-type': 'application/json' }).end(JSON.stringify({ error: 'disposable_email' }));
			res.writeHead(202).end();
		});
		return;
	}
	// The published legal documents (the backend's /api/legal/documents, edited in Admin): two of them.
	const legal = /^\/api\/legal\/documents(?:\/([a-z0-9-]+)(?:\/versions\/([^/?]+))?)?(?:\?|$)/.exec(req.url ?? '');
	if (legal) {
		const [, slug, version] = legal;
		const lang = new URL(req.url ?? '', 'http://stub').searchParams.get('lang') === 'en' ? 'en' : 'id';
		const json = (body) => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(body));
		if (!slug) return json(Object.values(LEGAL).map((doc) => ({ slug: doc.slug, version: '1.0', effective_at: '2027-01-01T00:00:00Z', requires_acceptance: true, titles: doc.titles, summaries: doc.summaries })));
		const doc = LEGAL[slug];
		if (!doc || (version && version !== '1.0')) return res.writeHead(404).end();
		return json({
			slug,
			lang,
			version: '1.0',
			title: doc.titles[lang],
			summary: doc.summaries[lang],
			body_md: doc.body[lang],
			effective_at: '2027-01-01T00:00:00Z',
			published_at: '2026-12-15T00:00:00Z',
			history: [{ version: '1.0', effective_at: '2027-01-01T00:00:00Z', published_at: '2026-12-15T00:00:00Z', material: true }],
		});
	}
	if (req.method === 'POST' && req.url === '/api/analytics/events') {
		return res.writeHead(204).end();
	}
	const authHeader = req.headers.authorization ?? '';
	const isAdminToken =
		authHeader === 'Bearer e2e-admin-token' ||
		authHeader === 'Bearer e2e-admin-manager' ||
		authHeader === 'Bearer e2e-admin-empty' ||
		authHeader === 'Bearer e2e-admin-error';
	if (isAdminToken && req.url === '/api/whoami') {
		return res
			.writeHead(200, { 'content-type': 'application/json' })
			.end(
				JSON.stringify({
					permissions: [
						'nomi:admin:dashboard:[view,write,manage]',
						authHeader === 'Bearer e2e-admin-manager' ? 'nomi:admin:user:[view,write,manage]' : 'nomi:admin:user:[view]',
						'nomi:admin:waitlist:[view,write,manage]',
						'nomi:admin:observability:[view]',
						'nomi:admin:projects:[view]',
						'nomi:admin:plans:[view,write,manage]',
						'nomi:admin:models:[view,write,manage]',
						'nomi:admin:configuration:[view,write,manage]',
					],
				}),
			);
	}
	if (isAdminToken && req.url === '/api/profile') {
		return res
			.writeHead(200, { 'content-type': 'application/json' })
			.end(JSON.stringify({ display_name: 'Raka Pratama', avatar_url: null }));
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/waitlist/referrals')) {
		const parsed = new URL(req.url, 'http://stub');
		if (req.method === 'PATCH' && parsed.pathname.endsWith('/eligibility')) {
			let body = '';
			req.on('data', (chunk) => (body += chunk));
			req.on('end', () => {
				const { disqualified = false, reason = '' } = JSON.parse(body || '{}');
				stubReferralState.disqualified = Boolean(disqualified);
				stubReferralState.reason = String(reason || '');
				res.writeHead(204).end();
			});
			return;
		}
		if (parsed.pathname === '/api/admin/waitlist/referrals.csv') {
			return res
				.writeHead(200, {
					'content-type': 'text/csv; charset=utf-8',
					'content-disposition': 'attachment; filename="nomi-waitlist-referrals-2026-12-18.csv"',
				})
				.end('rank,email,display_name,referral_code,verified_referrals,pending_referrals,same_ip_flagged,reward_tokens,disqualified,disqualified_reason\n1,alice@kopisenja.id,Alice W.,ALICE123,12,3,1,100000000,false,\n');
		}
		const aliceDisq = stubReferralState.disqualified;
		const rows = [
			{
				id: 'ref-1',
				rank: aliceDisq ? null : 1,
				email: 'alice@kopisenja.id',
				name: 'Alice Wijaya',
				display_name: stubReferralState.displayName,
				referral_code: 'ALICE123',
				verified_referrals: 12,
				pending_referrals: 3,
				same_ip_flagged_count: 1,
				reward_tokens: aliceDisq ? 0 : 100_000_000,
				disqualified: aliceDisq,
				disqualified_reason: stubReferralState.reason,
				created_at: '2026-12-15T10:00:00Z',
				last_referral_at: '2026-12-18T08:00:00Z',
			},
			{
				id: 'ref-2',
				rank: aliceDisq ? 1 : 2,
				email: 'citra@contoh.id',
				name: 'Citra Lestari',
				display_name: 'Citra L.',
				referral_code: 'CITRA456',
				verified_referrals: 9,
				pending_referrals: 1,
				same_ip_flagged_count: 0,
				reward_tokens: aliceDisq ? 100_000_000 : 50_000_000,
				disqualified: false,
				disqualified_reason: '',
				created_at: '2026-12-16T10:00:00Z',
				last_referral_at: '2026-12-18T07:00:00Z',
			},
		];
		return res.writeHead(200, { 'content-type': 'application/json' }).end(
			JSON.stringify({
				summary: {
					total_referrers: 18,
					total_referred_signups: 64,
					verified_referred_signups: 48,
					pending_referred_signups: 16,
					referral_share_pct: 32.5,
					total_prize_pool_tokens: 174_000_000,
				},
				prize_tiers: [
					{ rank_from: 1, rank_to: 1, tokens: 100_000_000 },
					{ rank_from: 2, rank_to: 2, tokens: 50_000_000 },
					{ rank_from: 3, rank_to: 3, tokens: 10_000_000 },
					{ rank_from: 4, rank_to: 10, tokens: 2_000_000 },
				],
				entries: rows,
			}),
		);
	}
	if (isAdminToken && req.url === '/api/admin/waitlist/campaigns') {
		if (req.method === 'POST') {
			let body = '';
			req.on('data', (chunk) => (body += chunk));
			req.on('end', () => {
				const draft = JSON.parse(body || '{}');
				const created = {
					id: `camp-${stubReferralState.campaigns.length + 1}`,
					wave: stubReferralState.campaigns.length + 1,
					subject: draft.subject || '',
					body: draft.body || '',
					action_label: draft.action_label || '',
					action_url: draft.action_url || '',
					sender: draft.sender === 'ceo' ? 'ceo' : 'nomi',
					audience: draft.audience || {},
					status: 'draft',
					created_at: '2026-12-18T09:00:00Z',
					sent_at: null,
					queued: 0,
					sent: 0,
					failed: 0,
					unsubscribed: 0,
					reach: 120,
				};
				stubReferralState.campaigns.unshift(created);
				res.writeHead(201, { 'content-type': 'application/json' }).end(JSON.stringify(created));
			});
			return;
		}
		return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(stubReferralState.campaigns));
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/configuration')) {
		const at = req.url.replace('/api/admin/configuration', '');
		const empty = authHeader === 'Bearer e2e-admin-empty';
		if (at.startsWith('/relay/production')) {
			if (authHeader === 'Bearer e2e-admin-error') return sendJson(res, 500, { error: 'down' });
			const set = { google_configured: true, database_configured: !empty, images_configured: true, can_provision: !empty, error: null, updated_at: null };
			if (req.method === 'POST') return sendJson(res, 202, { ...set, state: 'creating', url: null, version: '0.1.6', step: 'making its database', projects: 0 });
			if (empty) return sendJson(res, 200, { ...set, state: 'not_provisioned', url: null, version: null, step: null, projects: 0 });
			return sendJson(res, 200, { ...set, state: 'ready', url: 'https://nomi-relay-4f2kq7x9ya-et.a.run.app', version: '0.1.6', step: null, projects: 14 });
		}
		if (at.startsWith('/hosting/google')) {
			if (authHeader === 'Bearer e2e-admin-error') return sendJson(res, 500, { error: 'down' });
			const set = {
				google_configured: true, cloudflare_configured: true, relay_images_configured: true, needs_registry_key: empty, database_configured: true,
				project: 'nomi-prod', region: 'asia-southeast2',
				allow_command: 'gcloud services enable run.googleapis.com cloudbuild.googleapis.com --project=nomi-prod && for R in run.admin storage.admin; do gcloud projects add-iam-policy-binding nomi-prod --member=serviceAccount:deployer@nomi-prod.iam.gserviceaccount.com --role=roles/$R; done && echo Done',
				revoke_command: 'for R in storage.admin; do gcloud projects remove-iam-policy-binding nomi-prod --member=serviceAccount:deployer@nomi-prod.iam.gserviceaccount.com --role=roles/$R; done && echo Done',
				step: null, error: null, updated_at: null,
			};
			if (req.method === 'POST') return sendJson(res, 202, { ...set, needs_registry_key: false, state: 'running', step: 'relay' });
			return sendJson(res, 200, { ...set, state: empty ? 'not_started' : 'ready' });
		}
		if (at === '/hosting/test') {
			const checks = [
				{ part: 'run', ok: true, message: "Connected to Cloud Run in 'nomi-prod', asia-southeast2." },
				{ part: 'build', ok: empty ? false : true, message: empty ? 'Shipyard builds first. Choose Google Cloud Build as the primary runner in App build runner.' : 'Google Cloud Build builds every app.' },
				{ part: 'registry', ok: true, message: 'The image registry is set. Whether Google can copy from it shows at the first publish.' },
				{ part: 'database', ok: true, message: 'The database server answers and can make databases.' },
				{ part: 'relay', ok: !empty, message: empty ? "It isn't set up. Open Relay and press Provision under Shared production Relay." : 'Relay 0.1.6 is ready.' },
				{ part: 'address', ok: true, message: "The router answers at *.nomiapp.web.id and knows Nomi's routes." },
			];
			return sendJson(res, 200, { success: !empty, message: empty ? "2 parts aren't ready yet." : 'Everything a publish to Google needs is ready.', checks });
		}
		if (at === '/sumopod' && req.method === 'PUT') return sendJson(res, 200, { name: 'sumopod', fields: [] });
		if (at === '/relay/dev') return sendJson(res, 200, { shipyard_configured: true, images_configured: true, can_provision: true, state: 'ready', url: 'https://nomi-dev-relay.shipyard.test', version: '0.1.5', shipyard_org: 'nomi-platform', shipyard_app: 'nomi-dev-relay', step: null, error: null, updated_at: null });
		if (at === '/build_runner/shipyard') return sendJson(res, 200, { configured: true, shipyard_available: true, url: 'https://nomi-build-runner.shipyard.test' });
		const one = (name, kind = 'text', value = null, choices = undefined) => ({ name, env: name.toUpperCase(), kind, value: kind === 'secret' ? null : value, set: value !== null, source: value === null ? 'none' : 'saved', choices });
		const toggle = (name, value) => one(name, 'choice', value, ['on', 'off']);
		return sendJson(res, 200, {
			can_manage: true,
			sections: [
				{ name: 'sumopod', fields: [one('dev_transaction_pooler_url', 'secret', 'kept'), one('dev_direct_url', 'secret', 'kept'), one('prod_transaction_pooler_url', 'secret'), one('prod_direct_url', 'secret')] },
				{ name: 'relay', fields: [one('relay_image', 'text', 'docker.io/nomi/relay'), one('functions_image', 'text', 'docker.io/nomi/relay-functions'), one('version', 'text', '0.1.6')] },
				{ name: 'build_runner', fields: [one('primary', 'choice', 'boat', ['boat', 'fly', 'shipyard', 'cloud_build']), toggle('boat_enabled', 'on'), toggle('fly_enabled', 'off'), toggle('shipyard_enabled', 'on'), toggle('cloud_build_enabled', null), one('timeout_secs', 'number'), one('cloud_build_bucket', 'text', 'nomi-builds'), one('cloud_build_region')] },
				{ name: 'hosting', fields: [one('provider', 'choice', 'cloud_run', ['shipyard', 'cloudflare', 'fly', 'cloud_run']), one('gcp_service_account_key', 'secret', 'kept'), one('gcp_region', 'text', 'asia-southeast2'), one('gcp_image_repository', 'text', 'asia-southeast2-docker.pkg.dev/nomi/apps'), one('gcp_sql_admin_url', 'secret', 'kept'), one('gcp_sql_private_host', 'text', '10.20.0.3'), one('gcp_vpc_network')] },
			],
		});
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/sandboxes')) {
		if (authHeader === 'Bearer e2e-admin-error') return sendJson(res, 500, { error: 'failed to list sandboxes' });
		if (authHeader === 'Bearer e2e-admin-empty') return sendJson(res, 200, { sandboxes: [], spares: [] });
		const at = (hour) => `2026-12-28T0${hour}:15:00Z`;
		const one = (n, project, provider, sandbox_id, state, phase, current) => ({ id: `box-${n}`, project_id: `p-${n}`, project_name: project, provider, sandbox_id, state, phase, current, created_at: at(n), updated_at: at(n + 1), ended_at: current ? null : at(n + 1) });
		return sendJson(res, 200, {
			sandboxes: [
				one(4, 'kopi-kita', 'fly', 'nomi-project-kopi-kita-1', 'running', 'running', true),
				one(3, 'roti-pagi', 'fly', 'nomi-project-roti-pagi-0', 'stopped', 'stopped', true),
				one(2, 'kopi-kita', 'boat', 'box_7f21', 'none', 'idle', false),
			],
			spares: [
				{ id: 'warm-1', provider: 'fly', sandbox_id: 'nomi-warm-2c91', state: 'ready', created_at: at(5) },
				{ id: 'warm-2', provider: 'fly', sandbox_id: null, state: 'making', created_at: at(6) },
			],
		});
	}
	if (isAdminToken && /^\/api\/admin\/projects(\?.*)?$/.test(req.url ?? '')) {
		const row = (n, name, owner_email, workspace, sandbox_phase, open_issues, issues) => ({ id: `c1a1c2d4-0000-4000-8000-00000000000${n}`, org_id: 'o-kopi', name, owner_email, workspace, runtime: 'sandbox', created_at: '2026-12-01T08:00:00Z', sandbox_phase, sandbox_records: 2, open_issues, issues });
		return sendJson(res, 200, {
			projects: [
				row(1, 'Kasir Kopi', 'sari@kopikita.id', 'Kopi Kita', 'running', 1, 2),
				row(2, 'Katalog Batik Nusantara untuk Toko Ibu Ratna Pekalongan', 'ratna.kusumawardhani@batiknusantara-pekalongan.co.id', 'Batik Nusantara', 'stopped', 0, 0),
			],
		});
	}
	if (isAdminToken && /^\/api\/admin\/projects\/c1a1c2d4-0000-4000-8000-00000000000[12]$/.test(req.url ?? '')) {
		if (authHeader === 'Bearer e2e-admin-error') return sendJson(res, 500, { error: 'failed to read the project' });
		const id = req.url.split('/').pop();
		const kasir = id.endsWith('1');
		return sendJson(res, 200, {
			id, org_id: 'o-kopi', name: kasir ? 'Kasir Kopi' : 'Katalog Batik Nusantara untuk Toko Ibu Ratna Pekalongan',
			owner_email: kasir ? 'sari@kopikita.id' : 'ratna.kusumawardhani@batiknusantara-pekalongan.co.id', workspace: kasir ? 'Kopi Kita' : 'Batik Nusantara',
			runtime: 'sandbox', created_at: '2026-12-01T08:00:00Z', sandbox_phase: 'running', sandbox_records: 2, open_issues: 1, issues: 2,
		});
	}
	if (isAdminToken && /^\/api\/admin\/projects\/c1a1c2d4-0000-4000-8000-00000000000[12]\/issues$/.test(req.url ?? '')) {
		return sendJson(res, 200, {
			project: { id: req.url.split('/')[4], name: 'Kasir Kopi' },
			issues: [
				{ number: 2, title: 'Struk tidak tercetak setelah bayar', kind: 'bug', severity: 'high', status: 'open', column_name: 'To do', created_at: '2026-12-28T08:00:00Z', updated_at: '2026-12-29T08:00:00Z', closed_at: null },
				{ number: 1, title: 'Typo di menu minuman', kind: 'bug', severity: 'low', status: 'closed', column_name: 'Done', created_at: '2026-12-20T08:00:00Z', updated_at: '2026-12-21T08:00:00Z', closed_at: '2026-12-21T08:00:00Z' },
			],
		});
	}
	const adminUser = isAdminToken && /^\/api\/admin\/users\/(models-[a-z-]+)(\/models(?:\/([^/?]+))?)?$/.exec(req.url ?? '');
	if (adminUser) {
		const [, id, list, model] = adminUser;
		const gone = (deletedUserModels[id] ??= new Set());
		if (req.method === 'DELETE') {
			gone.add(model);
			return res.writeHead(204).end();
		}
		if (list) {
			const models = [
				{ id: 'conn-commandcode', label: 'CommandCode', provider: 'CommandCode', model_id: 'claude-fable-5', in_use: true, status: 'rejected', created_at: '2026-12-20T08:00:00Z' },
				{ id: 'saved-key', label: 'My key', provider: 'OpenAI', model_id: 'gpt-5-mini', in_use: false, status: 'ok', created_at: null },
			];
			return sendJson(res, 200, { models: models.filter((each) => !gone.has(each.id)) });
		}
		return sendJson(res, 200, { id, email: 'sari@kopikita.id', created_at: '2026-06-01T08:00:00Z', is_platform_admin: false, display_name: 'Sari', username: 'sari', plan_name: 'Starter', custom_quota: false, monthly_tokens: 1_000_000, tokens_used: 120_000, tokens_all_time: 500_000, project_count: 2, permissions: [], memberships: [] });
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/plans')) {
		const plan = (id, name, over) => ({ id, slug: id, name, description: '', monthly_tokens: 5_000_000, price_label: '', price_idr: null, features: ['5M tokens'], card_tone: 'glow', promo_label: null, promo_price_label: null, promo_price_idr: null, promo_ends_at: null, is_default: false, is_active: true, sort_order: 0, monthly_pictures: 10, max_projects: null, max_orgs: null, max_org_members: null, max_custom_crew: null, max_storage_mb: null, custom_domain: true, sandbox_size: null, all_models: true, model_ids: [], models: { chat: null, files: null, coding: null, design: null, design_pictures: null, make_pictures: null }, subscribers: 3, ...over });
		if (req.method === 'PUT') {
			let sent = '';
			req.on('data', (chunk) => (sent += chunk));
			return req.on('end', () => {
				stubPlanModels = JSON.parse(sent).models;
				sendJson(res, 200, plan('pro', 'Pro', { models: stubPlanModels }));
			});
		}
		return sendJson(res, 200, [plan('free', 'Free', { is_default: true }), plan('pro', 'Pro', stubPlanModels ? { models: stubPlanModels } : {})]);
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/settings/llm/models')) {
		if (req.method === 'DELETE') return res.writeHead(204).end();
		const model = (id, label, model_id, over) => ({ id, label, provider: 'openai', model_id, base_url: null, is_default: false, api_key_masked: '', connection_id: 'conn-openai', connection_label: 'OpenAI', input_usd_per_mtok: 0.3, output_usd_per_mtok: 2.5, cached_input_usd_per_mtok: null, is_files_model: false, is_coding_model: false, is_design_model: false, is_design_pictures_model: false, media_inputs: null, media_support: ['image'], enabled: true, ...over });
		return sendJson(res, 200, [
			model('m-flash', 'DeepSeek V4.1 Flash', 'deepseek-v4.1-flash', { is_default: true, provider: 'deepseek', connection_id: 'conn-deepseek', connection_label: 'DeepSeek', media_support: [] }),
			model('m-gpt', 'GPT-5 mini', 'gpt-5-mini', { is_files_model: true }),
			model('m-old', 'GPT-4o', 'gpt-4o', { enabled: false }),
		]);
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/settings/llm/connections')) {
		const connection = (id, provider_id, label, kind, models_in_use) => ({ id, provider_id, label, kind, auth_type: 'api_key', base_url: null, header_names: [], api_key_masked: '...9f2c', created_at: '2026-12-01T08:00:00Z', models_in_use });
		return sendJson(res, 200, { connections: [connection('conn-deepseek', 'deepseek', 'DeepSeek', 'deepseek', ['DeepSeek V4.1 Flash']), connection('conn-openai', 'openai', 'OpenAI', 'openai', ['GPT-5 mini', 'GPT-4o'])] });
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/settings/embedding')) {
		if (req.method === 'PUT') return sendJson(res, 200, { provider: 'openai', model_id: 'text-embedding-3-small', base_url: null, api_key_masked: '...9f2c', connection_id: 'conn-openai', connection_label: 'OpenAI' });
		return sendJson(res, 404, { error: 'settings not configured' });
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/logs/')) {
		const asked = new URL(req.url, 'http://stub');
		const answer = (code, body) => res.writeHead(code, { 'content-type': 'application/json' }).end(JSON.stringify(body));
		if (authHeader === 'Bearer e2e-admin-error') return answer(500, 'failed to read the log');
		const about = { project_id: 'c1a1c2d4-0000-4000-8000-000000000001', project_name: 'Kasir Kopi', owner_email: 'sari@kopikita.id' };
		const other = { project_id: 'c1a1c2d4-0000-4000-8000-000000000002', project_name: 'Katalog Batik Nusantara untuk Toko Ibu Ratna Pekalongan', owner_email: 'ratna.kusumawardhani@batiknusantara-pekalongan.co.id' };
		const why = 'sandbox: unpacking the archive failed: mkdir: Permission denied';
		const turn = (id, rest) => ({ id: `7f3c21aa-0000-4000-8000-00000000000${id}`, lane: 'build', project_id: about.project_id, project_name: about.project_name, person_email: about.owner_email, crew: ['coding'], status: 'completed', attempts: 1, waited_seconds: 1, ran_seconds: 95, error: null, problems: [], created_at: `2026-12-29T07:3${id}:00Z`, ...rest });
		const LOGS = {
			'sandboxes/projects': [
				{ ...about, provider: 'fly', state: 'running', changed_at: '2026-12-29T07:36:00Z', entries: 3, problems: 2 },
				{ ...other, provider: 'fly', state: 'creating', changed_at: '2026-12-29T07:31:00Z', entries: 1, problems: 0 },
			],
			sandboxes: [
				{ id: 4, ...about, provider: 'fly', sandbox_id: 'nomi-project-817769b6-0', from_state: 'starting', state: 'running', attempts: 0, error: null, created_at: '2026-12-29T07:36:00Z' },
				{ id: 3, ...about, provider: 'fly', sandbox_id: 'nomi-project-817769b6-0', from_state: 'starting', state: 'error', attempts: 0, error: why, created_at: '2026-12-29T07:35:00Z' },
				{ id: 2, ...about, provider: 'fly', sandbox_id: 'nomi-project-817769b6-0', from_state: 'starting', state: 'starting', attempts: 2, error: why, created_at: '2026-12-29T07:34:00Z' },
				{ id: 1, ...other, provider: 'fly', sandbox_id: null, from_state: 'none', state: 'creating', attempts: 0, error: null, created_at: '2026-12-29T07:31:00Z' },
			],
			turns: [
				turn(6, { status: 'processing', ran_seconds: 41 }),
				turn(5, { problems: [{ kind: 'no_answer', agent: 'coding', model: 'deepseek-v4', detail: 'The model wrote only thinking and stopped with error after 321 output tokens.' }] }),
				turn(4, { status: 'failed', attempts: 2, ran_seconds: 8520, error: 'the turn took longer than 1800s', project_name: other.project_name, person_email: other.owner_email, crew: ['coding', 'design'] }),
				turn(3, { problems: [{ kind: 'retried', agent: 'coding', model: 'deepseek-v4', detail: '2 failed calls before the model answered. The last one: deepseek returned 503 Service Unavailable' }] }),
				turn(2, { lane: 'chat', project_id: null, project_name: null, crew: ['chitchat'], ran_seconds: 4 }),
			],
			builds: [
				{ id: 'b1', kind: 'command', ...about, command: 'npm run build', runner: 'sandbox', status: 'failed', exit_code: 1, seconds: 62, error: null, output: "> kasir-kopi@0.0.1 build\n> vite build\n\nerror during build:\nCould not resolve './Struk.svelte' from 'src/routes/+page.svelte'", created_at: '2026-12-29T07:35:00Z' },
				{ id: 'b2', kind: 'publish', ...other, command: null, runner: 'shipyard', status: 'done', exit_code: null, seconds: null, error: null, output: null, created_at: '2026-12-29T07:30:00Z' },
			],
			deployments: [
				{ id: 'd2', ...about, environment: 'production', provider: 'cloud_run', status: 'failed', url: null, version: 4, rollback: false, seconds: 184, phase: 'deploy', step: 'cloud_run_deploy', error: 'the app started but answered with an error, so it wasn\u2019t put online.', output: 'Error: DATABASE_URL is not set\n    at file:///app/server.js:12:9', created_at: '2026-12-29T07:35:00Z' },
				{ id: 'd1', ...other, environment: 'production', provider: 'cloudflare', status: 'succeeded', url: 'https://katalog-batik.example.id', version: 3, rollback: true, seconds: 31, phase: null, step: null, error: null, output: null, created_at: '2026-12-29T07:20:00Z' },
			],
		};
		const q = asked.searchParams.get('q')?.toLowerCase();
		const wrong = (entry) => Boolean(entry.error) || ['failed', 'timed_out'].includes(entry.status) || (Array.isArray(entry.problems) ? entry.problems.some((each) => each.kind !== 'retried') : entry.problems > 0);
		const all = authHeader === 'Bearer e2e-admin-empty' ? [] : (LOGS[asked.pathname.slice('/api/admin/logs/'.length)] ?? []);
		const project = asked.searchParams.get('project');
		const entries = all.filter((entry) => (!q || `${entry.project_name} ${entry.owner_email ?? entry.person_email}`.toLowerCase().includes(q)) && (!project || entry.project_id === project) && (asked.searchParams.get('problems') !== 'true' || wrong(entry)));
		const page = Number(asked.searchParams.get('page') ?? '1');
		return answer(200, { entries, page, more: page === 1 && entries.length > 3 });
	}
	if (isAdminToken && req.url?.startsWith('/api/admin/analytics/')) {
		const parsed = new URL(req.url, 'http://stub');
		const range = parsed.searchParams.get('range') || '30d';
		const viewport = parsed.searchParams.get('viewport') || 'all';
		const section = parsed.searchParams.get('section') || 'overview';
		if (authHeader === 'Bearer e2e-admin-error') {
			return res
				.writeHead(502, { 'content-type': 'application/json' })
				.end(JSON.stringify({ error: 'upstream_timeout' }));
		}
		if (parsed.pathname === '/api/admin/analytics/export') {
			return res
				.writeHead(200, {
					'content-type': 'text/csv; charset=utf-8',
					'content-disposition': `attachment; filename="nomi-analytics-${section}-${range}.csv"`,
				})
				.end(`section,range,viewport,metric,value\n${section},${range},${viewport},dau,48\n`);
		}
		const empty = authHeader === 'Bearer e2e-admin-empty';
		const sendJson = (payload) =>
			res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(payload));
		if (parsed.pathname === '/api/admin/analytics/overview') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					kpis: { dau: 0, wau: 0, mau: 0, stickiness_pct: 0, home_to_prompt_pct: 0, reply_completion_pct: 0, positive_feedback_pct: null, total_prompts: 0, total_replies: 0, shares_created: 0, shared_views: 0 },
					daily: [],
					funnel: [
						{ step: 'home_visit', users: 0, pct: 0 },
						{ step: 'prompt_sent', users: 0, pct: 0 },
						{ step: 'reply_completed', users: 0, pct: 0 },
						{ step: 'returned_d7', users: 0, pct: 0 },
					],
				});
			}
			const mult = range === '7d' ? 1 : range === '90d' ? 3 : 2;
			return sendJson({
				range,
				viewport,
				kpis: {
					dau: 48 * mult,
					wau: 162 * mult,
					mau: 390 * mult,
					stickiness_pct: 24.6,
					home_to_prompt_pct: 68.4,
					reply_completion_pct: 96.2,
					positive_feedback_pct: 89.5,
					total_prompts: 1840 * mult,
					total_replies: 1770 * mult,
					shares_created: 42 * mult,
					shared_views: 518 * mult,
				},
				daily: [
					{ date: '2026-12-11', active_users: 34, prompts: 210, replies: 204, errors: 3 },
					{ date: '2026-12-12', active_users: 41, prompts: 256, replies: 249, errors: 2 },
					{ date: '2026-12-13', active_users: 38, prompts: 242, replies: 235, errors: 4 },
					{ date: '2026-12-14', active_users: 46, prompts: 288, replies: 279, errors: 1 },
					{ date: '2026-12-15', active_users: 52, prompts: 318, replies: 309, errors: 2 },
					{ date: '2026-12-16', active_users: 49, prompts: 294, replies: 282, errors: 3 },
					{ date: '2026-12-17', active_users: 48, prompts: 232, replies: 212, errors: 1 },
				],
				funnel: [
					{ step: 'home_visit', users: 390, pct: 100 },
					{ step: 'prompt_sent', users: 267, pct: 68.5 },
					{ step: 'reply_completed', users: 259, pct: 66.4 },
					{ step: 'returned_d7', users: 142, pct: 36.4 },
				],
			});
		}
		if (parsed.pathname === '/api/admin/analytics/home') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					entry_points: [],
					composer_modes: [],
					top_starters: [],
					community_actions: [],
					palette: { opens: 0, selections: 0, zero_result_pct: 0 },
					custom_crew_funnel: { opened: 0, step1_done: 0, created: 0, abandoned_pct: 0 },
					viewport_split: [],
				});
			}
			return sendJson({
				range,
				viewport,
				entry_points: [
					{ key: 'composer', count: 520, share_pct: 54.2 },
					{ key: 'starter', count: 230, share_pct: 24.0 },
					{ key: 'community', count: 128, share_pct: 13.3 },
					{ key: 'continue', count: 82, share_pct: 8.5 },
				],
				composer_modes: [
					{ key: 'app', count: 312, share_pct: 46.6 },
					{ key: 'chat', count: 264, share_pct: 39.4 },
					{ key: 'deck', count: 94, share_pct: 14.0 },
				],
				top_starters: [
					{ starter_key: 'pos_qris', agent: 'Koda', clicks: 118 },
					{ starter_key: 'bca_recap', agent: 'Dana', clicks: 76 },
					{ starter_key: 'pitch_deck', agent: 'Sora', clicks: 36 },
				],
				community_actions: [
					{ key: 'remix', count: 74, share_pct: 57.8 },
					{ key: 'filter', count: 36, share_pct: 28.1 },
					{ key: 'preview', count: 18, share_pct: 14.1 },
				],
				palette: { opens: 194, selections: 162, zero_result_pct: 11.4 },
				custom_crew_funnel: { opened: 92, step1_done: 68, created: 51, abandoned_pct: 44.6 },
				viewport_split: [
					{ viewport: 'desktop', visits: 640, submits: 432 },
					{ viewport: 'mobile', visits: 410, submits: 216 },
					{ viewport: 'tablet', visits: 68, submits: 42 },
				],
			});
		}
		if (parsed.pathname === '/api/admin/analytics/chat') {
			if (empty) {
				return sendJson({
					range,
					viewport,
					thread_mix: { dm_sessions: 0, group_sessions: 0, project_sessions: 0, avg_turns_per_session: 0 },
					crew_leaderboard: [],
					feature_adoption: { mentions: 0, voice_sends: 0, attachments: 0, vision_switches: 0, made_files_ready: 0, made_files_downloaded: 0, plans_started: 0, approvals_approved: 0, approvals_denied: 0, regenerates: 0, model_switches: 0 },
					feedback_reasons: [],
					attachment_issues: [],
					shares: { created: 0, masked_pct: 0, files_open_pct: 0, total_views: 0, open_reports: 0 },
				});
			}
			return sendJson({
				range,
				viewport,
				thread_mix: { dm_sessions: 342, group_sessions: 118, project_sessions: 84, avg_turns_per_session: 6.4 },
				crew_leaderboard: [
					{ agent_type: 'coding', name: 'Koda', is_custom: false, turns: 640, unique_users: 148, group_turns: 112, positive_pct: 91.4, stop_pct: 3.1, error_pct: 1.2 },
					{ agent_type: 'money', name: 'Dana', is_custom: false, turns: 412, unique_users: 119, group_turns: 88, positive_pct: 94.2, stop_pct: 1.8, error_pct: 0.5 },
					{ agent_type: 'design', name: 'Sora', is_custom: false, turns: 286, unique_users: 94, group_turns: 64, positive_pct: 88.0, stop_pct: 2.4, error_pct: 1.4 },
					{ agent_type: 'dyn_barista', name: 'Kasir Kopi', is_custom: true, turns: 96, unique_users: 18, group_turns: 22, positive_pct: 96.0, stop_pct: 1.0, error_pct: 0.0 },
				],
				feature_adoption: {
					mentions: 244,
					voice_sends: 138,
					attachments: 312,
					vision_switches: 28,
					made_files_ready: 86,
					made_files_downloaded: 64,
					plans_started: 72,
					approvals_approved: 114,
					approvals_denied: 9,
					regenerates: 58,
					model_switches: 21,
				},
				feedback_reasons: [
					{ key: 'wrong_crew', count: 14, share_pct: 38.9 },
					{ key: 'too_long', count: 11, share_pct: 30.6 },
					{ key: 'inaccurate', count: 7, share_pct: 19.4 },
					{ key: 'wrong_memory', count: 4, share_pct: 11.1 },
				],
				attachment_issues: [
					{ diagnostic: 'vision_blocked', count: 32, recovered_count: 28 },
					{ diagnostic: 'locked', count: 9, recovered_count: 2 },
				],
				shares: { created: 42, masked_pct: 85.7, files_open_pct: 31.0, total_views: 518, open_reports: 1 },
			});
		}
	}
	const designPreviewMatch = /^\/api\/design\/preview\/([0-9a-f]{64})(?:\/(.*))?$/.exec(new URL(req.url ?? '/', 'http://stub').pathname);
	if (designPreviewMatch) {
		const [, token, subPath = ''] = designPreviewMatch;
		const html =
			token === DECK_PREVIEW_TOKEN
				? DECK_PREVIEW_HTML
				: token === VIDEO_PREVIEW_TOKEN
					? VIDEO_PREVIEW_HTML
					: token === WEB_DESIGN_TOKEN
						? subPath === 'design-2.html'
							? WEB_DESIGN_2_HTML
							: subPath === 'design-3.html'
								? WEB_DESIGN_3_HTML
								: WEB_DESIGN_HTML
						: null;
		if (!html) return res.writeHead(404).end('not found');
		return res
			.writeHead(200, {
				'content-type': 'text/html; charset=utf-8',
				'cache-control': 'no-store',
				'x-content-type-options': 'nosniff',
			})
			.end(html);
	}

	if (['Bearer e2e-token', 'Bearer e2e-sandbox-token', 'Bearer e2e-shared-sandbox-token'].includes(authHeader)) {
		const parsed = new URL(req.url ?? '/', 'http://stub');
		const pathname = parsed.pathname;

		if (req.method === 'GET' && pathname === '/api/orgs') {
			return sendJson(res, 200, {
				orgs: buildOrgs.map(({ id, name, role, members, projects }) => ({ id, name, role, members, projects })),
				project_org_id: buildProjectOrgId,
			});
		}
		const orgDetailMatch = /^\/api\/orgs\/([^/]+)$/.exec(pathname);
		if (req.method === 'GET' && orgDetailMatch) {
			const org = buildOrgs.find((entry) => entry.id === decodeURIComponent(orgDetailMatch[1]));
			if (!org) return res.writeHead(404).end();
			return sendJson(res, 200, {
				id: org.id,
				name: org.name,
				my_role: org.role,
				me: 'u-1',
				members: org.memberList,
				invites: [],
			});
		}
		if (req.method === 'GET' && pathname === '/api/preferences') {
			const deviceId = typeof req.headers['x-device-id'] === 'string' ? req.headers['x-device-id'] : '';
			if (deviceId) {
				const saved = stubPreferencesByDevice.get(deviceId);
				const base = {
					language: stubPreferences.language,
					timezone: stubPreferences.timezone,
					default_agent: stubPreferences.default_agent,
					enter_sends: stubPreferences.enter_sends,
				};
				return sendJson(res, 200, saved ? { ...base, ...saved } : base);
			}
			return sendJson(res, 200, stubPreferences);
		}
		if (req.method === 'PUT' && pathname === '/api/preferences') {
			const deviceId = typeof req.headers['x-device-id'] === 'string' ? req.headers['x-device-id'] : '';
			readJsonBody(req, (body) => {
				const allowed = ['theme', 'language', 'timezone', 'default_agent', 'enter_sends'];
				const patch = {};
				for (const key of allowed) {
					if (body && body[key] !== undefined) patch[key] = body[key];
				}
				if (deviceId) {
					stubPreferencesByDevice.set(deviceId, { ...(stubPreferencesByDevice.get(deviceId) ?? {}), ...patch });
				} else {
					Object.assign(stubPreferences, patch);
				}
				res.writeHead(204).end();
			});
			return;
		}
		if (req.method === 'PUT' && pathname === '/api/preferences/project-org') {
			readJsonBody(req, (body) => {
				if (body?.org_id) buildProjectOrgId = String(body.org_id);
				sendJson(res, 200, { org_id: buildProjectOrgId });
			});
			return;
		}
		if (req.method === 'GET' && pathname === '/api/agents') {
			return sendJson(res, 200, {
				agents: [
					{ agent_type: 'coding', name: 'Koda', role: 'Builder', is_dynamic: false, state: 'idle', status: 'Ready to build' },
					{ agent_type: 'design', name: 'Sora', role: 'Designer', is_dynamic: false, state: 'idle', status: 'Ready to design' },
					{ agent_type: 'money', name: 'Dana', role: 'Finance', is_dynamic: false, state: 'idle', status: 'Standing by' },
				],
			});
		}
		if (req.method === 'GET' && pathname === '/api/showcase') {
			return sendJson(res, 200, [
				{
					id: 'showcase-1',
					name: 'Kasir Kopi Kilat',
					blurb: 'Quick mobile POS for neighbourhood coffee stalls.',
					url: 'https://kasir-kopi.apps.nomi.build',
					stack: 'static',
					team: 'Kopi Kita Studio',
					showcased_at: '2026-12-10T08:00:00Z',
				},
			]);
		}

		if (req.method === 'GET' && pathname === '/api/llm/model-options') {
			return sendJson(res, 200, { groups: STUB_MODEL_GROUPS, current: DEFAULT_STUB_MODEL });
		}

		if ((req.method === 'GET' && pathname === '/api/sessions') || (req.method === 'GET' && pathname === '/api/chats')) {
			return sendJson(res, 200, { sessions: Array.from(buildSessions.values()).map(sessionSummary) });
		}
		if (req.method === 'POST' && (pathname === '/api/sessions' || pathname === '/api/chats')) {
			const sid = createStubUuid('22220000');
			buildSessions.set(sid, {
				id: sid,
				channel: 'web',
				chat_type: 'dm',
				title: 'New chat',
				updated_at: new Date().toISOString(),
				project_id: null,
				pinned: false,
				in_project_id: null,
				agent_active: false,
				agents: ['coding'],
				messages: [],
				queue: [],
			});
			return sendJson(res, 201, { session_id: sid });
		}
		const sessionDesignActionMatch = /^\/api\/sessions\/([^/]+)\/design\/(feedback|approval|select-and-build|swap-palette|publish)$/.exec(pathname);
		if (req.method === 'POST' && sessionDesignActionMatch) {
			const session = buildSessions.get(decodeURIComponent(sessionDesignActionMatch[1]));
			const action = sessionDesignActionMatch[2];
			const project = session?.project_id ? buildProjects.get(session.project_id) : null;
			if (!project) return res.writeHead(404).end();
			readJsonBody(req, (body) => {
				const now = new Date().toISOString();
				if (action === 'feedback') {
					const created = {
						id: `fb-${project.design.feedback.length + 1}`,
						number: project.design.feedback.length + 1,
						version: Number(body.version ?? 1),
						level: body.level ?? 'global',
						page: body.page ?? null,
						element_id: body.element_id ?? null,
						body: String(body.body ?? ''),
						pin: body.pin ?? null,
						status: 'open',
						resolved_in_version: null,
						resolution: null,
						created_at: now,
						resolved_at: null,
					};
					project.design.feedback.push(created);
					return sendJson(res, 201, created);
				}
				if (action === 'approval') {
					project.design.approval = { version: Number(body.version ?? 1), note: body.note ?? null, created_at: now };
					return sendJson(res, 200, project.design.approval);
				}
				if (action === 'select-and-build') {
					const version = Number(body.version ?? 1);
					project.design.approval = { version, note: body.note ?? null, created_at: now };
					return sendJson(res, 200, {
						approval: project.design.approval,
						handoff_version: version,
						direction_id: body.direction_id ?? 'warm-editorial',
						delegated_to: 'coding',
						project_id: project.id,
					});
				}
				if (action === 'swap-palette') {
					return sendJson(res, 200, {
						version: Number(body.version ?? 1),
						palette_id: body.palette_id ?? 'warm-editorial',
						palette_name: 'Warm Editorial',
						updated_tokens: 6,
					});
				}
				return sendJson(res, 200, { version: Number(body.version ?? 1), published_url: null, publish_error: null });
			});
			return;
		}
		const sessionSubMatch = /^\/api\/sessions\/([^/]+)\/(design|messages|thinking|model|agent-status|queue)(?:\/(.*))?$/.exec(pathname);
		if (sessionSubMatch) {
			const sid = decodeURIComponent(sessionSubMatch[1]);
			const section = sessionSubMatch[2];
			const tail = sessionSubMatch[3] ?? '';
			const session = buildSessions.get(sid);
			if (!session) return res.writeHead(404).end();
			if (section === 'design' && req.method === 'GET') {
				const project = session.project_id ? buildProjects.get(session.project_id) : null;
				if (!project) return sendJson(res, 200, { directions: null, previews: [], feedback: [], approval: null });
				return sendJson(res, 200, project.design);
			}
			if (section === 'thinking') {
				if (req.method === 'PUT') {
					return readJsonBody(req, (payload) => {
						if (typeof payload?.level === 'string') session.thinking = payload.level;
						res.writeHead(204).end();
					});
				}
				return sendJson(res, 200, { level: session.thinking ?? 'high' });
			}
			if (section === 'model') {
				if (req.method === 'PUT') {
					return readJsonBody(req, (payload) => {
						const next = typeof payload?.key === 'string' ? STUB_MODEL_CHOICES.get(payload.key) ?? null : null;
						session.model = next ?? DEFAULT_STUB_MODEL;
						sendJson(res, 200, { model: session.model });
					});
				}
				return sendJson(res, 200, { model: session.model ?? DEFAULT_STUB_MODEL });
			}
			if (section === 'agent-status') {
				return sendJson(res, 200, null);
			}
			if (section === 'queue') {
				if (req.method === 'POST' && tail.endsWith('/first')) {
					const jobId = decodeURIComponent(tail.slice(0, -'/first'.length));
					const idx = session.queue.findIndex((item) => (item.id ?? item.job_id) === jobId);
					if (idx > 0) {
						const [picked] = session.queue.splice(idx, 1);
						session.queue.unshift(picked);
					}
					return sendJson(res, 200, { asks: session.queue });
				}
				if (req.method === 'DELETE' && tail) {
					const jobId = decodeURIComponent(tail);
					session.queue = session.queue.filter((item) => (item.id ?? item.job_id) !== jobId);
					return sendJson(res, 200, { asks: session.queue });
				}
				return sendJson(res, 200, { asks: session.queue });
			}
			if (section === 'messages') {
				if (req.method === 'GET' && !tail) {
					return sendJson(res, 200, { messages: session.messages, has_more: false });
				}
				if (req.method === 'GET' && tail) {
					const found = session.messages.find((msg) => msg.id === decodeURIComponent(tail));
					if (!found) return res.writeHead(404).end();
					return sendJson(res, 200, found);
				}
				if (req.method === 'POST' && !tail) {
					readJsonBody(req, (body) => {
						const text = String(body.text ?? '').trim();
						const now = new Date().toISOString();
						const userMsg = {
							id: `msg-${session.messages.length + 1}`,
							sender: 'user',
							content: text,
							content_blocks: null,
							created_at: now,
							my_feedback: null,
							agent_display_name: null,
							memory_count: 0,
						};
						session.messages.push(userMsg);
						session.updated_at = now;
						const replyMsg = {
							id: `msg-${session.messages.length + 1}`,
							sender: 'assistant',
							content: text.toLowerCase() === 'stop' ? 'Stopped the current build step.' : `Got it. Updated preview for: ${text}`,
							content_blocks: null,
							created_at: now,
							my_feedback: null,
							agent_display_name: 'Koda',
							memory_count: 0,
						};
						session.messages.push(replyMsg);
						return sendJson(res, 201, { user_message: userMsg, ...(text.toLowerCase() === 'stop' ? { supervisor_reply: replyMsg } : {}) });
					});
					return;
				}
			}
		}
		const sessionSingleMatch = /^\/api\/(?:sessions|chats)\/([^/]+)$/.exec(pathname);
		if (sessionSingleMatch) {
			const sid = decodeURIComponent(sessionSingleMatch[1]);
			const session = buildSessions.get(sid);
			if (!session) return res.writeHead(404).end();
			if (req.method === 'GET') return sendJson(res, 200, sessionSummary(session));
			if (req.method === 'PATCH') {
				readJsonBody(req, (body) => {
					if (typeof body.title === 'string') session.title = body.title.trim();
					if (typeof body.pinned === 'boolean') session.pinned = body.pinned;
					if ('in_project_id' in body) session.in_project_id = body.in_project_id ?? null;
					sendJson(res, 200, { title: session.title, pinned: session.pinned, in_project_id: session.in_project_id });
				});
				return;
			}
			if (req.method === 'DELETE') {
				buildSessions.delete(sid);
				return res.writeHead(204).end();
			}
		}

		if (pathname === '/api/projects' && req.method === 'GET') {
			return sendJson(res, 200, {
				org_id: buildProjectOrgId,
				base_domain: 'apps.nomi.build',
				projects: Array.from(buildProjects.values())
					.filter((project) => project.org_id === buildProjectOrgId)
					.map(projectSummary),
			});
		}
		if (pathname === '/api/projects' && req.method === 'POST') {
			readJsonBody(req, (body) => {
				const projectId = createStubUuid('aaaaaaaa');
				const sessionId = createStubUuid('bbbbbbbb');
				const kind = body.kind === 'presentation' || body.kind === 'video' ? body.kind : 'web';
				const org = buildOrgs.find((entry) => entry.id === (body.org_id ?? buildProjectOrgId)) ?? buildOrgs[0];
				const now = new Date().toISOString();
				const slugName = `new-${kind}-app-${createdSeq}`;
				buildSessions.set(sessionId, {
					id: sessionId,
					channel: 'web',
					chat_type: 'project',
					title: slugName,
					updated_at: now,
					project_id: projectId,
					pinned: false,
					in_project_id: projectId,
					agent_active: false,
					agents: ['coding', 'design'],
					messages: [],
					queue: [],
				});
				buildProjects.set(projectId, {
					id: projectId,
					name: slugName,
					kind,
					description: 'New app started from Build Flow.',
					plan: '1. Gather requirements\n2. Build preview',
					status: 'ready',
					stack: 'static',
					files_version: 1,
					version: 1,
					session_id: sessionId,
					org_id: org.id,
					org_name: org.name,
					open_issues: 0,
					backend: 'none',
					created_at: now,
					updated_at: now,
					created_by: 'Mario Prasetyo',
					deploy_url: null,
					subdomain: null,
					deploys_count: 0,
					last_deploy: null,
					live_status: null,
					waiting_on_you: 0,
					unpublished_changes: 1,
					access: 'org',
					showcase: { showcase: false, blurb: null, url: null, can_edit: true },
					seo: body.seo ?? null,
					files: createWebProjectFiles(),
					secrets: [],
					ownDomains: [],
					publishes: [],
					requests: [],
					members: [
						{ user_id: 'u-1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: now },
					],
					tables: [],
					tableRows: {},
					board: { columns: [] },
					design: {
						directions: null,
						previews: [
							{
								version: 1,
								direction_id: kind === 'presentation' ? 'deck-v1' : kind === 'video' ? 'video-v1' : 'warm-editorial',
								title: slugName,
								kind: kind === 'presentation' ? 'deck' : kind === 'video' ? 'video' : 'design',
								pages: [{ path: 'index.html', title: 'Home' }],
								elements: [],
								preview_token: kind === 'presentation' ? DECK_PREVIEW_TOKEN : kind === 'video' ? VIDEO_PREVIEW_TOKEN : WEB_DESIGN_TOKEN,
								published_url: null,
								created_at: now,
							},
						],
						feedback: [],
						approval: null,
					},
				});
				sendJson(res, 201, { project_id: projectId, session_id: sessionId });
			});
			return;
		}
		const bySessionMatch = /^\/api\/projects\/by-session\/([^/]+)$/.exec(pathname);
		if (req.method === 'GET' && bySessionMatch) {
			const sid = decodeURIComponent(bySessionMatch[1]);
			const found = Array.from(buildProjects.values()).find((project) => project.session_id === sid);
			if (!found) return res.writeHead(404).end();
			return sendJson(res, 200, { id: found.id });
		}

		const projectMatch = /^\/api\/projects\/([^/]+)(?:\/(.*))?$/.exec(pathname);
		if (projectMatch) {
			const rawId = decodeURIComponent(projectMatch[1]);
			const rest = projectMatch[2] ?? '';
			const project = resolveProject(rawId);
			if (!project) return res.writeHead(404).end();

			if (!rest) {
				if (req.method === 'GET') return sendJson(res, 200, projectDetail(project));
				if (req.method === 'PATCH') {
					readJsonBody(req, (body) => {
						if (typeof body.name === 'string' && body.name.trim()) project.name = body.name.trim();
						project.updated_at = new Date().toISOString();
						sendJson(res, 200, projectDetail(project));
					});
					return;
				}
				if (req.method === 'DELETE') {
					buildProjects.delete(project.id);
					return res.writeHead(204).end();
				}
			}

			if (rest === 'duplicate' && req.method === 'POST') {
				const copyId = createStubUuid('cccccccc');
				const copySessionId = createStubUuid('dddddddd');
				const now = new Date().toISOString();
				buildSessions.set(copySessionId, {
					id: copySessionId,
					channel: 'web',
					chat_type: 'project',
					title: `${project.name}-copy`,
					updated_at: now,
					project_id: copyId,
					pinned: false,
					in_project_id: copyId,
					agent_active: false,
					agents: ['coding'],
					messages: [],
					queue: [],
				});
				buildProjects.set(copyId, {
					...project,
					id: copyId,
					session_id: copySessionId,
					name: `${project.name}-copy`,
					created_at: now,
					updated_at: now,
					deploy_url: null,
					deploys_count: 0,
					files: new Map(project.files),
				});
				return sendJson(res, 201, { project_id: copyId, session_id: copySessionId });
			}

			if (rest === 'transfer/orgs' && req.method === 'GET') {
				const q = (parsed.searchParams.get('q') ?? '').trim().toLowerCase();
				const targets = buildOrgs
					.filter((org) => org.id !== project.org_id && (!q || org.name.toLowerCase().includes(q)))
					.map((org) => ({ id: org.id, name: org.name, is_personal: false, owner_name: 'Dina Larasati', my_role: org.role }));
				return sendJson(res, 200, targets);
			}
			if (rest === 'transfer' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const target = buildOrgs.find((org) => org.id === body.target_org_id);
					if (!target) return res.writeHead(404).end();
					project.org_id = target.id;
					project.org_name = target.name;
					sendJson(res, 200, { ok: true });
				});
				return;
			}
			if (rest === 'move' && req.method === 'POST') {
				return sendJson(res, 200, { ok: true });
			}

			if (rest === 'preview' || rest.startsWith('preview/')) {
				const filePath = rest === 'preview' ? 'index.html' : decodeURIComponent(rest.slice('preview/'.length)) || 'index.html';
				const entry = project.files.get(filePath) ?? project.files.get('index.html');
				if (!entry) return res.writeHead(404).end('not found');
				return res.writeHead(200, { 'content-type': entry.contentType }).end(entry.content);
			}

			if (rest.startsWith('files/')) {
				const filePath = decodeURIComponent(rest.slice('files/'.length));
				if (req.method === 'GET') {
					const entry = project.files.get(filePath);
					if (!entry) return res.writeHead(404).end('File not found');
					return res.writeHead(200, { 'content-type': entry.contentType }).end(entry.content);
				}
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const content = String(body.content ?? '');
						const ext = filePath.split('.').pop()?.toLowerCase();
						const contentType = ext === 'html' ? 'text/html; charset=utf-8' : ext === 'json' ? 'application/json; charset=utf-8' : 'text/plain; charset=utf-8';
						project.files.set(filePath, { contentType, content });
						project.files_version += 1;
						project.unpublished_changes = (project.unpublished_changes ?? 0) + 1;
						project.updated_at = new Date().toISOString();
						sendJson(res, 200, { ok: true });
					});
					return;
				}
				if (req.method === 'DELETE') {
					project.files.delete(filePath);
					return res.writeHead(204).end();
				}
			}

			if (rest === 'hosting' && req.method === 'GET') {
				const live = project.publishes.find((row) => row.is_live);
				const relay = 'https://nomi-relay-4242.asia-southeast2.run.app/p/warung-kopi-menu';
				sendJson(res, 200, {
					app: live
						? { name: project.name, url: project.deploy_url, region: 'asia-southeast2', host: 'cloud_run', version: live.version, domains: project.ownDomains.map((one) => ({ hostname: one.hostname, ready: one.status === 'verified' })) }
						: null,
					relay: live ? { url: relay, region: 'asia-southeast2', state: 'ready' } : null,
					functions: live ? { url: `${relay}/functions`, region: 'asia-southeast2', names: ['daily-report', 'place-order', 'send-receipt'] } : null,
				});
				return true;
			}
			if (rest === 'deploy' && req.method === 'GET') {
				return sendJson(res, 200, {
					available: true,
					role: 'admin',
					url: project.deploy_url,
					publishes: project.publishes,
					backend_setup: null,
					unpublished_changes: project.unpublished_changes,
				});
			}
			if (rest === 'deploy/publish' && req.method === 'POST') {
				const nextVersion = project.publishes.reduce((max, row) => Math.max(max, row.version), 0) + 1;
				const now = new Date().toISOString();
				for (const row of project.publishes) row.is_live = false;
				const url = `https://${project.subdomain ?? project.name}.apps.nomi.build`;
				project.publishes.unshift({
					id: `pub-${nextVersion}`,
					environment: 'production',
					status: 'succeeded',
					url,
					error: null,
					version: nextVersion,
					rollback_of: null,
					rollback_of_version: null,
					can_roll_back: false,
					created_by: 'Mario Prasetyo',
					started_by_agent: null,
					created_at: now,
					finished_at: now,
					is_live: true,
					failure: null,
				});
				project.deploy_url = url;
				project.live_status = 'up';
				project.deploys_count = project.publishes.filter((row) => row.status === 'succeeded').length;
				project.unpublished_changes = 0;
				return sendJson(res, 200, { ok: true });
			}
			const publishDetailMatch = /^deploy\/publishes\/([^/]+)(\/rollback)?$/.exec(rest);
			if (publishDetailMatch) {
				const pubId = decodeURIComponent(publishDetailMatch[1]);
				const found = project.publishes.find((row) => row.id === pubId);
				if (publishDetailMatch[2] === '/rollback' && req.method === 'POST') {
					return sendJson(res, 200, { ok: true });
				}
				if (!found) return res.writeHead(404).end();
				return sendJson(res, 200, found);
			}
			if (rest === 'deploy/environments/production' && req.method === 'DELETE') {
				project.deploy_url = null;
				project.live_status = null;
				for (const row of project.publishes) row.is_live = false;
				return res.writeHead(204).end();
			}
			if (rest === 'deploy/metrics' && req.method === 'GET') {
				const range = parsed.searchParams.get('range') || '24h';
				return sendJson(res, 200, {
					range,
					step: '1h',
					buckets: [
						{ at: '2026-12-18T08:00:00Z', visitors: 38, requests: 120, errors_5xx: 0, errors_4xx: 1, p50_ms: 18, p95_ms: 42 },
						{ at: '2026-12-18T09:00:00Z', visitors: 62, requests: 210, errors_5xx: 1, errors_4xx: 2, p50_ms: 22, p95_ms: 54 },
					],
					totals: { visitors: 100, requests: 330, errors_5xx: 1, errors_4xx: 3, p50_ms: 20, p95_ms: 48 },
					previous_totals: { visitors: 88, requests: 290, errors_5xx: 0, errors_4xx: 1, p50_ms: 19, p95_ms: 44 },
					sources: [
						{ name: 'Instagram', share: 0.62 },
						{ name: 'WhatsApp', share: 0.38 },
					],
					form_sends: 14,
					uptime: { share: 0.998, since: '2026-12-16T08:00:00Z' },
					pageviews: 412,
					unique_visitors: 100,
					top_pages: [
						{ path: '/', views: 260 },
						{ path: '/menu', views: 152 },
					],
					client_error_count: 1,
					client_errors: [{ message: 'Menu photo timed out', path: '/', count: 1, last_seen: '2026-12-18T09:15:00Z' }],
					p95_load_ms: 340,
				});
			}
			if (rest === 'deploy/usage' && req.method === 'GET') {
				return sendJson(res, 200, {
					containers: [
						{
							service: 'web',
							container_id: 'c-warung-1',
							stats: { cpu_percent: 4.2, memory_usage_bytes: 96 * 1024 * 1024, memory_limit_bytes: 512 * 1024 * 1024, memory_percent: 18.7, net_rx_bytes: 12 * 1024 * 1024, net_tx_bytes: 28 * 1024 * 1024 },
						},
					],
				});
			}
			if (rest === 'deploy/logs' && req.method === 'GET') {
				return sendJson(res, 200, {
					lines: ['[web] server listening on :3000', '[web] GET / 200 14ms', '[web] GET /menu/items.json 200 6ms'],
					note: null,
				});
			}
			if (rest === 'deploy/requests') {
				if (req.method === 'GET') return sendJson(res, 200, { requests: project.requests });
				if (req.method === 'POST') {
					project.requests.unshift({
						id: `req-${project.requests.length + 1}`,
						requester_id: 'u-2',
						requester_name: 'Sari Wulandari',
						status: 'open',
						created_at: new Date().toISOString(),
						resolved_at: null,
						resolved_by: null,
					});
					return sendJson(res, 201, { ok: true });
				}
			}
			const requestActionMatch = /^deploy\/requests\/([^/]+)$/.exec(rest);
			if (requestActionMatch && req.method === 'POST') {
				const reqId = decodeURIComponent(requestActionMatch[1]);
				readJsonBody(req, (body) => {
					const found = project.requests.find((row) => row.id === reqId);
					if (found) found.status = body.action === 'approve' ? 'approved' : body.action === 'decline' ? 'declined' : 'cancelled';
					sendJson(res, 200, { ok: true });
				});
				return;
			}

			if (rest === 'usage' && req.method === 'GET') {
				return sendJson(res, 200, {
					month: '2026-12',
					current_month: '2026-12',
					timezone: 'Asia/Jakarta',
					counted_since: '2026-12-16T08:00:00Z',
					tokens: 48200,
					input_tokens: 31200,
					output_tokens: 17000,
					cached_input_tokens: 8400,
					own_key_tokens: 0,
					calls: 24,
					spend_usd: 0.42,
					by_model: [
						{ admin_model_id: 'm-1', label: 'Gemini Flash', provider: 'google', model_id: 'gemini-flash', source: 'nomi', tokens: 48200, calls: 24, spend_usd: 0.42 },
					],
					by_person: [
						{ user_id: 'u-1', name: 'Mario Prasetyo', tokens: 34200, calls: 18, spend_usd: 0.3 },
						{ user_id: 'u-2', name: 'Sari Wulandari', tokens: 14000, calls: 6, spend_usd: 0.12 },
					],
					shows_people: true,
					usd_to_idr: 16200,
				});
			}

			if (rest === 'domain') {
				if (req.method === 'GET') {
					return sendJson(res, 200, {
						hostname: project.subdomain ? `${project.subdomain}.apps.nomi.build` : null,
						subdomain: project.subdomain,
						url: project.deploy_url,
						can_edit: true,
						base_domain: 'apps.nomi.build',
						pending_hostname: null,
					});
				}
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const name = String(body.subdomain ?? '').trim().toLowerCase();
						if (name === 'taken') {
							return sendJson(res, 409, { available: false, reason: 'taken', message: 'That address is already taken.', suggestions: ['warung-kopi-id', 'warung-kopi-menu-2'] });
						}
						project.subdomain = name;
						project.deploy_url = `https://${name}.apps.nomi.build`;
						sendJson(res, 200, { url: project.deploy_url });
					});
					return;
				}
			}
			if (rest === 'domain/check' && req.method === 'GET') {
				const sub = (parsed.searchParams.get('subdomain') ?? '').trim().toLowerCase();
				const available = sub !== 'taken' && sub.length >= 3;
				return sendJson(res, 200, available ? { available: true } : { available: false, reason: 'taken', message: 'Try a different name.', suggestions: [`${sub}-id`, `${sub}-app`] });
			}
			if (rest === 'domains') {
				if (req.method === 'GET') return sendJson(res, 200, project.ownDomains);
				if (req.method === 'POST') {
					readJsonBody(req, (body) => {
						const hostname = String(body.hostname ?? '').trim().toLowerCase();
						project.ownDomains.push({
							hostname,
							primary: false,
							status: 'pending',
							records: [{ type: 'CNAME', name: hostname.split('.')[0], value: 'apps.nomi.build', found: false }],
							checked_at: new Date().toISOString(),
						});
						sendJson(res, 201, { hostname });
					});
					return;
				}
			}
			const ownDomainMatch = /^domains\/([^/]+)(?:\/(check|primary))?$/.exec(rest);
			if (ownDomainMatch) {
				const host = decodeURIComponent(ownDomainMatch[1]);
				const action = ownDomainMatch[2];
				const domain = project.ownDomains.find((item) => item.hostname === host);
				if (req.method === 'DELETE') {
					project.ownDomains = project.ownDomains.filter((item) => item.hostname !== host);
					return res.writeHead(204).end();
				}
				if (domain && action === 'check' && req.method === 'POST') {
					domain.status = 'verified';
					domain.records = domain.records.map((rec) => ({ ...rec, found: true }));
					domain.checked_at = new Date().toISOString();
					return sendJson(res, 200, domain);
				}
				if (domain && action === 'primary' && req.method === 'PUT') {
					for (const item of project.ownDomains) item.primary = item.hostname === host;
					return sendJson(res, 200, { ok: true });
				}
			}

			if (rest === 'seo' && req.method === 'PUT') {
				readJsonBody(req, (body) => {
					project.seo = {
						...(project.seo ?? {}),
						title: body.title || null,
						description: body.description || null,
						og_title: body.og_title || null,
						og_description: body.og_description || null,
						og_image_url: body.og_image_url || null,
						twitter_card: body.twitter_card === 'summary' ? 'summary' : 'summary_large_image',
					};
					sendJson(res, 200, project.seo);
				});
				return;
			}

			if (rest === 'branding') {
				const ensureBranding = () => {
					if (!project.seo) {
						project.seo = {
							title: null,
							description: null,
							og_title: null,
							og_description: null,
							og_image_url: null,
							twitter_card: 'summary_large_image',
							favicon_url: null,
							branding_theme: 'system',
							branding_accent: '#10b981',
							show_nomi_badge: true,
						};
					}
					return project.seo;
				};
				if (req.method === 'GET') {
					return sendJson(res, 200, {
						...ensureBranding(),
						can_hide_badge: true,
						plan_slug: 'pro',
						plan_name: 'Pro',
					});
				}
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const current = ensureBranding();
						if ('title' in body) current.title = body.title ? String(body.title).trim() : null;
						if ('description' in body) current.description = body.description ? String(body.description).trim() : null;
						if ('og_title' in body) current.og_title = body.og_title ? String(body.og_title).trim() : null;
						if ('og_description' in body) current.og_description = body.og_description ? String(body.og_description).trim() : null;
						if ('og_image_url' in body) current.og_image_url = body.og_image_url ? String(body.og_image_url).trim() : null;
						if ('twitter_card' in body) current.twitter_card = body.twitter_card === 'summary' ? 'summary' : 'summary_large_image';
						if ('favicon_url' in body) current.favicon_url = body.favicon_url ? String(body.favicon_url).trim() : null;
						if ('branding_theme' in body) {
							current.branding_theme = body.branding_theme === 'light' || body.branding_theme === 'dark' ? body.branding_theme : 'system';
						}
						if ('branding_accent' in body) current.branding_accent = body.branding_accent ? String(body.branding_accent).trim() : null;
						if ('show_nomi_badge' in body) current.show_nomi_badge = Boolean(body.show_nomi_badge);
						sendJson(res, 200, {
							...current,
							can_hide_badge: true,
							plan_slug: 'pro',
							plan_name: 'Pro',
						});
					});
					return;
				}
			}

			if (rest === 'branding/icon') {
				if (req.method === 'POST') {
					const chunks = [];
					req.on('data', (c) => chunks.push(c));
					req.on('end', () => {
						const buf = Buffer.concat(chunks);
						const ct = req.headers['content-type'] || 'image/png';
						const dataUrl = `data:${ct};base64,${buf.toString('base64')}`;
						if (!project.seo) project.seo = {};
						project.seo.favicon_url = dataUrl;
						sendJson(res, 200, { favicon_url: dataUrl });
					});
					return;
				}
				if (req.method === 'DELETE') {
					if (project.seo) project.seo.favicon_url = null;
					return res.writeHead(204).end();
				}
			}

			if (rest === 'seo/banner') {
				if (req.method === 'POST') {
					const chunks = [];
					req.on('data', (c) => chunks.push(c));
					req.on('end', () => {
						const buf = Buffer.concat(chunks);
						const ct = req.headers['content-type'] || 'image/png';
						const dataUrl = `data:${ct};base64,${buf.toString('base64')}`;
						if (!project.seo) project.seo = {};
						project.seo.og_image_url = dataUrl;
						sendJson(res, 200, { og_image_url: dataUrl });
					});
					return;
				}
				if (req.method === 'DELETE') {
					if (project.seo) project.seo.og_image_url = null;
					return res.writeHead(204).end();
				}
			}

			if (rest === 'database/tables' && req.method === 'GET') {
				return sendJson(res, 200, project.tables);
			}
			if (rest === 'database/query' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const sql = String(body.sql ?? '').toLowerCase();
					const key = sql.includes('orders') ? 'public.orders' : 'public.menu_items';
					const data = project.tableRows[key] ?? { columns: ['id'], rows: [] };
					sendJson(res, 200, { columns: data.columns, rows: data.rows, truncated: false, rows_affected: null, took_ms: 4 });
				});
				return;
			}
			const dbRowMatch = /^database\/tables\/([^/]+)\/([^/]+)\/rows$/.exec(rest);
			if (dbRowMatch && req.method === 'PATCH') {
				readJsonBody(req, (body) => {
					sendJson(res, 200, { row: { ...(body.key ?? {}), ...(body.changes ?? {}) } });
				});
				return;
			}
			if (rest === 'database/dump' && req.method === 'GET') {
				return res
					.writeHead(200, {
						'content-type': 'application/sql; charset=utf-8',
						'content-disposition': `attachment; filename="${project.name}.sql"`,
					})
					.end('-- Warung Kopi stub dump\nSELECT 1;\n');
			}
			if (rest === 'relay' && req.method === 'GET') {
				return sendJson(res, 200, { backend: 'drizzle' });
			}

			if (rest === 'board' && req.method === 'GET') {
				return sendJson(res, 200, project.board);
			}
			const issueMoveMatch = /^issues\/(\d+)\/(move|retry)$/.exec(rest);
			if (issueMoveMatch && req.method === 'POST') {
				const num = Number(issueMoveMatch[1]);
				const action = issueMoveMatch[2];
				readJsonBody(req, (body) => {
					if (action === 'move') {
						let moved = null;
						for (const col of project.board.columns) {
							const idx = col.issues.findIndex((item) => item.number === num);
							if (idx >= 0) [moved] = col.issues.splice(idx, 1);
						}
						const targetCol = project.board.columns.find((col) => col.id === body.column_id);
						if (moved && targetCol) {
							moved.column_id = targetCol.id;
							targetCol.issues.splice(Math.max(0, Number(body.index ?? 0)), 0, moved);
						}
					}
					sendJson(res, 200, { ok: true });
				});
				return;
			}

			if (rest === 'members' && req.method === 'GET') {
				return sendJson(res, 200, { access: project.access, my_role: 'admin', me: 'u-1', people: project.members });
			}
			if (rest === 'invites' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					sendJson(res, 201, { added: false, path: `/invite/stub-${encodeURIComponent(body.email ?? 'guest')}`, expires_at: '2026-12-25T10:00:00Z' });
				});
				return;
			}
			const memberMatch = /^members\/([^/]+)$/.exec(rest);
			if (memberMatch) {
				const uid = decodeURIComponent(memberMatch[1]);
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const person = project.members.find((item) => item.user_id === uid);
						if (person) person.project_role = body.role;
						sendJson(res, 200, { ok: true });
					});
					return;
				}
				if (req.method === 'DELETE') {
					project.members = project.members.filter((item) => item.user_id !== uid);
					return res.writeHead(204).end();
				}
			}
			if (rest === 'access' && req.method === 'PUT') {
				readJsonBody(req, (body) => {
					if (body.access === 'org' || body.access === 'members') project.access = body.access;
					sendJson(res, 200, { access: project.access });
				});
				return;
			}

			if (rest === 'secrets' && req.method === 'GET') {
				return sendJson(res, 200, { secrets: project.secrets, can_edit: true });
			}
			const secretMatch = /^secrets\/([^/]+)$/.exec(rest);
			if (secretMatch) {
				const name = decodeURIComponent(secretMatch[1]).toUpperCase();
				if (req.method === 'PUT') {
					const existing = project.secrets.find((item) => item.name === name);
					const now = new Date().toISOString();
					if (existing) existing.updated_at = now;
					else project.secrets.push({ name, updated_at: now, updated_by_name: 'Mario Prasetyo' });
					return sendJson(res, 200, { ok: true });
				}
				if (req.method === 'DELETE') {
					project.secrets = project.secrets.filter((item) => item.name !== name);
					return res.writeHead(204).end();
				}
			}

			if (rest === 'export' && req.method === 'GET') {
				let bytes = 0;
				for (const entry of project.files.values()) bytes += Buffer.byteLength(entry.content, 'utf8');
				return sendJson(res, 200, {
					name: project.name,
					files: project.files.size,
					bytes,
					database: project.tables.length ? 'postgres' : 'none',
					env: project.secrets.map((item) => item.name),
				});
			}
			if (rest === 'export/zip' && req.method === 'GET') {
				return res
					.writeHead(200, {
						'content-type': 'application/zip',
						'content-disposition': `attachment; filename="${project.name}.zip"`,
					})
					.end(Buffer.from('PK\x05\x06' + '\x00'.repeat(18), 'binary'));
			}
			if (rest === 'export/github' && req.method === 'POST') {
				return sendJson(res, 200, { ok: true });
			}

			if (rest === 'seo/audit' && req.method === 'GET') {
				const ensureSeoAudit = () => {
					if (project.seoAudit) return project.seoAudit;
					const checks = [
						{ id: 'home-reachability', title: 'Home page reachability', group: 'seo', severity: 'critical', status: 'pass', summary: 'Your published home page responds cleanly.', recommendation: null, fix_prompt: null },
						{ id: 'indexability', title: 'Indexability', group: 'seo', severity: 'critical', status: 'pass', summary: 'No blocking noindex tags found.', recommendation: null, fix_prompt: null },
						{ id: 'ai-crawler-access', title: 'AI crawler access', group: 'seo', severity: 'medium', status: 'warn', summary: 'No robots.txt file found to guide search and AI crawlers.', recommendation: 'Add a robots.txt file allowing public routes.', fix_prompt: 'Add a public/robots.txt file allowing search and AI crawlers on public pages.' },
						{ id: 'not-found-pages', title: 'Not-found pages', group: 'best_practices', severity: 'medium', status: 'warn', summary: 'No dedicated 404 or not-found page detected.', recommendation: 'Add a friendly 404 page with a link back home.', fix_prompt: 'Create a clean 404 page with plain copy and a link back home.' },
						{ id: 'content-in-html', title: 'Content in the HTML', group: 'seo', severity: 'high', status: 'pass', summary: 'Meaningful content is rendered inside the initial HTML.', recommendation: null, fix_prompt: null },
						{ id: 'core-page-metadata', title: 'Core page metadata', group: 'seo', severity: 'critical', status: 'pass', summary: 'Both page title and meta description are configured.', recommendation: null, fix_prompt: null },
						{ id: 'social-preview-title', title: 'Social preview title', group: 'seo', severity: 'medium', status: 'pass', summary: 'OpenGraph title is set for shared links.', recommendation: null, fix_prompt: null },
						{ id: 'title-description-uniqueness', title: 'Title and description uniqueness', group: 'seo', severity: 'medium', status: 'pass', summary: 'Title and description are distinct across primary views.', recommendation: null, fix_prompt: null },
						{ id: 'mobile-viewport', title: 'Mobile viewport', group: 'accessibility', severity: 'critical', status: 'pass', summary: 'Responsive viewport meta tag is present.', recommendation: null, fix_prompt: null },
						{ id: 'secure-connection', title: 'Secure connection', group: 'best_practices', severity: 'critical', status: 'pass', summary: 'Published app is served over HTTPS.', recommendation: null, fix_prompt: null },
						{ id: 'broken-links', title: 'Broken links', group: 'seo', severity: 'high', status: 'pass', summary: 'No empty or broken placeholder links detected.', recommendation: null, fix_prompt: null },
						{ id: 'form-field-labels', title: 'Form field labels', group: 'accessibility', severity: 'high', status: 'pass', summary: 'Form controls include labels or aria-label attributes.', recommendation: null, fix_prompt: null },
						{ id: 'button-link-names', title: 'Button and link names', group: 'accessibility', severity: 'high', status: 'pass', summary: 'Interactive buttons and links carry readable labels.', recommendation: null, fix_prompt: null },
						{ id: 'core-web-vitals', title: 'Core Web Vitals', group: 'performance', severity: 'high', status: 'pass', summary: 'Asset sizes and loading priorities are friendly to LCP and CLS.', recommendation: null, fix_prompt: null },
						{ id: 'crawler-rules', title: 'Crawler rules', group: 'seo', severity: 'medium', status: 'warn', summary: 'No robots.txt file found.', recommendation: 'Add a robots.txt referencing your sitemap.', fix_prompt: 'Add a robots.txt file that allows indexing and points to /sitemap.xml.' },
						{ id: 'sitemap', title: 'Sitemap', group: 'seo', severity: 'medium', status: 'warn', summary: 'No sitemap.xml found in project files.', recommendation: 'Generate a sitemap.xml listing all public routes.', fix_prompt: 'Add a sitemap.xml listing all public pages of the app.' },
						{ id: 'one-main-heading', title: 'One main heading', group: 'accessibility', severity: 'medium', status: 'pass', summary: 'Page has one clear h1 heading.', recommendation: null, fix_prompt: null },
						{ id: 'structured-data', title: 'Structured data fits the page type', group: 'seo', severity: 'low', status: 'info', summary: 'No JSON-LD structured data found.', recommendation: 'Add schema.org JSON-LD matching your app type.', fix_prompt: 'Add a valid schema.org JSON-LD script in head.' },
						{ id: 'image-alt-text', title: 'Image alt text', group: 'accessibility', severity: 'high', status: 'pass', summary: 'Images in HTML include alt attributes.', recommendation: null, fix_prompt: null },
						{ id: 'page-language', title: 'Page language', group: 'accessibility', severity: 'high', status: 'pass', summary: 'Document html element sets a lang attribute.', recommendation: null, fix_prompt: null },
						{ id: 'valid-aria', title: 'Valid ARIA', group: 'accessibility', severity: 'medium', status: 'pass', summary: 'No invalid ARIA role syntax detected.', recommendation: null, fix_prompt: null },
						{ id: 'zoom-allowed', title: 'Zoom allowed', group: 'accessibility', severity: 'high', status: 'pass', summary: 'Pinch-to-zoom is allowed for low-vision visitors.', recommendation: null, fix_prompt: null },
						{ id: 'main-image-eager', title: 'Main image loads eagerly', group: 'performance', severity: 'medium', status: 'pass', summary: 'Above-the-fold hero imagery loads eagerly.', recommendation: null, fix_prompt: null },
						{ id: 'social-tags', title: 'Social tags', group: 'seo', severity: 'medium', status: 'warn', summary: 'Upload a preview banner to complete social cards.', recommendation: 'Upload a 1200x630 banner in Branding.', fix_prompt: 'Add complete og:title, og:description, and og:image tags in head.' },
						{ id: 'redirect-chains', title: 'Redirect chains', group: 'performance', severity: 'low', status: 'pass', summary: 'No client-side redirect chains detected.', recommendation: null, fix_prompt: null },
						{ id: 'image-alt-quality', title: 'Image alt text quality', group: 'accessibility', severity: 'low', status: 'pass', summary: 'Image descriptions look concise and specific.', recommendation: null, fix_prompt: null },
						{ id: 'page-landmarks', title: 'Page landmarks', group: 'accessibility', severity: 'medium', status: 'pass', summary: 'Semantic landmarks organize the layout.', recommendation: null, fix_prompt: null },
						{ id: 'heading-order', title: 'Heading order', group: 'accessibility', severity: 'medium', status: 'pass', summary: 'Heading levels follow a logical hierarchy.', recommendation: null, fix_prompt: null },
						{ id: 'title-description-quality', title: 'Title and description quality', group: 'seo', severity: 'medium', status: 'pass', summary: 'Title length is 34 characters.', recommendation: null, fix_prompt: null },
						{ id: 'trust-pages', title: 'Trust pages', group: 'best_practices', severity: 'low', status: 'info', summary: 'No privacy, terms, or contact page detected.', recommendation: 'Add Contact and Privacy links in the footer.', fix_prompt: 'Add footer links for Contact and Privacy policy.' },
						{ id: 'social-preview-image', title: 'Social preview image', group: 'seo', severity: 'medium', status: 'warn', summary: 'No social preview banner image configured.', recommendation: 'Upload a 1200x630 banner in Branding.', fix_prompt: 'Add a 1200x630 OpenGraph preview image in head.' },
						{ id: 'html-foundations', title: 'HTML foundations', group: 'best_practices', severity: 'high', status: 'pass', summary: 'Valid HTML5 doctype and UTF-8 charset present.', recommendation: null, fix_prompt: null },
						{ id: 'distinct-link-text', title: 'Distinct link text', group: 'accessibility', severity: 'low', status: 'pass', summary: 'Links use descriptive labels.', recommendation: null, fix_prompt: null },
						{ id: 'image-weight', title: 'Image weight', group: 'performance', severity: 'medium', status: 'pass', summary: 'All image assets are lightweight (under 500 KB).', recommendation: null, fix_prompt: null },
					];
					const initialRun = {
						id: 'audit-1',
						audit_type: 'quick',
						code_version: 3,
						published_version: 2,
						performance_score: 96,
						accessibility_score: 98,
						best_practices_score: 92,
						seo_score: 84,
						checks_total: checks.length,
						checks_passed: checks.filter((c) => c.status === 'pass').length,
						checks_warned: checks.filter((c) => c.status === 'warn' || c.status === 'info').length,
						checks_failed: checks.filter((c) => c.status === 'fail').length,
						changes_summary: 'Initial audit',
						checks,
						created_at: new Date(Date.now() - 45 * 60 * 1000).toISOString(),
					};
					project.seoAudit = {
						latest: initialRun,
						history: [initialRun],
						autopilot: {
							quick_audit_enabled: true,
							standard_audit_enabled: false,
							comprehensive_audit_enabled: false,
							auto_fix_mode: 'off',
							auto_publish_fixes: false,
						},
						can_use_paid_audits: false,
						plan_slug: 'free',
						plan_name: 'Free',
					};
					return project.seoAudit;
				};
				return sendJson(res, 200, ensureSeoAudit());
			}
			if (rest === 'seo/audit/run' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const current = project.seoAudit ?? {
						latest: null,
						history: [],
						autopilot: { quick_audit_enabled: true, standard_audit_enabled: false, comprehensive_audit_enabled: false, auto_fix_mode: 'off', auto_publish_fixes: false },
						can_use_paid_audits: false,
						plan_slug: 'free',
						plan_name: 'Free',
					};
					const baseChecks = current.latest?.checks ?? [];
					const nextRun = {
						id: `audit-${Date.now()}`,
						audit_type: body.audit_type || 'quick',
						code_version: (current.latest?.code_version ?? 2) + 1,
						published_version: current.latest?.published_version ?? 2,
						performance_score: 97,
						accessibility_score: 98,
						best_practices_score: 94,
						seo_score: 88,
						checks_total: baseChecks.length || 34,
						checks_passed: baseChecks.filter((c) => c.status === 'pass').length,
						checks_warned: baseChecks.filter((c) => c.status === 'warn' || c.status === 'info').length,
						checks_failed: baseChecks.filter((c) => c.status === 'fail').length,
						changes_summary: current.history.length ? '+1 passed' : 'Initial audit',
						checks: baseChecks,
						created_at: new Date().toISOString(),
					};
					current.latest = nextRun;
					current.history = [nextRun, ...current.history].slice(0, 20);
					project.seoAudit = current;
					sendJson(res, 200, current);
				});
				return;
			}
			if (rest === 'seo/audit/autopilot' && req.method === 'PUT') {
				readJsonBody(req, (body) => {
					if (!project.seoAudit) {
						project.seoAudit = {
							latest: null,
							history: [],
							autopilot: { quick_audit_enabled: true, standard_audit_enabled: false, comprehensive_audit_enabled: false, auto_fix_mode: 'off', auto_publish_fixes: false },
							can_use_paid_audits: false,
							plan_slug: 'free',
							plan_name: 'Free',
						};
					}
					project.seoAudit.autopilot = {
						...project.seoAudit.autopilot,
						...('quick_audit_enabled' in body ? { quick_audit_enabled: Boolean(body.quick_audit_enabled) } : {}),
						...('standard_audit_enabled' in body ? { standard_audit_enabled: Boolean(body.standard_audit_enabled) } : {}),
						...('comprehensive_audit_enabled' in body ? { comprehensive_audit_enabled: Boolean(body.comprehensive_audit_enabled) } : {}),
						...('auto_fix_mode' in body ? { auto_fix_mode: String(body.auto_fix_mode) } : {}),
						...('auto_publish_fixes' in body ? { auto_publish_fixes: Boolean(body.auto_publish_fixes) } : {}),
					};
					sendJson(res, 200, project.seoAudit.autopilot);
				});
				return;
			}

			// ── Files & Media ─────────────────────────────────────────────────────────────────
			const ensureMedia = () => {
				if (project.mediaItems) return project.mediaItems;
				project.mediaItems = [
					{
						id: 'm-folder-1',
						folder: '',
						name: 'menu-photos',
						is_folder: true,
						content_type: 'inode/directory',
						category: 'folder',
						size_bytes: 0,
						public_url: null,
						created_at: '2026-12-17T08:00:00Z',
					},
					{
						id: 'm-img-1',
						folder: '',
						name: 'kopi-susu-hero.svg',
						is_folder: false,
						content_type: 'image/svg+xml',
						category: 'image',
						size_bytes: 18420,
						public_url: 'data:image/svg+xml;utf8,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="320" height="200" viewBox="0 0 320 200"><rect width="320" height="200" fill="#18201c"/><circle cx="160" cy="100" r="52" fill="#10b981" opacity="0.22"/><rect x="130" y="72" width="60" height="58" rx="12" fill="#10b981"/></svg>'),
						created_at: '2026-12-18T09:12:00Z',
					},
					{
						id: 'm-doc-1',
						folder: '',
						name: 'catering-price-list.pdf',
						is_folder: false,
						content_type: 'application/pdf',
						category: 'document',
						size_bytes: 248900,
						public_url: '/hooks/sites/' + project.id + '/media/m-doc-1/catering-price-list.pdf',
						created_at: '2026-12-16T14:30:00Z',
					},
					{
						id: 'm-img-2',
						folder: 'menu-photos',
						name: 'es-kopi-gula-aren.svg',
						is_folder: false,
						content_type: 'image/svg+xml',
						category: 'image',
						size_bytes: 14200,
						public_url: 'data:image/svg+xml;utf8,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="320" height="200" viewBox="0 0 320 200"><rect width="320" height="200" fill="#1f1b17"/><circle cx="160" cy="100" r="46" fill="#d97706" opacity="0.3"/></svg>'),
						created_at: '2026-12-17T08:15:00Z',
					},
				];
				return project.mediaItems;
			};
			if (rest === 'media' && req.method === 'GET') {
				const folder = (parsed.searchParams.get('folder') || '').replace(/^\/+|\/+$/g, '');
				const all = ensureMedia();
				const items = all
					.filter((i) => i.folder === folder)
					.sort((a, b) => Number(b.is_folder) - Number(a.is_folder) || Date.parse(b.created_at) - Date.parse(a.created_at));
				const total_bytes = all.filter((i) => !i.is_folder).reduce((acc, i) => acc + i.size_bytes, 0);
				return sendJson(res, 200, { folder, items, total_bytes, count: items.length });
			}
			if (rest === 'media/folders' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const all = ensureMedia();
					const folder = String(body.folder || '').replace(/^\/+|\/+$/g, '');
					const name = String(body.name || '').trim();
					if (!name) return sendJson(res, 400, { error: 'Folder name is required' });
					const item = {
						id: `m-folder-${Date.now()}`,
						folder,
						name,
						is_folder: true,
						content_type: 'inode/directory',
						category: 'folder',
						size_bytes: 0,
						public_url: null,
						created_at: new Date().toISOString(),
					};
					all.unshift(item);
					sendJson(res, 201, item);
				});
				return;
			}
			if (rest === 'media/upload' && req.method === 'POST') {
				const chunks = [];
				req.on('data', (c) => chunks.push(c));
				req.on('end', () => {
					const buf = Buffer.concat(chunks);
					const all = ensureMedia();
					const name = decodeURIComponent(String(req.headers['x-file-name'] || `file-${Date.now()}.bin`));
					const folder = String(req.headers['x-folder-path'] || '').replace(/^\/+|\/+$/g, '');
					const ct = String(req.headers['content-type'] || 'application/octet-stream').split(';')[0].trim();
					const category = ct.startsWith('image/') ? 'image' : ct.startsWith('video/') || ct.startsWith('audio/') ? 'media' : ct === 'application/pdf' || ct.startsWith('text/') ? 'document' : 'other';
					const id = `m-${Date.now()}`;
					const public_url = ct.startsWith('image/') ? `data:${ct};base64,${buf.toString('base64')}` : `/hooks/sites/${project.id}/media/${id}/${encodeURIComponent(name)}`;
					const item = { id, folder, name, is_folder: false, content_type: ct, category, size_bytes: buf.length, public_url, created_at: new Date().toISOString() };
					all.unshift(item);
					sendJson(res, 201, item);
				});
				return;
			}
			if (rest === 'media/bulk-delete' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const ids = new Set(Array.isArray(body.ids) ? body.ids : []);
					project.mediaItems = ensureMedia().filter((i) => !ids.has(i.id));
					res.writeHead(204).end();
				});
				return;
			}
			const mediaDeleteMatch = /^media\/([^/]+)$/.exec(rest);
			if (mediaDeleteMatch && req.method === 'DELETE') {
				const targetId = decodeURIComponent(mediaDeleteMatch[1]);
				project.mediaItems = ensureMedia().filter((i) => i.id !== targetId);
				return res.writeHead(204).end();
			}

			// ── Email ─────────────────────────────────────────────────────────────────────────
			const ensureEmail = () => {
				if (project.emailState) return project.emailState;
				project.emailState = {
					identities: [],
					messages: [],
					suppressions: [],
				};
				return project.emailState;
			};
			const emailReputation = (messages) => {
				const sent = messages.length;
				if (!sent) return { sent: 0, delivered: 0, bounced: 0, complained: 0, delivery_rate: 0, bounce_rate: 0, complaint_rate: 0 };
				const delivered = messages.filter((m) => m.status === 'delivered' || m.status === 'queued').length;
				const bounced = messages.filter((m) => m.status === 'bounced').length;
				const complained = messages.filter((m) => m.status === 'complained').length;
				return {
					sent,
					delivered,
					bounced,
					complained,
					delivery_rate: Math.round((delivered / sent) * 1000) / 10,
					bounce_rate: Math.round((bounced / sent) * 1000) / 10,
					complaint_rate: Math.round((complained / sent) * 1000) / 10,
				};
			};
			if (rest === 'email' && req.method === 'GET') {
				const st = ensureEmail();
				return sendJson(res, 200, { ...st, reputation: emailReputation(st.messages) });
			}
			if (rest === 'email/identities' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const st = ensureEmail();
					const kind = body.kind === 'domain' ? 'domain' : 'address';
					const value = String(body.value || '').trim().toLowerCase();
					if (!value) return sendJson(res, 400, { error: 'Enter a valid email address or domain.' });
					if (st.identities.some((i) => i.kind === kind && i.value === value)) {
						return sendJson(res, 409, { error: 'That sender is already added.' });
					}
					const token = Math.random().toString(36).slice(2, 12);
					const item = {
						id: `eid-${Date.now()}`,
						kind,
						value,
						status: 'pending',
						dns_records: kind === 'domain'
							? [
								{ record_type: 'TXT', host: value, value: `nomi-verify=${token}` },
								{ record_type: 'TXT', host: value, value: 'v=spf1 include:_spf.nomi.build ~all' },
								{ record_type: 'CNAME', host: `nomi._domainkey.${value}`, value: 'dkim.nomi.build' },
								{ record_type: 'TXT', host: `_dmarc.${value}`, value: 'v=DMARC1; p=none' },
							]
							: [],
						verified_at: null,
						created_at: new Date().toISOString(),
					};
					st.identities.unshift(item);
					sendJson(res, 201, item);
				});
				return;
			}
			const emailVerifyMatch = /^email\/identities\/([^/]+)\/verify$/.exec(rest);
			if (emailVerifyMatch && req.method === 'POST') {
				const st = ensureEmail();
				const item = st.identities.find((i) => i.id === decodeURIComponent(emailVerifyMatch[1]));
				if (!item) return sendJson(res, 404, { error: 'Sender not found.' });
				item.status = 'verified';
				item.verified_at = new Date().toISOString();
				return sendJson(res, 200, item);
			}
			const emailIdentityDel = /^email\/identities\/([^/]+)$/.exec(rest);
			if (emailIdentityDel && req.method === 'DELETE') {
				const st = ensureEmail();
				st.identities = st.identities.filter((i) => i.id !== decodeURIComponent(emailIdentityDel[1]));
				return res.writeHead(204).end();
			}
			if (rest === 'email/send' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const st = ensureEmail();
					const from = String(body.from_address || '').trim().toLowerCase();
					const to = String(body.to_address || '').trim().toLowerCase();
					const subject = String(body.subject || '').trim();
					if (!from || !to || !subject) return sendJson(res, 400, { error: 'Fill in From, To, and Subject.' });
					if (st.suppressions.some((s) => s.email === to)) {
						return sendJson(res, 409, { error: `${to} is on your suppression list.` });
					}
					const msg = {
						id: `em-${Date.now()}`,
						from_address: from,
						to_address: to,
						subject,
						status: 'delivered',
						error_reason: null,
						created_at: new Date().toISOString(),
					};
					st.messages.unshift(msg);
					sendJson(res, 201, msg);
				});
				return;
			}
			if (rest === 'email/suppressions' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const st = ensureEmail();
					const email = String(body.email || '').trim().toLowerCase();
					if (!email || !email.includes('@')) return sendJson(res, 400, { error: 'Enter a valid email address.' });
					const item = {
						id: `sup-${Date.now()}`,
						email,
						reason: body.reason || 'manual',
						created_at: new Date().toISOString(),
					};
					st.suppressions = [item, ...st.suppressions.filter((s) => s.email !== email)];
					sendJson(res, 201, item);
				});
				return;
			}
			if (rest === 'email/suppressions/import' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const st = ensureEmail();
					const lines = String(body.csv || '').split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
					let imported = 0;
					for (const line of lines) {
						const [rawEmail, rawReason] = line.split(',').map((s) => s.trim().replace(/^"|"$/g, ''));
						if (!rawEmail || !rawEmail.includes('@')) continue;
						const email = rawEmail.toLowerCase();
						if (!st.suppressions.some((s) => s.email === email)) {
							st.suppressions.unshift({ id: `sup-${Date.now()}-${imported}`, email, reason: rawReason || 'manual', created_at: new Date().toISOString() });
							imported += 1;
						}
					}
					sendJson(res, 200, { imported, skipped: Math.max(0, lines.length - imported) });
				});
				return;
			}
			if (rest === 'email/suppressions/export' && req.method === 'GET') {
				const st = ensureEmail();
				const csv = ['address,reason,suppressed_at', ...st.suppressions.map((s) => `${s.email},${s.reason},${s.created_at}`)].join('\n') + '\n';
				return res.writeHead(200, { 'content-type': 'text/csv; charset=utf-8', 'content-disposition': 'attachment; filename="suppressions.csv"' }).end(csv);
			}
			const supDel = /^email\/suppressions\/([^/]+)$/.exec(rest);
			if (supDel && req.method === 'DELETE') {
				const st = ensureEmail();
				st.suppressions = st.suppressions.filter((s) => s.id !== decodeURIComponent(supDel[1]));
				return res.writeHead(204).end();
			}

			// ── Analytics ─────────────────────────────────────────────────────────────────────
			if (rest === 'analytics' && req.method === 'GET') {
				const range = parsed.searchParams.get('range') || '7d';
				const now = Date.now();
				const labels = range === '24h'
					? ['6 AM', '9 AM', '12 PM', '3 PM', '6 PM', '9 PM', '12 AM', '3 AM']
					: ['Dec 14', 'Dec 15', 'Dec 16', 'Dec 17', 'Dec 18', 'Dec 19', 'Dec 20', 'Dec 21'];
				const vData = range === '24h' ? [4, 12, 24, 18, 31, 22, 9, 6] : [18, 24, 21, 35, 42, 38, 51, 46];
				const pData = vData.map((v) => Math.round(v * 2.4));
				const series = labels.map((label, idx) => ({
					timestamp: new Date(now - (labels.length - 1 - idx) * 86400_000).toISOString(),
					label,
					visitors: vData[idx],
					pageviews: pData[idx],
					bounce_rate: Math.max(18, 44 - idx * 2),
					avg_duration_secs: 84 + idx * 7,
				}));
				const visitors = vData.reduce((a, b) => a + b, 0);
				const pageviews = pData.reduce((a, b) => a + b, 0);
				return sendJson(res, 200, {
					range,
					visitors,
					pageviews,
					bounce_rate: 31.4,
					avg_duration_secs: 112,
					series,
					pages: [
						{ path: '/', views: Math.round(pageviews * 0.52), visitors: Math.round(visitors * 0.68) },
						{ path: '/menu', views: Math.round(pageviews * 0.28), visitors: Math.round(visitors * 0.44) },
						{ path: '/order', views: Math.round(pageviews * 0.14), visitors: Math.round(visitors * 0.24) },
						{ path: '/hours', views: Math.round(pageviews * 0.06), visitors: Math.round(visitors * 0.12) },
					],
					referrers: [
						{ name: 'Direct', visitors: Math.round(visitors * 0.42), share: 42.0 },
						{ name: 'Instagram', visitors: Math.round(visitors * 0.31), share: 31.0 },
						{ name: 'WhatsApp', visitors: Math.round(visitors * 0.18), share: 18.0 },
						{ name: 'Google search', visitors: Math.round(visitors * 0.09), share: 9.0 },
					],
					can_use_extended_ranges: false,
					plan_slug: 'free',
					plan_name: 'Free',
				});
			}

			// ── Roadmap ───────────────────────────────────────────────────────────────────────
			const ensureRoadmap = () => {
				if (project.roadmap) return project.roadmap;
				project.roadmap = [
					{
						id: 'init-1',
						title: 'Kopi Kita Ordering App',
						status: 'in_progress',
						product_notes:
							'Point-of-sale and QRIS menu for Warung Kopi Bu Siti.\nTouch-friendly layout for counter tablets and customer phones.\nDaily sales summary and quick out-of-stock toggles.',
						engineering_notes: 'Keep checkout under two taps and persist orders in Postgres.',
						position: 0,
						milestones: [
							{ id: 'ms-1', initiative_id: 'init-1', title: 'Menu and register', status: 'completed', position: 0, created_at: '2026-12-16T08:00:00Z', updated_at: '2026-12-18T10:00:00Z' },
							{ id: 'ms-2', initiative_id: 'init-1', title: 'Order history and receipts', status: 'completed', position: 1, created_at: '2026-12-17T08:00:00Z', updated_at: '2026-12-19T10:00:00Z' },
							{ id: 'ms-3', initiative_id: 'init-1', title: 'Sales reports', status: 'not_started', position: 2, created_at: '2026-12-18T08:00:00Z', updated_at: '2026-12-18T08:00:00Z' },
						],
						created_at: '2026-12-16T08:00:00Z',
						updated_at: '2026-12-19T10:00:00Z',
					},
				];
				return project.roadmap;
			};
			const formatInit = (item) => ({
				...item,
				completed_count: item.milestones.filter((m) => m.status === 'completed').length,
				total_count: item.milestones.length,
			});
			if (rest === 'roadmap' && req.method === 'GET') {
				return sendJson(res, 200, { initiatives: ensureRoadmap().map(formatInit) });
			}
			if (rest === 'roadmap/initiatives' && req.method === 'POST') {
				readJsonBody(req, (body) => {
					const title = String(body.title || '').trim();
					if (!title) return sendJson(res, 400, { error: 'Title is required.' });
					const list = ensureRoadmap();
					const nowIso = new Date().toISOString();
					const created = {
						id: `init-${Date.now()}`,
						title,
						status: body.status || 'draft',
						product_notes: String(body.product_notes || ''),
						engineering_notes: String(body.engineering_notes || ''),
						position: list.length,
						milestones: [],
						created_at: nowIso,
						updated_at: nowIso,
					};
					list.push(created);
					sendJson(res, 201, formatInit(created));
				});
				return;
			}
			const initMatch = /^roadmap\/initiatives\/([^/]+)$/.exec(rest);
			if (initMatch) {
				const initId = decodeURIComponent(initMatch[1]);
				const list = ensureRoadmap();
				const item = list.find((i) => i.id === initId);
				if (!item) return sendJson(res, 404, { error: 'Initiative not found.' });
				if (req.method === 'PATCH') {
					readJsonBody(req, (body) => {
						if (typeof body.title === 'string' && body.title.trim()) item.title = body.title.trim();
						if (typeof body.status === 'string') item.status = body.status;
						if (typeof body.product_notes === 'string') item.product_notes = body.product_notes;
						if (typeof body.engineering_notes === 'string') item.engineering_notes = body.engineering_notes;
						item.updated_at = new Date().toISOString();
						sendJson(res, 200, formatInit(item));
					});
					return;
				}
				if (req.method === 'DELETE') {
					project.roadmap = list.filter((i) => i.id !== initId);
					return res.writeHead(204).end();
				}
			}
			const msCreateMatch = /^roadmap\/initiatives\/([^/]+)\/milestones$/.exec(rest);
			if (msCreateMatch && req.method === 'POST') {
				const initId = decodeURIComponent(msCreateMatch[1]);
				const item = ensureRoadmap().find((i) => i.id === initId);
				if (!item) return sendJson(res, 404, { error: 'Initiative not found.' });
				readJsonBody(req, (body) => {
					const title = String(body.title || '').trim();
					if (!title) return sendJson(res, 400, { error: 'Milestone title is required.' });
					const nowIso = new Date().toISOString();
					const ms = {
						id: `ms-${Date.now()}`,
						initiative_id: initId,
						title,
						status: body.status || 'not_started',
						position: item.milestones.length,
						created_at: nowIso,
						updated_at: nowIso,
					};
					item.milestones.push(ms);
					sendJson(res, 201, ms);
				});
				return;
			}
			const msMatch = /^roadmap\/milestones\/([^/]+)$/.exec(rest);
			if (msMatch) {
				const msId = decodeURIComponent(msMatch[1]);
				const list = ensureRoadmap();
				let owner = null;
				let ms = null;
				for (const it of list) {
					const found = it.milestones.find((m) => m.id === msId);
					if (found) {
						owner = it;
						ms = found;
						break;
					}
				}
				if (!owner || !ms) return sendJson(res, 404, { error: 'Milestone not found.' });
				if (req.method === 'PATCH') {
					readJsonBody(req, (body) => {
						if (typeof body.title === 'string' && body.title.trim()) ms.title = body.title.trim();
						if (typeof body.status === 'string') ms.status = body.status;
						ms.updated_at = new Date().toISOString();
						sendJson(res, 200, ms);
					});
					return;
				}
				if (req.method === 'DELETE') {
					owner.milestones = owner.milestones.filter((m) => m.id !== msId);
					return res.writeHead(204).end();
				}
			}

			// ── Personalize ───────────────────────────────────────────────────────────────────
			const ensurePersonalize = () => {
				if (project.personalize) return project.personalize;
				project.personalize = {
					personal: { content: 'Keep explanations concise and use plain everyday language.', updated_at: '2026-12-19T08:00:00Z' },
					organization: { content: 'Use Kopi Kita Studio tone and Indonesian Rupiah (Rp) pricing.', updated_at: '2026-12-19T08:00:00Z' },
					app: { content: 'Prioritize fast mobile counter checkout and clear QRIS receipts.', updated_at: '2026-12-20T09:00:00Z' },
					max_chars: 10000,
					can_edit_personalize: true,
					plan_slug: 'pro',
					plan_name: 'Pro',
				};
				return project.personalize;
			};
			if (rest === 'personalize') {
				if (req.method === 'GET') return sendJson(res, 200, ensurePersonalize());
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const st = ensurePersonalize();
						const scope = String(body.scope || '');
						if (!['personal', 'organization', 'app'].includes(scope)) {
							return sendJson(res, 400, { error: 'Invalid scope.' });
						}
						st[scope] = { content: String(body.content || ''), updated_at: new Date().toISOString() };
						sendJson(res, 200, st);
					});
					return;
				}
			}

			// ── Memory Docs ───────────────────────────────────────────────────────────────────
			const ensureMemoryDocs = () => {
				if (project.memoryDocs) return project.memoryDocs;
				project.memoryDocs = [
					{
						id: 'mem-app-1',
						scope: 'app',
						filename: 'MEMORY.md',
						content: 'Always keep the content clear and minimal.\nDisplay prices in IDR with no decimals.\nHighlight daily signature drinks first.',
						updated_at: '2026-12-20T09:30:00Z',
						revisions: [
							{ id: 'rev-1', document_id: 'mem-app-1', content: 'Always keep the content clear and minimal.', created_at: '2026-12-18T11:00:00Z' },
						],
					},
					{
						id: 'mem-org-1',
						scope: 'organization',
						filename: 'MEMORY.md',
						content: 'Kopi Kita Studio builds neighborhood cafe web apps in Jakarta.\nDefault locale is Bahasa Indonesia with English fallback.',
						updated_at: '2026-12-19T14:00:00Z',
						revisions: [],
					},
				];
				return project.memoryDocs;
			};
			const formatDoc = (doc) => ({
				id: doc.id,
				scope: doc.scope,
				filename: doc.filename,
				content: doc.content,
				line_count: doc.content ? doc.content.split(/\r?\n/).length : 0,
				updated_at: doc.updated_at,
			});
			if (rest === 'memory/docs') {
				if (req.method === 'GET') {
					return sendJson(res, 200, { docs: ensureMemoryDocs().map(formatDoc), max_lines: 75 });
				}
				if (req.method === 'POST') {
					readJsonBody(req, (body) => {
						const docs = ensureMemoryDocs();
						const scope = body.scope === 'organization' ? 'organization' : 'app';
						let filename = String(body.filename || '').trim();
						if (!filename) return sendJson(res, 400, { error: 'Filename is required.' });
						if (!filename.toLowerCase().endsWith('.md')) filename = `${filename}.md`;
						const created = {
							id: `mem-${Date.now()}`,
							scope,
							filename,
							content: String(body.content || ''),
							updated_at: new Date().toISOString(),
							revisions: [],
						};
						docs.push(created);
						sendJson(res, 201, formatDoc(created));
					});
					return;
				}
			}
			const memDocMatch = /^memory\/docs\/([^/]+)$/.exec(rest);
			if (memDocMatch) {
				const docId = decodeURIComponent(memDocMatch[1]);
				const docs = ensureMemoryDocs();
				const doc = docs.find((d) => d.id === docId);
				if (!doc) return sendJson(res, 404, { error: 'Memory file not found.' });
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const next = String(body.content || '');
						if (next !== doc.content) {
							doc.revisions.unshift({
								id: `rev-${Date.now()}`,
								document_id: doc.id,
								content: doc.content,
								created_at: new Date().toISOString(),
							});
						}
						doc.content = next;
						doc.updated_at = new Date().toISOString();
						sendJson(res, 200, formatDoc(doc));
					});
					return;
				}
				if (req.method === 'DELETE') {
					if (doc.filename.toLowerCase() === 'memory.md') {
						return sendJson(res, 400, { error: 'MEMORY.md cannot be deleted.' });
					}
					project.memoryDocs = docs.filter((d) => d.id !== docId);
					return res.writeHead(204).end();
				}
			}
			const memHistMatch = /^memory\/docs\/([^/]+)\/history$/.exec(rest);
			if (memHistMatch && req.method === 'GET') {
				const doc = ensureMemoryDocs().find((d) => d.id === decodeURIComponent(memHistMatch[1]));
				if (!doc) return sendJson(res, 404, { error: 'Memory file not found.' });
				return sendJson(res, 200, {
					revisions: doc.revisions.map((r) => ({
						...r,
						line_count: r.content ? r.content.split(/\r?\n/).length : 0,
					})),
				});
			}
			const memRestoreMatch = /^memory\/docs\/([^/]+)\/restore\/([^/]+)$/.exec(rest);
			if (memRestoreMatch && req.method === 'POST') {
				const doc = ensureMemoryDocs().find((d) => d.id === decodeURIComponent(memRestoreMatch[1]));
				if (!doc) return sendJson(res, 404, { error: 'Memory file not found.' });
				const rev = doc.revisions.find((r) => r.id === decodeURIComponent(memRestoreMatch[2]));
				if (!rev) return sendJson(res, 404, { error: 'Revision not found.' });
				doc.revisions.unshift({
					id: `rev-${Date.now()}`,
					document_id: doc.id,
					content: doc.content,
					created_at: new Date().toISOString(),
				});
				doc.content = rev.content;
				doc.updated_at = new Date().toISOString();
				return sendJson(res, 200, formatDoc(doc));
			}

			// ── App Skills ────────────────────────────────────────────────────────────────────
			const ensureSkills = () => {
				if (project.skills) return project.skills;
				project.skills = [
					{
						id: 'skill-1',
						slug: 'qris-checkout-guard',
						name: 'QRIS Checkout Guard',
						description: 'Verify totals, tax, and receipt numbering on every checkout change.',
						target_agent: 'koda',
						instructions: 'Before finishing any checkout change, validate item totals, QRIS payload length, and printable receipt fields.',
						enabled: true,
						created_at: '2026-12-18T08:00:00Z',
						updated_at: '2026-12-19T12:00:00Z',
					},
					{
						id: 'skill-2',
						slug: 'cafe-copy-voice',
						name: 'Cafe Copy Voice',
						description: 'Keep buttons, headings, and empty states warm and concise.',
						target_agent: 'all',
						instructions: 'Write short everyday copy for busy cafe staff. Avoid jargon or technical error codes.',
						enabled: true,
						created_at: '2026-12-19T09:00:00Z',
						updated_at: '2026-12-19T09:00:00Z',
					},
				];
				return project.skills;
			};
			if (rest === 'skills') {
				if (req.method === 'GET') return sendJson(res, 200, { skills: ensureSkills() });
				if (req.method === 'POST') {
					readJsonBody(req, (body) => {
						const name = String(body.name || '').trim();
						if (!name) return sendJson(res, 400, { error: 'Skill name is required.' });
						const nowIso = new Date().toISOString();
						const created = {
							id: `skill-${Date.now()}`,
							slug: name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'skill',
							name,
							description: String(body.description || '').trim(),
							target_agent: body.target_agent || 'all',
							instructions: String(body.instructions || ''),
							enabled: body.enabled !== false,
							created_at: nowIso,
							updated_at: nowIso,
						};
						ensureSkills().unshift(created);
						sendJson(res, 201, created);
					});
					return;
				}
			}
			const skillMatch = /^skills\/([^/]+)$/.exec(rest);
			if (skillMatch) {
				const skillId = decodeURIComponent(skillMatch[1]);
				const list = ensureSkills();
				const item = list.find((s) => s.id === skillId);
				if (!item) return sendJson(res, 404, { error: 'Skill not found.' });
				if (req.method === 'PATCH') {
					readJsonBody(req, (body) => {
						if (typeof body.name === 'string' && body.name.trim()) item.name = body.name.trim();
						if (typeof body.description === 'string') item.description = body.description.trim();
						if (typeof body.target_agent === 'string') item.target_agent = body.target_agent;
						if (typeof body.instructions === 'string') item.instructions = body.instructions;
						if (typeof body.enabled === 'boolean') item.enabled = body.enabled;
						item.updated_at = new Date().toISOString();
						sendJson(res, 200, item);
					});
					return;
				}
				if (req.method === 'DELETE') {
					project.skills = list.filter((s) => s.id !== skillId);
					return res.writeHead(204).end();
				}
			}

			// ── General App Settings ──────────────────────────────────────────────────────────
			const ensureGeneralSettings = () => {
				if (project.generalSettings) return project.generalSettings;
				project.generalSettings = {
					id: project.id,
					name: project.name,
					slug: project.name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, ''),
					show_nomi_badge: true,
					can_hide_badge: false,
					analytics_mode: 'on',
					notification_prefs: {
						deploy_alerts: true,
						crew_questions: true,
						seo_audit_alerts: false,
					},
					plan_slug: 'free',
					plan_name: 'Free',
				};
				return project.generalSettings;
			};
			if (rest === 'settings') {
				if (req.method === 'GET') return sendJson(res, 200, ensureGeneralSettings());
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						const st = ensureGeneralSettings();
						if (typeof body.name === 'string' && body.name.trim()) {
							st.name = body.name.trim();
							project.name = st.name;
						}
						if (typeof body.slug === 'string' && body.slug.trim()) {
							st.slug = body.slug.trim().toLowerCase().replace(/[^a-z0-9-]+/g, '-');
						}
						if (typeof body.show_nomi_badge === 'boolean') st.show_nomi_badge = body.show_nomi_badge;
						if (['on', 'gdpr', 'off'].includes(body.analytics_mode)) st.analytics_mode = body.analytics_mode;
						if (body.notification_prefs && typeof body.notification_prefs === 'object') {
							st.notification_prefs = {
								deploy_alerts: Boolean(body.notification_prefs.deploy_alerts),
								crew_questions: Boolean(body.notification_prefs.crew_questions),
								seo_audit_alerts: Boolean(body.notification_prefs.seo_audit_alerts),
							};
						}
						sendJson(res, 200, st);
					});
					return;
				}
			}

			if (rest === 'showcase') {
				if (req.method === 'GET') return sendJson(res, 200, project.showcase);
				if (req.method === 'PUT') {
					readJsonBody(req, (body) => {
						project.showcase.showcase = Boolean(body.showcase);
						if ('blurb' in body) project.showcase.blurb = body.blurb ?? null;
						if ('remixable' in body) project.showcase.remixable = Boolean(body.remixable);
						if ('name' in body && body.name) project.showcase.name = String(body.name).trim();
						if ('subtitle' in body) project.showcase.subtitle = body.subtitle ?? null;
						if ('category' in body && body.category) project.showcase.category = String(body.category);
						if ('description' in body) project.showcase.description = body.description ?? null;
						sendJson(res, 200, project.showcase);
					});
					return;
				}
			}
			if (rest === 'showcase/screenshots' && req.method === 'POST') {
				const chunks = [];
				req.on('data', (c) => chunks.push(c));
				req.on('end', () => {
					const buf = Buffer.concat(chunks);
					const ct = String(req.headers['content-type'] || 'image/png').split(';')[0].trim();
					if (!Array.isArray(project.showcase.screenshots)) project.showcase.screenshots = [];
					if (project.showcase.screenshots.length >= 6) return sendJson(res, 400, { error: 'Maximum 6 screenshots.' });
					project.showcase.screenshots.push({
						id: `shot-${Date.now()}`,
						url: `data:${ct};base64,${buf.toString('base64')}`,
						alt: null,
					});
					sendJson(res, 201, project.showcase);
				});
				return;
			}
			const shotDel = /^showcase\/screenshots\/([^/]+)$/.exec(rest);
			if (shotDel && req.method === 'DELETE') {
				const shotId = decodeURIComponent(shotDel[1]);
				project.showcase.screenshots = (project.showcase.screenshots || []).filter((s) => s.id !== shotId);
				return sendJson(res, 200, project.showcase);
			}

			if (rest === 'sandbox' && req.method === 'GET') {
				if (req.headers.authorization === 'Bearer e2e-sandbox-token') {
					return sendJson(res, 200, { runtime: 'sandbox', available: true, state: 'starting', phase: 'waking', preview_url: null, error: '503 sprite_start_failed: no room', preview_ready: true });
				}
				if (req.headers.authorization === 'Bearer e2e-shared-sandbox-token') {
					return sendJson(res, 200, { runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: 'http://preview.localhost:4180/shared-app', error: null, preview_ready: true });
				}
				return sendJson(res, 200, { runtime: 'browser', available: true, state: 'idle', phase: 'idle', preview_url: null, error: null, preview_ready: true });
			}
			if (rest === 'sandbox/logs' && req.method === 'GET') {
				return sendJson(res, 200, { text: '[dev] ready on static preview\n[build] index.html compiled in 140ms\n', next_offset: 68 });
			}
			if (rest === 'runtime' && req.method === 'GET') {
				return sendJson(res, 200, { ok: true });
			}
			if ((rest === 'sandbox/start' || rest === 'sandbox/stop') && req.method === 'POST') {
				return sendJson(res, 200, { ok: true });
			}
			if (rest === 'presence' && req.method === 'GET') {
				return sendJson(res, 200, {
					me: 'u-1',
					people: [
						{ user_id: 'u-2', name: 'Sari Wulandari', avatar_url: null, view: 'preview', path: 'index.html' },
					],
				});
			}
		}
	}

	res.writeHead(404).end();
});

const wss = new WebSocketServer({ noServer: true });
server.on('upgrade', (request, socket, head) => {
	const urlPath = (request.url ?? '').split('?')[0];
	const authorized = ['Bearer e2e-token', 'Bearer e2e-sandbox-token', 'Bearer e2e-shared-sandbox-token'].includes(request.headers.authorization);
	if (urlPath === '/api/me/activity/ws' && authorized) {
		wss.handleUpgrade(request, socket, head, (ws) => ws.send(JSON.stringify({ kind: 'Hello' })));
		return;
	}
	if ((/^\/api\/sessions\/[^/]+\/ws$/.test(urlPath) || /^\/api\/projects\/[^/]+\/ws$/.test(urlPath)) && authorized) {
		wss.handleUpgrade(request, socket, head, (ws) => {
			ws.on('message', () => {});
		});
		return;
	}
	socket.end('HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n');
});

server.listen(port, '127.0.0.1', () => console.log(`stub API on http://127.0.0.1:${port}`));
