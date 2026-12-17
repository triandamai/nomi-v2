---
name: decks-html-ppt
description: "Complete studio-grade HTML slide deck guide and _runtime/html-ppt/ contract: 1920x1080 full-height vertical slide fill, the 10 curated studio themes, nomi-bridge.css, visual variety, real imagery, and speaker notes."
license: "MIT (adapted from lewislulu/html-ppt-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/lewislulu/html-ppt-skill)"
---
# HTML Slide Decks (Studio Craft + `_runtime/html-ppt/` Contract)

Read alongside `decks-storytelling` before calling `save_preview` with `kind: "deck"`. Link Nomi's exact runtime paths relative to `index.html`; never copy or inline runtime source code.

## 1. Exact Runtime Files Served by Nomi
- `_runtime/html-ppt/base.css` (`1920x1080` fixed canvas, `--deck-scale`, layout utilities, print rules)
- `_runtime/html-ppt/animations.css` (subtle slide entry transitions)
- `_runtime/html-ppt/runtime.js` (put last before `</body>`; powers keyboard navigation, presenter view `S`, overview `O`, notes `N`)
- `_runtime/html-ppt/nomi-bridge.css` (maps custom `--color-*` and `--font-*` `:root` variables into the deck runtime)

## 2. The 10 Curated Studio Themes (`_runtime/html-ppt/themes/<slug>.css`)
Link **one** theme stylesheet with `id="theme-link"` (or use `nomi-bridge.css` after your own `--color-*` `:root` tokens):

| Slug | Mode | Best For |
|---|---|---|
| `swiss-grid` | Light | Precision strategy, agencies, architecture |
| `editorial-serif` | Light | Editorial brands, storytelling, hospitality |
| `minimal-white` | Light | Clean modern SaaS, product reviews |
| `obsidian-keynote` | Dark | Product launches, developer/AI keynotes |
| `warm-paper-craft` | Light | Craft brands, D2C, studios, culture |
| `hospitality-warm` | Light | Indonesian cafes, F&B, retail, franchise proposals |
| `fintech-slate` | Light | Investor pitch decks, QBRs, financial models |
| `bold-studio-poster` | Light | Campaign launches, creative direction |
| `sharp-mono` | Light | Architectural minimalism, high-contrast portfolios |
| `academic-paper` | Light | Research reports, training, technical proposals |

## 3. Studio Craft & Full-Height Slide Fill (MUST)
1. **Write one self-contained `index.html`** containing `<div class="deck">` with one `<section class="slide" data-design-id="slide-N" data-title="...">` per slide and `<aside class="notes">...</aside>` inside every slide.
2. **Fill the full `1920x1080` slide height intentionally (ZERO bottom voids):**
   - Give every `<section class="slide">` an explicit full-height layout (`height: 100%; display: flex; flex-direction: column; justify-content: space-between;` or full-height CSS Grid `grid-template-rows: auto 1fr auto`).
   - Anchor every slide with a clear top headline, a generously proportioned central visual/chart/split stage (`flex: 1`), and a subtle bottom footer rule so content never clusters in the top 40% leaving a dead empty lower half.
3. **Design for `1920x1080` projection legibility:**
   - Hero / Cover title: `64-84px` (`font-weight: 600-700`, `line-height: 1.05`).
   - Slide title: `44-54px` (conclusion headline, not a generic label).
   - Big metric / KPI hero: `72-110px` (`IBM Plex Mono`, `tabular-nums`).
   - Body / list copy: `26-30px` minimum (`line-height: 1.45`). Never ship tiny `14-18px` slide text.
   - Meta / caption / footnote: `18-20px` minimum with full WCAG AA contrast.
4. **Use rich modern visual craft:** Use crisp `<img>` photography (`_images/...` via `generate_image`), dark gradient scrims over full-bleed photos, clean SVG/HTML charts, and subtle elevation shadows freely.
5. **Vary layouts across consecutive slides:** Mix at least 4 distinct structures per deck: Full-Bleed Photo + Scrim Cover, Big Metric Hero, 2-Column Asymmetric Split, Structured Comparison Table, Timeline/Roadmap Strip, and Quote Breather.
6. **Keep every slide scannable:** target `<= 55 words` per slide (max 3-4 short bullets of `<= 12 words` each). Put the full spoken script inside `<aside class="notes">...</aside>`.
7. **Safe entry animations via `data-anim="..."`:** stick to restrained `fade-up`, `rise-in`, or `stagger-list`. Never use gimmicky animations (`glitch-in`, `neon-glow`, `confetti-burst`, `cube-rotate-3d`).

## NEVER
- Never use gradient-filled text (`.gradient-text`), neon glow, glassmorphism blobs, external CDN chart scripts, or retired themes outside the 10 slugs above.
- Never let a slide collapse into a cramped top strip with 50%+ empty void underneath.
- Never hardcode pixel widths that overflow the `1920x1080` canvas.

## References (Read One Matching Your Deck Type)
- `pitch-deck` (Seed / Series A investor pitch structure + HTML exemplar)
- `brand-proposal` (Editorial brand, F&B, or agency proposal HTML exemplar)
- `product-keynote` (Dark obsidian product launch keynote HTML exemplar)
