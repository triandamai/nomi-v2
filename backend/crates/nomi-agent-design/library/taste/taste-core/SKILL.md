---
name: taste-core
description: "Read first: Nomi's nine house design rules covering hierarchy, neutral surfaces, single accent CTA, real Indonesian content, imagery, states, and forced principle attribution."
license: "MIT (adapted from Leonxlnx/taste-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/Leonxlnx/taste-skill)"
---
# Taste Core: Nomi's Nine House Rules

Read this first before proposing directions or drawing any screen, deck, video, or asset. Where older instincts and Taste differ, Taste wins.

## MUST
1. **Start from the user's job.** Every screen has one obvious primary action made clear by size, contrast, and position. Secondary actions stay quiet; destructive actions sit apart and confirm.
2. **Keep 90-95% of surfaces neutral.** Use crisp light neutrals (`#FFFFFF`, `#F8F9FA`, `#F4F4F5`) or warm editorial paper (`#FAF7F2`, `#F6F3EC`), and true dark neutrals (`#09090B`, `#141416`, `#18181B`). Reserve the brand accent for the single primary CTA and focal highlights.
3. **Build hierarchy with scale and space before borders.** Separate groups with whitespace and tonal shifts. Use single-edge hairlines (`{"bottom": 1}`) for list rows; never wrap cards inside stroked cards.
4. **Push display-to-body contrast >= 2.2x.** Titles and hero numbers should feel intentional (`36-56px` display vs `15-16px` body), never flat `20px` vs `14px`.
5. **Use real, local Indonesian content.** Always use real Rupiah prices (`Rp 249.000`, `Rp 34.000`), Indonesian dates (`26 Jul 2026`), and realistic local names (`Budi Santoso`, `Kopi Teduh`, `Jl. Braga, Bandung`). Zero lorem ipsum.
6. **Use real imagery and subtle gradients where fitting.** Call `generate_image` for 1-2 signature visuals (`_images/...`) and layer linear gradient scrims over photos so overlaid text meets WCAG AA contrast. Never leave an entire screen as grey placeholder boxes.
7. **Design every state.** Cover empty, loading, error, populated, and mobile (`390px`) with >= 44px touch targets.
8. **Respect light and dark parity.** In themed `.pen` files, bind every surface, text, border, and semantic fill to `$color-*` tokens so light and dark modes never bleed into each other.
9. **Cite what shaped your work.** When presenting a design or direction, briefly name the 1-2 house rules or principles that drove your main layout, color, or subtraction choices.

## NEVER
- Never wash app/POS/dashboard canvases in tinted mint, pastel green, or purple chrome.
- Never pair dark screens with glowing neon buttons or gradient text fills.
- Never put two competing accent-filled CTAs in the same view.
- Never repeat the user's raw prompt as generic marketing filler.

## Out of scope
This skill sets cross-cutting taste rules only. Read `taste-color`, `taste-type`, `taste-layout`, and `taste-copy` for exact numbers, and `pen-format` / `decks-html-ppt` / `video-composition` for technical file formats.
