---
name: product-showcase
audience: both
delivery: auto_when
description: "Framing, cropping, satellite composition and restraint for marketing product shots, bento feature tiles, slides and animated UI walkthroughs."
license: MIT
source: Nomi (adapted from benjitaylor/skills stageshow, MIT)
---

# Product Showcase

Use this when building a landing page hero mockup, bento feature tile, slide visual, or animated product demo—not for the working app itself. A product shot reads as a real, simplified product framed with intent rather than a tiny screenshot pasted inside a box.

## Framing and cropping
- Never float a whole shrunk window on a plate with even margins on all four sides. The hero window or phone should fill at least two-thirds of the stage and bleed 10-40% off one or more edges inside an `overflow: hidden` stage.
- Crop only filler. Every real label, the focal action, the payoff and any active overlay must stay completely inside the crop with a clean gutter. Only secondary lists, sidebars or trailing rows run off the bled edge. Never slice a button, badge, notification banner or shadow.
- Keep one uniform gutter across every unbled edge (e.g. `20-24px`); never stop 2-12px short of an edge.
- Compose one hero + at most 1-2 satellites (a receipt, phone, detail card or live chip). Satellites straddle the hero's edge about half-outside, covering chrome/sidebar/margin rather than core content. Two satellites must differ in kind and size (never two identical stacked cards).
- Start flat and frontal; reserve subtle tilt (`-6deg / +4deg / -2deg`) for paper-like stacks (receipts/tickets).
- Pick a framing layout to match the slot:
  - Hero beside copy: corner bleed (inset top-left ~10%, bled right & bottom, optional satellite straddling left/bottom).
  - Feature card or bento tile: pinned bottom bleed (centered, inset top & sides ~8-12%, bled bottom 15-35%), or opposite corners (copy bottom-left, UI panel hung off top-right).
  - Cross-device story: device pair (desktop inset top-left ~75-80% wide, phone straddling right edge at >=40% of visible width / >=220px).
  - Single focal control: close-up (window scaled 1.3-1.6x showing the focal row whole across).
  - Long page without harsh cut: fade crop (inset top & sides, bottom third dissolved via CSS `mask-image` over filler only, never a solid color overlay and never fading focal content).

## Faux-UI restraint
- Keep 3-7 real strings: put real words only on what the story is about (title, acted-on item, typed value, payoff). Render surrounding secondary chrome/rows as quiet varied-width placeholder bars (e.g. 60%, 45%, 70%, 52%)—never gray bars where the eye lands, and never a dense wall of fake data.
- Say the signal once instead of repeating badges across header, satellite and every row.
- Let one big number lead metrics; keep supporting figures quiet. Preserve signature domain visuals (product photos, avatars, chart curve) so it reads immediately as that product.
- Keep real UI text sizes (`11-15px`) and redraw for phone columns (`~358px`): crop closer or drop the satellite instead of scaling a wide hero down to unreadability.

## Demo story beats
- Keep walkthroughs to 3-5 clear beats + a held payoff (10-16s total). Every cursor move or state change has an obvious cause.
- Make frame 0 / the static poster frame already tell the story with the result visible—never caught mid-transition or blank.
- Animate relationships rather than abrupt swaps: rows shift smoothly when a new row inserts, numbers roll cleanly, and loops reset with a visible cause.
