---
name: video-motion-craft
description: "Motion design grammar for Nomi videos: storyboard beat sheets first, modern easing curves, slow-fast-settle pacing, kinetic typography, and three gold video archetypes."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Video Motion Craft

## MUST
1. **Plan a concise Beat Sheet mentally before writing HTML:**
   - **Beat 1 (0.0s - 2.0s) The Hook:** Immediate visual motion + crisp 3-5 word statement. Never start on a slow blank fade-in.
   - **Beat 2 (2.0s - 70%) Value / Visual Proof:** 2-3 tight scene cuts (each `2.5-4.0s`) combining bespoke `_images/` photography or clean UI mockups with bold kinetic type.
   - **Beat 3 (last 2.5-3.0s) Clean End Card CTA:** Brand name, price/offer, location/URL, held still long enough to read (`>= 2.2s`).
2. **Use studio easing curves:**
   - Primary entrance/settle: `cubic-bezier(0.16, 1, 0.3, 1)` (fast crisp exit from rest, silky landing).
   - Exit / cut-out: `cubic-bezier(0.7, 0, 0.84, 0)`.
   - Never use robotic `linear` easing for UI or typography entrances (only for continuous slow photo Ken Burns zoom `scale(1.0 -> 1.07)`).
3. **Animate compositor properties only:** `transform` (`translate3d`, `scale`) and `opacity` (plus `clip-path: inset(...)` for crisp typographic mask reveals).
4. **Limit words per scene to 4-8 words max** so viewers read every beat effortlessly without pausing.
5. **Use real `window.__nomiSeek(t_ms)` deterministic rendering** across every scene.

## References (Read One Matching Your Video Type)
- `reels-product-promo` (12s 9:16 vertical F&B/product promo with safe zones + `window.__nomiSeek`)
- `saas-ui-walkthrough` (15s 16:9 dark SaaS launch with UI reveal + kinetic type)
- `kinetic-brand-sting` (5s 16:9 monochrome architectural brand sting)

## Out of scope
Exact safe-zone pixel insets live in `video-formats`; runtime contract lives in `video-composition`.
