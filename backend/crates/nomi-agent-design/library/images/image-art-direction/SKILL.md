---
name: image-art-direction
description: "Nomi House Art Direction for generate_image: eight reusable photography and illustration recipes, strict anti-slop negative rules, and real _images/ integration across .pen, decks, and video."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Nomi House Art Direction (`generate_image`)

Read this before calling `generate_image`. Call `generate_image` with `prompt` (or `prompts`: up to 4 independent briefs in parallel), optional `aspect_ratio` (`16:9`, `4:3`, `1:1`, `9:16`, etc.), optional `format` (`"jpeg"` default for photography, `"png"` for crisp illustrations or flat fills), optional `image_size` (`"1K"` default for UI cards/thumbnails, `"2K"` for hero visuals or wide deck slides), and optional `source`/`sources` (up to 4 `_images/<file>` or attachment ids for iterative edits and style/character consistency). Generated pictures are saved under `_images/<file>` and rendered directly on `.pen` canvases (`{"type": "image", "src": "_images/<file>"}`), HTML decks (`<img src="_images/<file>">`), and HTML videos.

## Prompt Formula (MUST Follow)
Write concise, concrete 2-3 sentence art-direction briefs:
`[Subject + specific real-world details] + [Lighting & color temperature] + [Camera angle, lens & depth of field] + [Surface/palette matching the UI] + [Clean negative space for text if overlaid]`

## Eight Nomi House Art-Direction Recipes
Pick the recipe that fits the user's domain and match its palette to your UI ground:

1. **Natural Editorial Daylight (Cafés, Roasteries, Lifestyle):**
   - *Formula:* Soft directional morning window light, warm oak or travertine stone surface, shallow depth of field (50mm f/2), natural film grain, warm ivory and espresso tones, authentic candid styling.
2. **Studio Product on Neutral Stone (D2C, Bags, Cosmetics, Packaged Goods):**
   - *Formula:* Clean three-quarter product shot resting on matte warm limestone or brushed concrete plinth, crisp softbox key light with gentle natural shadow, uncluttered neutral `#F4EFE6` or `#F4F4F5` backdrop, sharp tactile material detail.
3. **Warm Indonesian F&B Overhead (Menus, Coffee, Bakery, Kuliner):**
   - *Formula:* 45-degree or flat-lay editorial food photography on ceramic matte plate or warm linen, condensation on iced coffee glass, natural sunlight shadows across table, rich authentic textures (gula aren swirl, flaky pastry), zero artificial gloss.
4. **Architectural Minimal Interior (Studios, Clinics, Real Estate, Workspaces):**
   - *Formula:* Wide architectural shot (24mm rectilinear, straight verticals), natural afternoon daylight across plaster walls, warm teak wood and concrete, calm uncluttered space, Kinfolk / Cereal magazine aesthetic.
5. **Tactile 3D Isometric Object (Fintech, SaaS, Logistics Spot Visuals):**
   - *Formula:* Single matte ceramic and brushed aluminum physical object floating softly on a solid neutral `#F8F9FA` or `#141416` backdrop, soft studio rim light, restrained single brand-accent detail, zero glowing neon.
6. **Editorial Risograph / Gouache Spot Illustration (Blogs, Empty States, Culture):**
   - *Formula:* Flat hand-printed risograph or matte gouache illustration with subtle paper grain, strictly 3 colors matching the UI palette, generous clean paper margin, crisp geometric composition.
7. **Clean Dark Hardware / Material Macro (Devtools, AI, Obsidian Keynotes):**
   - *Formula:* Moody macro photograph of dark anodized aluminum, matte obsidian glass, or subtle architectural shadow lines (`#09090B` to `#1C1C20`), restrained soft white edge highlight, zero sci-fi blue holograms.
8. **Documentary Local Lifestyle (UMKM Stories, Team, Community):**
   - *Formula:* Natural candid documentary portrait or workshop scene (35mm lens), genuine Indonesian small-business setting (barista pouring, leather artisan stitching), natural ambient light, authentic skin texture.

## NEVER (Strict Anti-Slop Rules)
- Never include buzzwords like `"8k hyperrealistic"`, `"masterpiece"`, `"trending on artstation"`, `"cyberpunk neon"`, `"glowing holographic"`, or `"futuristic sci-fi blue"`.
- Never ask `generate_image` to render small UI text, prices, or paragraphs inside the image; draw all typography crisply on `.pen` or HTML over clean negative space.
- Never ship grey placeholder boxes when 1-2 bespoke `_images/` elevate the design.

## Out of scope
Poster, carousel, and social card layout rules live in `visual-assets`.
