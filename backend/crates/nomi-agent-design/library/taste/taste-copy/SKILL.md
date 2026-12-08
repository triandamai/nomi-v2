---
name: taste-copy
description: "Interface microcopy and content voice for Nomi designs in Bahasa Indonesia and English: verb-first CTAs, real local data, concise scanning, and zero AI clichés."
license: "MIT (adapted from Vercel Writing Guidelines & Taste Skill for Nomi)"
source: "Nomi Design Library"
---
# Taste Copy & Microcopy

## MUST
1. **Match the user's language naturally.** Write clear, everyday Bahasa Indonesia (`Bayar Rp 114.000`, `Simpan perubahan`, `Belum ada pesanan`) or sharp plain English, matching the prompt.
2. **Use verb-first, specific button labels.** Write `Bayar Rp 114.000`, `Buat jadwal`, or `Export PDF` instead of vague `Submit`, `Click here`, or `OK`.
3. **Keep copy short enough to scan in 2 seconds:**
   - Hero headline: `4-9 words`.
   - Subheadline: `1 sentence` (max 18 words).
   - Card description: `1-2 short lines`.
   - Empty state: `1 clear sentence + 1 action button`.
4. **Use grounded local Indonesian details:**
   - Currency: `Rp 28.000`, `Rp 1.850.000`, `Rp 4,2 M/bln`.
   - Dates & times: `26 Jul 2026`, `18.30 WIB`.
   - People & places: `Budi Santoso`, `Siti Rahma`, `Jl. Braga No. 42, Bandung`, `Kemang, Jakarta Selatan`.
5. **Make errors actionable.** State what failed and what to do next (`Pembayaran QRIS kedaluwarsa. Buat kode baru untuk lanjut.`).

## NEVER
- Never use `Lorem ipsum`, `Acme Corp`, `John Doe`, `$99.00` (for Indonesian businesses), or `Sample Item 1`.
- Never use AI marketing filler (`Revolusioner`, `Elevate your workflow`, `Seamless next-gen synergy`, `Unlock the power of`).
- Never repeat the heading verbatim inside the body line right below it.

## Out of scope
Deck storytelling arcs live in `decks-storytelling`; short-form video hook scripts live in `video-formats`.
