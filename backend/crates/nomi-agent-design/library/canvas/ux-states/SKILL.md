---
name: ux-states
description: "Mandatory UI states (empty, loading, error, populated, mobile), accessibility floor, and restrained data/chart design for apps and dashboards."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# UX States, Accessibility & Data Restraint

## MUST: Five Mandatory States
Every real app surface must account for all five states (show key states directly on dedicated frames or compact state strips when relevant):
1. **Populated:** Realistic density (6-10 rows, long Indonesian names like `Kopi Susu Gula Aren Oat (Large)` alongside short ones).
2. **Empty:** Clear 1-line explanation + single primary CTA to create the first item. Never leave a blank white void.
3. **Loading:** Clean structural skeleton bars matching final geometry (neutral `$color-muted`, zero rainbow shimmer).
4. **Error:** Plain-language cause + immediate recovery button (`Coba lagi` / `Buat kode baru`), never raw HTTP codes alone.
5. **Mobile (`390px`):** Single-column layout, >= `44px` tap targets, bottom-reachable primary CTA, no horizontal table overflow.

## MUST: Accessibility Floor
- Contrast: `>= 4.5:1` body text, `>= 3.0:1` large text and form borders/icons.
- Never convey status by color alone; always pair color with concise text (`Lunas`, `Gagal`, `Menunggu`).
- Form inputs always have visible labels above the field (never placeholder-only labels) and clear error hints below.

## SHOULD: Charts & KPI Tiles
- One big number (`IBM Plex Mono`, `32-40px`) + short uppercase label (`11px`) + semantic delta (`+14,2%`) per KPI tile.
- Max 2 data series per chart; neutral gridlines (`$color-border`), one accent series + one neutral comparison series.
- Never draw 3D charts, glowing neon area fills, or cluttered legends when direct inline labels fit.

## Out of scope
Visual art direction for hero photography lives in `image-art-direction`.
