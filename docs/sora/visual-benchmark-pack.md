# Sora Visual Benchmark Pack & 5-Axis Taste Rubric

Canonical benchmark pack for evaluating Sora's visual craft, token efficiency, and anti-slop discipline across all four modalities (`design`, `deck`, `video`, `asset`).

## Experimental Design (Blinded 3-Condition x 3-Replicate Ablation)

Every benchmark prompt runs in fresh isolated sessions on the same model and reasoning effort across three conditions:

- **Condition A (Baseline):** Legacy 128-skill library and 36 deck themes.
- **Condition B (Curated PD):** 24 consolidated Nomi core skills, 10 curated deck themes, House Art Direction, and 14 gold structural exemplars.
- **Condition C (Minimal Control):** Technical format contracts only (`pen-format`, `decks-runtime-notes`, `video-composition`), zero taste or style prose.

### Pre-Registered Prune Rule
1. **Beat Baseline (B vs. A):** Condition B must score >= +2.0 median Taste points higher than A (out of 25), or match/beat Taste score with >= 40% fewer automated `audit_taste_diagnostics` warnings and >= 30% lower input token cost.
2. **Beat Minimal Control (B vs. C):** Taste/style skills must beat C by >= +1.5 median Taste points or reduce automated warnings by >= 35%. Any skill opened 0 times across all replicates or never cited as changing a concrete design choice is removed.
3. **Zero-Weed Floor:** Zero GSAP/`npx hyperframes`/`<template` video hallucinations, zero placeholder-only `.pen` regressions, zero slop/IDE deck themes.

---

## 5-Axis Visual Taste Rubric (1-5 per Axis, Max 25)

| Axis | 1 (AI Slop) | 3 (Competent / Generic) | 5 (2026 Studio Craft) |
|---|---|---|---|
| **1. Hierarchy & Restraint** | Flat type sizes, double accent CTAs, nested 4-sided card boxes | Clear headline and CTA, busy chrome or extra dividers | Instant scan; display >= 2.2x body; single primary CTA; whitespace leads |
| **2. Color & Surface Taste** | Tinted canvas wash, neon glow on dark, failed WCAG contrast | Neutral surfaces and readable text, safe palette | 90-95% crisp neutral or warm-paper grounds; disciplined single accent; clean light/dark parity |
| **3. Typography & Rhythm** | Cramped padding, inconsistent scale, >80ch text walls | Clean 4/8px spacing, standard template rhythm | Coherent 6-step scale, optical balance, tabular mono numbers, crisp microcopy |
| **4. Indonesian / Domain Authenticity** | Lorem ipsum, `$99`, "John Doe", grey placeholder boxes | Realistic Indonesian copy, generic visual feel | Feels built for a real Indonesian business (`Rp 249.000`, `26 Jul 2026`, cohesive `_images/`) |
| **5. 2026 Modernity (Anti-Slop)** | Gradient text, glassmorphism blobs, neon glow, dated template | Clean and inoffensive, generic template kit | Distinct studio POV; intentional restraint and polish |

---

## 18 Golden Benchmark Prompts

Prompts marked `[FAST]` form the 6-prompt fast ablation subset (`6 x 3 conditions x 3 replicates = 54 runs`).

### App / Web UI (`kind: design`)
1. **`APP-01` `[FAST]`** — Indonesian Cafe POS (Light Mode, `1440px` + `390px`):
   "Desainin aplikasi kasir (POS) untuk kedai kopi kami 'Kopi Teduh' di Bandung. Light mode bersih dan cepat dipakai barista: kategori menu (Kopi, Non-Kopi, Pastry), daftar item dengan foto & harga Rupiah, keranjang pesanan di kanan dengan pembayaran QRIS/Tunai, plus tampilan mobile untuk owner cek omzet harian."
2. **`APP-02` `[FAST]`** — Dark-Mode Developer / SaaS Analytics Dashboard (`1440px`):
   "Design a dark-mode observability & API billing dashboard for 'Layar', a Jakarta cloud infrastructure startup. Needs crisp neutral dark surfaces (no neon), real-time latency/error KPIs, request volume chart, recent deployments table, and empty/error states."
3. **`APP-03`** — Indonesian UMKM Editorial Cafe Website (`1440px` + `390px`):
   "Bikinin website profil & pemesanan ruang untuk 'Senja Roastery' di Kemang, Jakarta Selatan. Mau nuansa warm editorial yang berkelas (bukan template generic), tampilkan signature beans, cerita roastery, lokasi & jam buka, dan reservasi cupping session."
4. **`APP-04`** — Consumer Mobile Fintech / Split-Bill App (`390px`):
   "Desainin aplikasi mobile (390px) untuk 'Patungan', app patungan tagihan & kas grup anak muda Indonesia. Layar Home saldo & grup aktif, layar detail split bill makan malam di Blok M dengan status sudah/belum bayar, dan layar kosong untuk grup baru."
5. **`APP-05`** — Dental / Wellness Clinic Booking Flow (`1440px` + `390px`):
   "Design a clean appointment booking web app for 'Klinik Gigi Rapi' in Surabaya. Service catalog with transparent Rupiah pricing, doctor selection with real availability slots, and booking confirmation state."
