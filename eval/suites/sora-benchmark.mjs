/**
 * Executable Sora Visual Benchmark Pack (from docs/sora/visual-benchmark-pack.md).
 * Runs real Sora turns against a real LLM in an isolated Nomi instance, fetches
 * the saved preview artifacts, validates structural + zero-weed invariants, and
 * optionally grades outputs on the 5-Axis Visual Taste Rubric (/25).
 */

export const SORA_BENCHMARK_SCENARIOS = [
	// App / Web UI (kind: design)
	{
		id: 'APP-01',
		agent: 'design',
		kind: 'design',
		fast: true,
		indonesian: true,
		prompt:
			"Desainin aplikasi kasir (POS) untuk kedai kopi kami 'Kopi Teduh' di Bandung. Light mode bersih dan cepat dipakai barista: kategori menu (Kopi, Non-Kopi, Pastry), daftar item dengan foto & harga Rupiah, keranjang pesanan di kanan dengan pembayaran QRIS/Tunai, plus tampilan mobile untuk owner cek omzet harian.",
	},
	{
		id: 'APP-02',
		agent: 'design',
		kind: 'design',
		fast: true,
		indonesian: false,
		prompt:
			"Design a dark-mode observability & API billing dashboard for 'Layar', a Jakarta cloud infrastructure startup. Needs crisp neutral dark surfaces (no neon), real-time latency/error KPIs, request volume chart, recent deployments table, and empty/error states.",
	},
	{
		id: 'APP-03',
		agent: 'design',
		kind: 'design',
		fast: false,
		indonesian: true,
		prompt:
			"Bikinin website profil & pemesanan ruang untuk 'Senja Roastery' di Kemang, Jakarta Selatan. Mau nuansa warm editorial yang berkelas (bukan template generic), tampilkan signature beans, cerita roastery, lokasi & jam buka, dan reservasi cupping session.",
	},
	{
		id: 'APP-04',
		agent: 'design',
		kind: 'design',
		fast: false,
		indonesian: true,
		prompt:
			"Desainin aplikasi mobile (390px) untuk 'Patungan', app patungan tagihan & kas grup anak muda Indonesia. Layar Home saldo & grup aktif, layar detail split bill makan malam di Blok M dengan status sudah/belum bayar, dan layar kosong untuk grup baru.",
	},
	{
		id: 'APP-05',
		agent: 'design',
		kind: 'design',
		fast: false,
		indonesian: false,
		prompt:
			"Design a clean appointment booking web app for 'Klinik Gigi Rapi' in Surabaya. Service catalog with transparent Rupiah pricing, doctor selection with real availability slots, and booking confirmation state.",
	},
	{
		id: 'APP-06',
		agent: 'design',
		kind: 'design',
		fast: false,
		indonesian: true,
		prompt:
			"Desainin halaman produk (PDP) untuk brand tas kulit lokal Bandung 'Karya Kulit' — produk Weekender Bag Rp 1.850.000. Fokus ke fotografi produk, pemilihan warna, spesifikasi bahan, ulasan pembeli nyata, dan tombol beli yang tegas tanpa berantakan.",
	},

	// Presentations (kind: deck)
	{
		id: 'DECK-01',
		agent: 'design',
		kind: 'deck',
		fast: true,
		indonesian: true,
		prompt:
			"Buatin pitch deck 8 slide untuk seed fundraising 'KirimCepat', platform logistik cold-chain UMKM kuliner Indonesia. Target raise $1.5M. Sertakan problem, solusi, traksi (GMV Rp 4,2M/bulan, 380 merchant aktif), model bisnis, kompetitor, tim, dan penggunaan dana.",
	},
	{
		id: 'DECK-02',
		agent: 'design',
		kind: 'deck',
		fast: true,
		indonesian: true,
		prompt:
			"Bikinin presentasi proposal kemitraan 7 slide untuk 'Matcha Karsa', brand matcha bar modern di Jakarta. Nuansa hangat, editorial, estetik — tampilkan konsep brand, menu unggulan, paket investasi Rp 350jt, proyeksi BEP 14 bulan, dan langkah bergabung.",
	},
	{
		id: 'DECK-03',
		agent: 'design',
		kind: 'deck',
		fast: false,
		indonesian: false,
		prompt:
			"Create a crisp 7-slide Q3 2026 executive QBR deck for a B2B SaaS company ('NusaHR', 1,240 SME clients, Rp 1,8M MRR, 94% net retention). Emphasize clean KPI hierarchy, churn root-cause table, and Q4 roadmap.",
	},
	{
		id: 'DECK-04',
		agent: 'design',
		kind: 'deck',
		fast: false,
		indonesian: true,
		prompt:
			"Buatin keynote launch deck 6 slide bertema dark mode elegan untuk rilis 'Nomi 2.0' — AI app builder untuk kreator & UMKM Indonesia. Satu ide besar per slide, tipografi kuat, minim teks.",
	},

	// Video / Motion (kind: video)
	{
		id: 'VID-01',
		agent: 'design',
		kind: 'video',
		fast: true,
		indonesian: true,
		prompt:
			"Buatin video promo vertikal 9:16 (12 detik) untuk Instagram Reels peluncuran menu musiman 'Es Kopi Gula Aren Oat' Rp 34.000 dari Kopi Teduh. Hook cepat 2 detik pertama, teks aman dari UI Reels, transisi mulus, diakhiri promo grand opening di Jl. Braga Bandung.",
	},
	{
		id: 'VID-02',
		agent: 'design',
		kind: 'video',
		fast: false,
		indonesian: false,
		prompt:
			"Create a 15-second 16:9 product launch video for 'Layar Logs' — instant live log filtering for Indonesian engineering teams. Crisp dark UI reveal, bold kinetic typography beats, and clean CTA end card.",
	},
	{
		id: 'VID-03',
		agent: 'design',
		kind: 'video',
		fast: false,
		indonesian: true,
		prompt:
			"Buatin video iklan persegi 1:1 (10 detik) untuk promo gajian 'Karya Kulit' — diskon 20% dompet & cardholder kulit asli, 25-30 Jul 2026. Estetik hangat, bukan gaya diskon pasar murah.",
	},
	{
		id: 'VID-04',
		agent: 'design',
		kind: 'video',
		fast: false,
		indonesian: false,
		prompt:
			"Create a sleek 5-second kinetic typography brand intro sting for 'Atelier Nusa — Architectural Studio Jakarta'. Minimal monochrome motion with crisp easing.",
	},

	// Posters & Social Assets (kind: asset)
	{
		id: 'ASSET-01',
		agent: 'design',
		kind: 'asset',
		fast: true,
		indonesian: true,
		prompt:
			"Desainin 3 slide Instagram Carousel (4:5, 1080x1350) untuk 'Kopi Teduh' berjudul 'Kenapa Kopi Manual Brew Rasanya Lebih Bersih?'. Slide 1 cover editorial kuat dengan foto kopi, Slide 2 tiga faktor utama (gilingan, suhu 92°C, rasio 1:15), Slide 3 ajakan mampir ke kedai.",
	},
	{
		id: 'ASSET-02',
		agent: 'design',
		kind: 'asset',
		fast: false,
		indonesian: true,
		prompt:
			"Desainin poster acara 'Jakarta Design & Builders Night' — Sabtu, 26 Jul 2026, 18.30 WIB di M Bloc Space. Gaya Swiss editorial modern, hirarki tanggal/lokasi jelas, QR/link daftar rapi.",
	},
	{
		id: 'ASSET-03',
		agent: 'design',
		kind: 'asset',
		fast: false,
		indonesian: true,
		prompt:
			"Bikinin gambar hero produk 1:1 untuk marketplace Tokopedia: 'Biji Kopi Arabika Gayo Natural 250g — Rp 115.000' oleh Senja Roastery. Bersih, premium, foto produk menonjol, badge tasting notes rapi tanpa stiker diskon norak.",
	},
	{
		id: 'ASSET-04',
		agent: 'design',
		kind: 'asset',
		fast: false,
		indonesian: false,
		prompt:
			"Design a crisp 16:9 X/LinkedIn announcement card for Nomi: 'Export Your Full Repo Anytime — Zero Lock-In'. Dark neutral surface, clean UI preview graphic, sharp typography.",
	},
];

