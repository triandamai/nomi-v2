---
name: slop-audit
description: "Unified pre-save and post-screenshot critique-and-subtract audit for Sora: catches AI slop, aligns with render.rs Taste diagnostics, and requires citing two concrete visual fixes."
license: "MIT (adapted from mengto/skills and Taste Skill for Nomi)"
source: "Nomi Design Library"
---
# Slop Audit & Visual Critique Pass

Run this right before `save_preview` and again immediately after `screenshot_preview`. Never ship a first draft blind.

## Automated Checks (Fix Every Diagnostic First)
`screenshot_preview` runs deterministic Taste checks. Fix every reported item before presenting:
1. **WCAG Contrast:** Darken muted text or add a linear photo scrim (`#00000000` -> `#000000B8`).
2. **Display-to-Body Ratio < 2.0x:** Push screen/hero title to `>= 2.2x` body size (`36-56px`).
3. **Nested Borders / Border Soup (> 45% stroked frames):** Strip outer card strokes; separate with whitespace, tonal ground shift (`$color-muted`), or `{"bottom": 1}` hairlines.
4. **Neon / Tinted Surface Wash:** Return grounds to true neutral (`#FFFFFF/#F4F4F5` or `#09090B/#141416`) or warm paper (`#FAF7F2`).
5. **Dark-Screen Light Leaks:** Replace any hardcoded `#FFFFFF` / light-tint hex with `$color-*` tokens.
6. **Grey Placeholder Boxes:** Replace flat grey photo boxes with bespoke `_images/...` from `generate_image`.

## Critique-and-Subtract Pass (MUST Do After `screenshot_preview`)
Inspect the rendered PNG with fresh eyes and name **2 concrete visual flaws** to subtract or tighten with `patch_preview`:
- Is there a second competing accent button or noisy badge cluster? Demote to neutral ghost/muted.
- Does any card repeat the section heading or carry > 2 lines of filler copy? Cut 40% of the words.
- Are mobile touch targets `< 44px` or margins `< 20px`? Expand them.
- Do prices, dates, or KPIs look misaligned? Switch to `IBM Plex Mono` and right-align table amounts.
- Did any text wrap awkwardly or clip against its container? Widen container or shorten label.

## Forced Attribution (When Presenting)
In your brief presentation note to the user, state the 1-2 specific flaws you caught and fixed during the critique pass.

## Out of scope
Does not invent new features or rewrite agreed scope from Rena's plan.
