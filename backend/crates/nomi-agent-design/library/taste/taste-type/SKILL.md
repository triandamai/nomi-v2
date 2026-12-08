---
name: taste-type
description: "Unified 2026 Nomi typography policy across apps, websites, decks, video, and assets: font pairings, coherent weights (400-700), 6-step scale, line lengths, and tabular numerals."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Taste Typography (Unified 2026 Policy)

This is the single typography policy for all Nomi modalities (`.pen`, decks, video, assets).

## MUST
1. **Pick one intentional pairing (max 2 families + optional mono):**
   - Modern SaaS / POS / Fintech: `Plus Jakarta Sans` or `Inter` (display + UI) + `IBM Plex Mono` (prices, KPIs, IDs).
   - Editorial / F&B / Hospitality / Brand: `Fraunces` or `Instrument Serif` (display headings) + `Plus Jakarta Sans` or `Instrument Sans` (body/UI) + `IBM Plex Mono` (prices/dates).
   - Technical / Studio / Keynote: `Space Grotesk` (display) + `Inter` or `Plus Jakarta Sans` (body) + `IBM Plex Mono` (metrics/code).
2. **Use a tight 6-step scale max** with strong contrast (`display / body >= 2.2x`):
   | Role | Desktop (`1440px`) | Mobile (`390px`) | Weight | Line Height | Tracking |
   |---|---:|---:|---:|---:|---:|
   | Display / Hero | `44-56px` | `32-38px` | `500-700` | `1.05-1.12` | `-0.03em` (`-1.2px`) |
   | Page / Section Title | `28-36px` | `24-28px` | `600-700` | `1.15-1.2` | `-0.02em` |
   | Card / Subheading | `18-20px` | `17-18px` | `600` | `1.3` | `-0.01em` |
   | Body | `15-16px` | `16px` min | `400` | `1.5-1.6` | `0` |
   | Secondary / Meta | `13-14px` | `13-14px` | `400-500` | `1.45` | `0` |
   | Eyebrow / Badge | `11-12px` | `11-12px` | `600` | `1.2` | `+0.06em` (`0.8px`) |
3. **Use weights `400`, `500`, `600`, and `700` cleanly.** Regular (`400`) for body, Medium (`500`) for labels/buttons, Semibold (`600`) for titles and emphasis, Bold (`700`) for high-impact display, KPIs, or mobile headers.
4. **Constrain line length to 45-75 characters** (`460-640px` max width on desktop paragraphs). Always set `"textGrowth": "fixed-width"` on multi-line `.pen` text.
5. **Format Indonesian prices and metrics in `IBM Plex Mono` or crisp tabular numerals** (`Rp 1.850.000`, `+14,2%`) so columns align cleanly.

## NEVER
- Never render body copy below `15px` on desktop or `16px` on mobile.
- Never mix three unrelated display/body fonts in one project.
- Never apply negative tracking to small labels or positive tracking to large headlines.
- Never use gradient-filled text or heavy drop shadows on body text.

## Out of scope
Slide-deck projection scale (`28-72px`) is covered in `decks-html-ppt`; short-video caption sizing is covered in `video-formats`.