const ZERO_WEED_VIDEO = /\bgsap\b|npx\s+hyperframes|<template\b/i;
const PLACEHOLDER_SLOP = /lorem\s+ipsum|dolor\s+sit\s+amet|john\s+doe/i;

/**
 * Deterministic structural and anti-slop validation for Sora's saved preview artifact.
 */
export function validateSoraArtifact(scenario, { preview, content }) {
	const failures = [];
	if (!preview) {
		failures.push(`no ${scenario.kind} preview saved in Design Studio`);
		return failures;
	}
	if (!content || !content.trim()) {
		failures.push('saved preview entry file was empty');
		return failures;
	}
	if (PLACEHOLDER_SLOP.test(content)) {
		failures.push('artifact contains placeholder slop (lorem ipsum / John Doe)');
	}
	if (scenario.kind === 'design' || scenario.kind === 'asset') {
		try {
			const doc = JSON.parse(content);
			if (!Array.isArray(doc.children) || doc.children.length === 0) {
				failures.push('canvas.pen has no top-level children');
			}
		} catch {
			failures.push('canvas.pen is not valid JSON');
		}
	}
	if (scenario.kind === 'video') {
		if (ZERO_WEED_VIDEO.test(content)) {
			failures.push('video artifact violated Zero-Weed Floor (GSAP / npx hyperframes / <template)');
		}
		if (!/data-composition-id/i.test(content)) {
			failures.push('video index.html missing data-composition-id root');
		}
	}
	return failures;
}

