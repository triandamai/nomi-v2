---
name: decks-html-ppt
description: "How Sora builds studio-grade HTML slide decks: clean <div class='deck'> structure, 1920x1080 projection scale, curated 10 themes, visual variety, real imagery, and speaker notes."
license: "MIT (adapted from lewislulu/html-ppt-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/lewislulu/html-ppt-skill)"
---
# HTML Slide Decks (Studio Craft)

Read alongside `decks-runtime-notes` and `decks-storytelling` before calling `save_preview` with `kind: "deck"`.

## MUST
1. **Write one self-contained `index.html`** containing `<div class="deck">` with one `<section class="slide" data-design-id="slide-N" data-title="...">` per slide.
2. **Link one of Nomi's 10 curated studio themes** under `_runtime/html-ppt/themes/<name>.css` (see `decks-runtime-notes`), or link `_runtime/html-ppt/nomi-bridge.css` after your own `--color-*` `:root` tokens.
3. **Design for 1920x1080 projection legibility:**
   - Hero / Cover title: `64-84px` (`font-weight: 600-700`, `line-height: 1.05`).
   - Slide title: `44-54px` (conclusion headline, not a generic label).
   - Big metric / KPI hero: `72-110px` (`IBM Plex Mono`).
   - Body / list copy: `26-30px` minimum (`line-height: 1.45`). Never ship tiny `14-18px` slide text.
   - Meta / caption / footnote: `18-20px` minimum.
4. **Use rich modern visual craft:** Nomi exports PDF and PPTX directly from rendered high-DPI slides, so use crisp `<img>` photography (`_images/...` via `generate_image`), dark gradient scrims over full-bleed photos, subtle elevation shadows, and clean CSS grids freely.
5. **Vary layouts across consecutive slides.** Never put two identical 3-card grids or two bullet-list slides back-to-back. Mix at least 4 distinct structures per deck: Full-Bleed Photo + Scrim Cover, Big Metric Hero, 2-Column Asymmetric Split, Structured Comparison Table, Timeline/Roadmap Strip, and Quote Breather.
6. **Keep every slide scannable:** target `<= 55 words` per slide (max 3-4 short bullets of `<= 12 words` each). Put the full spoken script inside `<aside class="notes">...</aside>` on every slide.

## NEVER
- Never use gradient-filled text (`.gradient-text`), neon glow, glassmorphism blobs, or retro themes.
- Never cram two unrelated topics onto one slide; split into two clean slides.
- Never hardcode pixel widths that overflow the 1920x1080 canvas.

## References (Read One Matching Your Deck Type)
- `pitch-deck` (Seed / Series A investor pitch structure + HTML exemplar)
- `brand-proposal` (Editorial brand, F&B, or agency proposal HTML exemplar)
- `product-keynote` (Dark obsidian product launch keynote HTML exemplar)

## Out of scope
Exact runtime paths, keyboard shortcuts, and the 10 approved theme slugs live in `decks-runtime-notes`.
