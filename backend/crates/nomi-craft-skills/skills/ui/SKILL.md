---
name: ui
audience: both
delivery: always
description: "Concentric border radius, optical alignment, shadows vs borders, image outlines, scroll containment and icon craft."
license: MIT
source: Nomi
---

# UI Surfaces & Icons

Exact surface, image and icon details that keep screens intentional and clean.

## Surfaces, radii and elevation
- Concentric radii: where a rounded child sits evenly inside a padded rounded parent (up to `24px` padding), set `outer radius = inner radius + padding` (e.g. `8px` control + `8px` padding -> `16px` card). Past `24px` padding or asymmetric insets, treat as separate layers.
- Reserve borders for panels, inputs, tables and selected states; skip unnecessary borders on minor UI elements (chips, badges, reactions, icon buttons, avatars). Keep prompt and search bars clean and flat—never add decorative strokes or heavy drop shadows (preserve accessible `:focus-visible` rings). Use subtle layered shadows + `1px` hairline rings for floating elevation (dropdowns, popovers, dialogs, sticky bars).
- Add `border: 1px solid transparent` on shadow-ringed surfaces so forced-colors modes still draw an edge.
- Keep overlapping or stacked cards, chips and badges opaque rather than translucent layers bleeding into each other.

## Images, marks and icons
- Give rectangular content photos (product cards, thumbnails, heroes) a `1px` pure-neutral inset outline (`outline-1 -outline-offset-1 outline-black/10 dark:outline-white/10`), never a tinted or accent outline. Skip transparent logos and cutouts.
- Use fixed `aspect-*` containers with `object-cover` so images never stretch or shift layout while loading.
- Use one icon set per app (`@lucide/svelte` in Koda; standard Lucide names in Sora). Never substitute emoji for UI icons, never invent a letter-in-a-colored-square fake logo (use the real mark or a clean text wordmark), and never use generic initials avatars (use real photos, clean geometric/dithered abstract motifs, or purposeful icons instead).
- Match icon stroke weight to neighbouring text (`1.5px` at weight 400, `1.75-2px` at 500-600), use `currentColor` (no hardcoded hex fills inside SVGs), and use filled style when tiny icons (`<= 14px`) look wiry.

## Optical alignment and pointer polish
- Trim `2px` of padding on the icon side of icon+label buttons; nudge asymmetric glyphs (like play triangles) slightly toward their visual point.
- Gate hover styles to `@media (hover: hover)` (automatic with Tailwind v4 `hover:`), and set `-webkit-tap-highlight-color: transparent` on custom pressable controls.
- Set `overscroll-behavior: contain` on scrollable dialogs, drawers, sheets and menus so scrolling never drags the page behind.
