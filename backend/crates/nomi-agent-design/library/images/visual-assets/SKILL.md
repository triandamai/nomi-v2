---
name: visual-assets
description: "How Sora designs high-craft marketing and social assets (kind: asset) on .pen: Instagram 4:5 carousels, event posters, Tokopedia/Shopee product hero cards, and social launch cards."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Visual Assets (Posters, Carousels & Social Cards)

Read alongside `pen-format`, `image-art-direction`, and `sora-critique` before `save_preview` with `kind: "asset"`.

## Standard Canvas Sizes
| Asset Type | Frame Size (`width x height`) | Safe Margin |
|---|---|---|
| Instagram Carousel / Feed Portrait | `1080 x 1350` (4:5) | `72px` |
| Event / Promo Poster | `1080 x 1440` (3:4) or `1240 x 1754` (A4) | `80px` |
| Tokopedia / Shopee Product Hero | `1080 x 1080` (1:1) | `64px` |
| X / LinkedIn Launch Card | `1600 x 900` (16:9) | `80px` |

## MUST
1. **Combine bespoke photography (`generate_image` -> `_images/...`) with crisp vector `.pen` typography.** Never ask the image model to bake text into the photo.
2. **Establish unmistakable 1-second visual hierarchy:**
   - Hero headline / product name: `64-96px` (`lineHeight: 1.04`, tight tracking).
   - Supporting detail / price: `28-40px` (`IBM Plex Mono` for Rupiah prices & dates).
   - Metadata / brand mark: `18-22px`.
3. **Use a dark linear gradient scrim (`#00000000` -> `#000000CC`)** whenever white text sits over photography.
4. **Keep marketplace & promo cards clean and premium:** max 1 concise badge (e.g. tasting notes or `250g · Arabika Gayo`), never starburst discount stickers or cluttered corner ribbons.
5. **Maintain visual continuity across carousel slides:** same ground/palette, same font pairing, consistent slide counter (`01 / 03`), and varied focal composition per slide.

## References (Read One Matching Your Asset Type)
- `ig-carousel` (3-slide 1080x1350 editorial IG carousel `.pen` exemplar)
- `event-poster` (1080x1440 Swiss editorial event poster `.pen` exemplar)
- `marketplace-hero` (1080x1080 premium Tokopedia/Shopee product hero `.pen` exemplar)
- `launch-card` (1600x900 dark SaaS announcement card `.pen` exemplar)
- `isometric-diagrams` (isometric technical cutaways, hardware/system explainers, 3-tone shading & painter's-order callout craft)

- **NEVER ship a bare photo slide with zero headline or CTA text:** Put full-bleed photos + dark linear scrims in the slide frame's `fill` array (`[{"type":"image","src":"_images/..."},{"type":"linear",...}]`) and overlay crisp display typography (cover hook on Slide 1; clear CTA, address/URL, and hours on the final slide).

## Out of scope
Web/app screens live in `sora-craft`, `pen-format`, and `templates-web`.
