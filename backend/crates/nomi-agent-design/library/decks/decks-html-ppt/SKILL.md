---
name: decks-html-ppt
description: "How an HTML slide deck works in Nomi: the runtime files under _runtime/html-ppt/, the slide markup, the 1920x1080 canvas, the themes that can be linked, and speaker notes."
license: "MIT (adapted from lewislulu/html-ppt-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/lewislulu/html-ppt-skill)"
---
# HTML Slide Decks (`_runtime/html-ppt/`)

Read this before calling `save_preview` with `kind: "deck"`. Link the runtime by these exact paths, relative to `index.html`; never copy or inline its source.

## Runtime files
- `_runtime/html-ppt/base.css` (`1920x1080` fixed canvas, `--deck-scale`, layout utilities, print rules)
- `_runtime/html-ppt/animations.css` (slide entry transitions)
- `_runtime/html-ppt/runtime.js` (last before `</body>`; keyboard navigation, presenter view `S`, overview `O`, notes `N`)
- `_runtime/html-ppt/nomi-bridge.css` (maps your own `--color-*` and `--font-*` `:root` variables into the runtime)

## Colours and fonts
Use your own `--color-*` and `--font-*` variables with `nomi-bridge.css`, or link one theme with `id="theme-link"` from `_runtime/html-ppt/themes/<slug>.css`. Light: `swiss-grid`, `editorial-serif`, `minimal-white`, `warm-paper-craft`, `hospitality-warm`, `fintech-slate`, `bold-studio-poster`, `sharp-mono`, `academic-paper`. Dark: `obsidian-keynote`. No other theme exists.

## Markup
- One self-contained `index.html` with `<div class="deck">` and one `<section class="slide" data-design-id="slide-N" data-title="...">` per slide.
- What the speaker says goes in `<aside class="notes">...</aside>` inside its slide.
- Every slide is exactly `1920x1080`: content that is larger is cut off, and nothing scrolls. Give a slide `height: 100%` to lay out against the full canvas.
- Pictures come from `_images/...`. No external scripts, stylesheets other than Google Fonts, or chart libraries: charts are SVG or HTML.
- `data-anim="fade-up"`, `"rise-in"` or `"stagger-list"` animates an element in when its slide opens.
