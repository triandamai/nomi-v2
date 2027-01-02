---
name: typography
audience: both
delivery: always
description: "Type scale, line-height, tracking, tabular numbers, wrapping, truncation and mobile input sizing."
license: MIT
source: Nomi
---

# Typography

Set clear hierarchy with few typefaces, disciplined scale steps and clean numeric alignment.

## Fonts and scale
- Match font personality to the subject (at most 2 typefaces; never stock Inter, never Instrument Serif, never pair two near-identical sans-serifs):
  - Tools, SaaS, finance, payroll, POS, dashboards: 1 clean sans throughout such as Geist, Onest or IBM Plex Sans, headings included.
  - Craft, fashion, hospitality, editorial, food, luxury: one understated grotesque, or a calm serif for name and short headings with a quiet sans. Letters above about 100 px use a plain sans.
  - Choose from the style, then the subject: a tailor, a magazine and a clinic never share a font. Your first idea is in every other app.
  - A heading has one font, one colour and normal case: never italic, no coloured full stop or line. Letters never touch. Never a narrow serif with sharp strokes.
  - Wide, stretched or quirky display faces only when the person asks for a playful brand, on one heading.
  - Reserve monospace for real code, IDs and aligned technical values, not UI labels.
- Map headings strictly downward (`h1 > h2 > h3 >= body`). Never make a heading smaller than body text unless it is a deliberate uppercase overline.
- Keep weight `400` or heavier below `18px`; reserve weights `100-300` for `28px+` display headings.
- Apply `-webkit-font-smoothing: antialiased` once on the root, never per component.

## Line-height, tracking and measure
- Unitless `line-height`: from `48px` up `0.9-1.1`, smaller headings `1.2-1.3`, body `1.5-1.6`. A size class (`text-7xl`) brings its own line height and wins: write `leading-[0.9]` beside it.
- Tracking: `-0.01em` to `-0.02em` at `24px+`, never tighter than `-0.03em` or letters touch; `0` on body; `+0.04em` to `+0.06em` on small uppercase labels (`<= 13px`).
- Cap long-form prose at `60-75ch`. Keep UI text start-aligned; never justify UI paragraphs.

## Numbers, wrapping and mobile inputs
- Apply `font-variant-numeric: tabular-nums` (`tabular-nums`) to prices, totals, counters, timers, dates and numeric columns.
- Keep prices, currency (`Rp 1.250.000`) and short badges on one line (`whitespace-nowrap`); let product/item names wrap cleanly (`min-w-0`, never silently clipping names users choose by).
- Use `text-wrap: balance` on headings/subheads, `text-wrap: pretty` on paragraphs, and `overflow-wrap: break-word` where long URLs, emails or codes appear.
- Whenever text is truncated (`truncate` / `line-clamp-*`), provide a reachable path to the full value.
- Keep form inputs at least `16px` (`text-base sm:text-sm`) on mobile so iOS Safari never auto-zooms on focus.
- Prefer standard CSS properties (`font-weight`, `font-variant-numeric`) over raw OpenType tags, and store copy in natural case (apply uppercase via CSS only).
