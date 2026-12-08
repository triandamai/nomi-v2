---
name: decks-storytelling
description: "Presentation narrative craft: one idea per slide, conclusion headlines, occasion-specific slide arcs, visual layout variety, and <= 55-word density caps."
license: "MIT (adapted from lewislulu/html-ppt-skill for Nomi)"
source: "Nomi Design Library"
---
# Deck Storytelling & Pacing

## MUST
1. **One idea per slide.** Write the slide headline as a **conclusion sentence** (`380 merchant aktif dengan 98,4% tepat waktu`), not a lazy topic label (`Traction`).
2. **Enforce strict word density:** target `30-55 words` per slide (never a paragraph wall). Move detail and phrasing into `<aside class="notes">`.
3. **Pick the arc matching the occasion:**
   - **Investor Pitch (8-10 slides):** Cover -> Problem -> Solution -> Product Proof -> Traction -> Business Model -> Market/Competition -> Team -> Ask & Milestones.
   - **Brand / Client Proposal (6-8 slides):** Cover -> Client Context -> Concept/Direction -> Scope & Deliverables -> Pricing/Investment -> Timeline -> Next Step.
   - **Executive QBR (6-8 slides):** Cover -> Headline Scorecard -> Wins -> Bottleneck/Churn Root Cause -> Deep Dive -> Next Quarter Plan.
   - **Product Launch Keynote (5-7 slides):** Stark Thesis -> Old World Friction -> Reveal -> 1-2 Proof Moments -> Live Availability CTA.
4. **Alternate visual rhythm:** follow every dense table or data slide with a breather (full-bleed photo, single big metric, or quote).

## NEVER
- Never put more than 4 bullet items on a single slide.
- Never write a "Thank You" closing slide with zero call to action; close with the decision, price, or contact step.

## Out of scope
HTML structure lives in `decks-html-ppt`; runtime files live in `decks-runtime-notes`.
