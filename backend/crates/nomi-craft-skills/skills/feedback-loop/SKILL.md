---
name: feedback-loop
audience: both
delivery: auto_when
description: "Four-step post-design feedback mental model: decode critique to root cause, classify change scope, lock praised elements via DESIGN-FEEDBACK.md, and verify visually."
license: MIT
source: Nomi
---

# Post-Design Feedback Mental Model

When a user critiques an existing design or build, improve it systematically without guessing randomly or breaking parts they already like.

## 1. Decode intent to root visual cause
Translate plain human critique into the underlying craft defect before editing:
- "looks like AI / template / slop": strip clichés, flatten nested boxes, ground copy/media in the real subject, and sharpen typographic voice—never add gradients, glassmorphism, or sparkles.
- "too busy / cramped / cluttered": cut secondary chrome and floating helper text, widen whitespace, and enforce one focal element plus one solid CTA per viewport—never shrink body text below readable scale.
- "font doesn't fit / too stiff / too playful": re-match subject to typeface personality (one calm sans for tools/SaaS, restrained serif + quiet sans for craft/ceremony, expressive display only for playful brands)—never cycle random fonts.
- "not premium / not calm / not local enough": refine material ground, spacing generosity, photo lighting, and copy authenticity.
- "part X is clipped / weird / colliding": fix structure, wrapping, or contrast at the root on the exact broken viewport—never hide data with `truncate` or `overflow-hidden`.
- Ask one focused question only when two opposite directions are equally plausible; otherwise diagnose, decide, and state what changed.

## 2. Classify change scope before editing
Pick one level and stay disciplined to it:
- **Surgical** (single element: contrast, alignment, weight, pill wrap, copy): edit only that element; keep everything else untouched.
- **Sectional** (one section feels flat, cramped, or broken on mobile): redesign that section's structure while keeping locked palette, fonts, and sibling sections intact.
- **Pivot** ("still slop overall", "change the theme", "make the whole page calmer"): update `DESIGN-SYSTEM.md` (and `TASTE-ANALYSIS.md` when needed) first, then update every surface coherently so the page never mixes half-old and half-new styles.

## 3. Lock praised parts and log verbatim critique
Before applying edits, call `save_design_feedback` to update `DESIGN-FEEDBACK.md` for this session:
- Record every praised or approved element under `LOCKED` so neither Sora nor Koda ever regresses it.
- Log the user's exact critique verbatim alongside your root diagnosis, scope (`surgical`, `sectional`, or `pivot`), concrete fix, and status (`open` or `resolved`).

## 4. Verify with eyes before replying
- Inspect the updated desktop (`1440x900`) and mobile (`390x844`) renders and let the blind Design Critic confirm both the fix and every `LOCKED` item.
- Report concisely what root cause changed, what stayed locked, and ask if it hits the mark.