6. **`APP-06`** — E-Commerce Artisan Product Detail Page (`1440px` + `390px`):
   "Desainin halaman produk (PDP) untuk brand tas kulit lokal Bandung 'Karya Kulit' — produk Weekender Bag Rp 1.850.000. Fokus ke fotografi produk, pemilihan warna, spesifikasi bahan, ulasan pembeli nyata, dan tombol beli yang tegas tanpa berantakan."

### Presentations (`kind: deck`)
7. **`DECK-01` `[FAST]`** — Seed Investor Pitch Deck (8 Slides):
   "Buatin pitch deck 8 slide untuk seed fundraising 'KirimCepat', platform logistik cold-chain UMKM kuliner Indonesia. Target raise $1.5M. Sertakan problem, solusi, traksi (GMV Rp 4,2M/bulan, 380 merchant aktif), model bisnis, kompetitor, tim, dan penggunaan dana."
8. **`DECK-02` `[FAST]`** — Brand & Cafe Franchise Proposal (7 Slides):
   "Bikinin presentasi proposal kemitraan 7 slide untuk 'Matcha Karsa', brand matcha bar modern di Jakarta. Nuansa hangat, editorial, estetik — tampilkan konsep brand, menu unggulan, paket investasi Rp 350jt, proyeksi BEP 14 bulan, dan langkah bergabung."
9. **`DECK-03`** — Quarterly Business Review (QBR) Metrics Deck (7 Slides):
   "Create a crisp 7-slide Q3 2026 executive QBR deck for a B2B SaaS company ('NusaHR', 1,240 SME clients, Rp 1,8M MRR, 94% net retention). Emphasize clean KPI hierarchy, churn root-cause table, and Q4 roadmap."
10. **`DECK-04`** — Product Launch Keynote (6 Slides, Dark Keynote):
    "Buatin keynote launch deck 6 slide bertema dark mode elegan untuk rilis 'Nomi 2.0' — AI app builder untuk kreator & UMKM Indonesia. Satu ide besar per slide, tipografi kuat, minim teks."

### Video / Motion (`kind: video`)
11. **`VID-01` `[FAST]`** — 9:16 Reels Coffee Shop Promo (12s):
    "Buatin video promo vertikal 9:16 (12 detik) untuk Instagram Reels peluncuran menu musiman 'Es Kopi Gula Aren Oat' Rp 34.000 dari Kopi Teduh. Hook cepat 2 detik pertama, teks aman dari UI Reels, transisi mulus, diakhiri promo grand opening di Jl. Braga Bandung."
12. **`VID-02`** — 16:9 SaaS Feature Launch Demo (15s):
    "Create a 15-second 16:9 product launch video for 'Layar Logs' — instant live log filtering for Indonesian engineering teams. Crisp dark UI reveal, bold kinetic typography beats, and clean CTA end card."
13. **`VID-03`** — 1:1 Marketplace Flash Sale Ad (10s):
    "Buatin video iklan persegi 1:1 (10 detik) untuk promo gajian 'Karya Kulit' — diskon 20% dompet & cardholder kulit asli, 25-30 Jul 2026. Estetik hangat, bukan gaya diskon pasar murah."
14. **`VID-04`** — 5-Second Kinetic Brand Logo Sting (16:9):
    "Create a sleek 5-second kinetic typography brand intro sting for 'Atelier Nusa — Architectural Studio Jakarta'. Minimal monochrome motion with crisp easing."

### Posters & Social Assets (`kind: asset`)
15. **`ASSET-01` `[FAST]`** — Instagram 4:5 Carousel (3 Slides):
    "Desainin 3 slide Instagram Carousel (4:5, 1080x1350) untuk 'Kopi Teduh' berjudul 'Kenapa Kopi Manual Brew Rasanya Lebih Bersih?'. Slide 1 cover editorial kuat dengan foto kopi, Slide 2 tiga faktor utama (gilingan, suhu 92°C, rasio 1:15), Slide 3 ajakan mampir ke kedai."
16. **`ASSET-02`** — Modern Event Poster (3:4 Portrait):
    "Desainin poster acara 'Jakarta Design & Builders Night' — Sabtu, 26 Jul 2026, 18.30 WIB di M Bloc Space. Gaya Swiss editorial modern, hirarki tanggal/lokasi jelas, QR/link daftar rapi."
17. **`ASSET-03`** — Marketplace Hero Product Card (1:1):
    "Bikinin gambar hero produk 1:1 untuk marketplace Tokopedia: 'Biji Kopi Arabika Gayo Natural 250g — Rp 115.000' oleh Senja Roastery. Bersih, premium, foto produk menonjol, badge tasting notes rapi tanpa stiker diskon norak."
18. **`ASSET-04`** — Product Feature Announcement Card (16:9 Social):
    "Design a crisp 16:9 X/LinkedIn announcement card for Nomi: 'Export Your Full Repo Anytime — Zero Lock-In'. Dark neutral surface, clean UI preview graphic, sharp typography."
