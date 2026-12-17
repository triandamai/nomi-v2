# Taste Card: Alabaster Light Grotesk
- **Archetype:** light-editorial | **Mode:** light | **Density:** airy| **Vibe:** quiet, analytical, paper-warm, precision-light
- **Best For:** Research & analytics SaaS, B2B product platforms, editorial landing pages, knowledge tools, pitch decks

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f4f3ef;          /* oklch(0.967 0.005 95.1) warm alabaster canvas */
  --taste-surface: #ffffff;         /* pure white header, modular cards & pill fills */
  --taste-ink: #1c1c1c;             /* oklch(0.226 0 0) primary display ink & CTA fill */
  --taste-ink-soft: #706f6b;        /* oklch(0.542 0.005 91.5) subheads & 1px borders */
  --taste-line: #d6d4cd;            /* subtle warm hairline dividers */
  --taste-mint: #bcece0;            /* oklch(0.9 0.071 173.6) quiet data-tint fill */
  --taste-accent: #e2f56b;          /* oklch(0.925 0.161 118.9) micro utility beacon */
  --taste-sans: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
  --taste-radius: 8px;              /* primary button & inner control radius */
  --taste-radius-card: 12px;        /* flat white container cards */
  --taste-radius-pill: 9999px;      /* secondary outlined CTA & filter pills */
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. **Light-weight monumental display:** Set hero headlines in weight `300` at `90–130px` (`line-height: 1.00–1.05`), tightly tracked `-0.07em` to `-0.09em`, sentence case—never `700` bold.
2. **Warm stone canvas hierarchy:** Keep `~52%` of visual area on `#f4f3ef` warm alabaster ground and `~34%` on flat `#ffffff` surfaces, reserving `#1c1c1c` charcoal for ink/CTAs (`~6%`) and mint/lime accents under `4%`.
3. **Asymmetric CTA pairing:** Place a full-pill (`9999px`) white outlined secondary button (`1px solid #706f6b`) directly beside an `8px`-radius solid `#1c1c1c` primary button—this silhouette contrast is the signature affordance.
4. **Tracked uppercase micro-anchors:** Set navigation links, eyebrows, and metadata at `12–14px/1.05`, weight `400`, `uppercase`, `+0.03em` tracking to counterpoint the airy `300`-weight display copy.
5. **Measured, understated motion:** Use `150ms cubic-bezier(0.4,0,0.2,1)` for color/border transitions, `500ms` for surface transforms, `40px` vertical `fade-in-up` section reveals, and `60s linear infinite` horizontal tickers.

## Typography & Open-License Swaps
- **Primary Family:** `Inter` (`300` Light for all display, section headings, pull quotes, and lead paragraphs; `400` Regular for UI body, buttons, and uppercase micro-labels).
- **License Swap:** Proprietary light neo-grotesk → **Inter** (`wght@300;400;500`). Rely on scale jump (`12px` → `28px` → `58px` → `130px`) and negative tracking rather than weight contrast.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. Stack a `40px` pure-black (`#000000`) announcement bar above an `80px` pure-white (`#ffffff`) header (`box-shadow: 0 4px 30px rgba(0,0,0,0.04)`) with uppercase tracked nav links and the paired pill + 8px-rect CTA duo.
2. Open into a generous `#f4f3ef` alabaster hero (`padding: 56px+`) with a left-aligned `300`-weight tightly tracked headline, `#706f6b` light subhead (`22px`), and the same asymmetric pill/ink CTA pair.
3. Anchor the lower fold with flat `#ffffff` `12px`-radius product preview cards featuring micro dot-grid backgrounds, `#bcece0` mint verification badges, and a solitary `#e2f56b` circular assistant beacon in the corner.

## Avoid
- Heavy `700/800` display headlines or thick font strokes
- Soft drop shadows on content cards (use flat white + `1px` warm borders instead)
- Saturated full-bleed color gradients or dark-mode glassmorphism
- Making primary and secondary buttons share identical pill or rectangle radii
