---
name: components-handoff
description: "How Sora writes a crisp, build-ready handoff for Koda: mapping canvas.pen tokens and reusable components to SvelteKit/shadcn-svelte plus restrained motion timing."
license: "MIT (adapted from shadcn-svelte and Taste Skill)"
source: "Nomi Design Library"
---
# Components Handoff for Koda

Read alongside `starter-systems` before calling `create_handoff`. Keep the handoff concise: one tight line per token/component, leaving out what `canvas.pen` already shows plainly.

## MUST Include in `create_handoff`
1. **Token Map:** Exact `$color-*`, `$font-*`, `$radius-*` values for light and dark themes mapped to CSS custom properties in `app.css`.
2. **Screen Inventory:** Each page route (`/`, `/pos`, `/orders`), viewport targets (`1440px` desktop + `390px` mobile), and its corresponding top-level frame id in `canvas.pen`.
3. **Reusable Component Map:** Only the components that repeat (`button-primary` -> shadcn `Button`, `pos-cart` -> custom sticky rail) plus key interactive states (loading, empty, error, disabled).
4. **Asset Manifest:** Exact `_images/...` files generated in the preview so Koda copies them into `static/images/`.
5. **Motion Notes (Only Where Motion Helps Orientation):**
   - Micro-interactions (button press, tab switch, drawer open): `150-220ms`, `cubic-bezier(0.16, 1, 0.3, 1)`.
   - Modals / drawers / toasts: `200-260ms` enter, `150ms` exit.
   - Animate only compositor properties (`transform`, `opacity`); never animate `width`, `height`, or `top/left`.
   - Always honor `prefers-reduced-motion: reduce`.

## NEVER
- Never dump full HTML/CSS/Svelte code inside the handoff (Koda writes the app code).
- Never include unapproved draft screens or contradictory old palette hexes.

## Out of scope
Decks, videos, and standalone social assets never go to Koda and never need a handoff.
