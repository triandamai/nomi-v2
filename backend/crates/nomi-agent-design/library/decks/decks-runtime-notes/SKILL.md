---
name: decks-runtime-notes
description: "Exact technical contract for Nomi's _runtime/html-ppt/ deck runtime: required script and CSS paths, the 10 curated studio themes, nomi-bridge.css, speaker notes, and safe entry animations."
license: "MIT (adapted from lewislulu/html-ppt-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/lewislulu/html-ppt-skill)"
---
# Deck Runtime Notes (`_runtime/html-ppt/`)

Link these exact paths relative to `index.html`. Never copy or inline runtime source code, and never link files that are not listed here.

## Exact Runtime Files Served by Nomi
- `_runtime/html-ppt/base.css` (1920x1080 fixed canvas, `--deck-scale`, layout utilities, print rules)
- `_runtime/html-ppt/animations.css` (subtle slide entry transitions)
- `_runtime/html-ppt/runtime.js` (put last before `</body>`; powers keyboard navigation, presenter view `S`, overview `O`, notes `N`)
- `_runtime/html-ppt/nomi-bridge.css` (maps custom `--color-*` and `--font-*` `:root` variables into the deck runtime)

## The 10 Curated Studio Themes (`_runtime/html-ppt/themes/<slug>.css`)
Link **one** theme stylesheet with `id="theme-link"` (or use `nomi-bridge.css` for custom brand tokens):

| Slug | Mode | Best For |
|---|---|---|
| `swiss-grid` | Light | Precision strategy, agencies, architecture |
| `editorial-serif` | Light | Editorial brands, storytelling, hospitality |
| `minimal-white` | Light | Clean modern SaaS, product reviews |
| `obsidian-keynote` | Dark | Product launches, developer/AI keynotes |
| `warm-paper-craft` | Light | Craft brands, D2C, studios, culture |
| `hospitality-warm` | Light | Indonesian cafés, F&B, retail, franchise proposals |
| `fintech-slate` | Light | Investor pitch decks, QBRs, financial models |
| `bold-studio-poster` | Light | Campaign launches, creative direction |
| `sharp-mono` | Light | Architectural minimalism, high-contrast portfolios |
| `academic-paper` | Light | Research reports, training, technical proposals |

## Required HTML Contract
- Root wrapper: `<div class="deck">`, each page `<section class="slide" data-design-id="slide-1" data-title="...">`.
- Speaker notes: `<aside class="notes">...</aside>` inside each `<section class="slide">`.
- Safe entry animations via `data-anim="..."`: stick to restrained `fade-up`, `rise-in`, or `stagger-list`. Never use gimmicky animations (`glitch-in`, `neon-glow`, `confetti-burst`, `cube-rotate-3d`).
- Never reference external CDN chart or syntax-highlight scripts or unlisted canvas-FX bundles; draw clean HTML/SVG charts directly.

## Out of scope
Deck storytelling lives in `decks-storytelling`; slide layout craft lives in `decks-html-ppt`.