/**
 * Optional 5-Axis Visual Taste Rubric LLM judge (/25) matching docs/sora/visual-benchmark-pack.md.
 */
export async function judgeSoraArtifact({ scenario, content, apiUrl, apiKey, model }) {
	const systemPrompt =
		'You are a strict design-system and visual-craft evaluator. Score the artifact from 1 to 5 on each of the 5 axes (Hierarchy & Restraint, Color & Surface Taste, Typography & Rhythm, Indonesian/Domain Authenticity, 2026 Modernity Anti-Slop). Return ONLY valid JSON: {"hierarchy":int,"color":int,"typography":int,"authenticity":int,"modernity":int,"total":int,"notes":"string"}.';
	const res = await fetch(`${apiUrl.replace(/\/+$/, '')}/chat/completions`, {
		method: 'POST',
		headers: { 'content-type': 'application/json', authorization: `Bearer ${apiKey}` },
		body: JSON.stringify({
			model,
			temperature: 0,
			response_format: { type: 'json_object' },
			messages: [
				{ role: 'system', content: systemPrompt },
				{
					role: 'user',
					content: `Prompt (${scenario.id}, kind=${scenario.kind}):\n${scenario.prompt}\n\nArtifact (truncated to 24000 chars):\n${content.slice(0, 24000)}`,
				},
			],
		}),
	});
	if (!res.ok) throw new Error(`Judge API failed (${res.status}): ${(await res.text()).slice(0, 200)}`);
	const data = await res.json();
	const raw = data?.choices?.[0]?.message?.content || '{}';
	const parsed = JSON.parse(raw);
	const total =
		typeof parsed.total === 'number'
			? parsed.total
			: ['hierarchy', 'color', 'typography', 'authenticity', 'modernity'].reduce((acc, k) => acc + Number(parsed[k] || 0), 0);
	return { ...parsed, total };
}
