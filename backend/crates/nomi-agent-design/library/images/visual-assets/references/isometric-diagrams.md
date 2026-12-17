# Isometric Technical & System Cutaway Diagrams

Distilled from `wheresryan22/anatomy` (MIT) for creating crisp isometric product explainers, hardware/machine cutaways, and system architecture illustrations on `.pen` (`path` + `frame` vector layers) or HTML visual assets.

## 1. Projection & Geometry Discipline
- **Lock one projection across the whole drawing:** Use a clean `30°` isometric axis grid (`cos 30° ≈ 0.866`, `sin 30° = 0.5`) with vertical `z` strictly upright. Never mix 2D flat boxes or 1-point perspective into an isometric assembly.
- **Build from real 3D parts, not flat stickers:** Every enclosure, base plate, pipe, knob, dial, or card has real thickness (top face + visible side faces + subtle bevel/lip) so components read as engineered hardware rather than stacked diamonds.
- **Anchor every detail to an edge:** Ruler ticks, vent perforations, seam lines, and screw heads must sit squarely on a face edge or inset groove — never scatter floating marks on a bare plate.

## 2. Three-Tone Lighting & Line Hierarchy
- **One consistent directional light source:** Shade every solid with three deterministic tones derived from the same surface hue:
  - **Top face:** lightest tone (`+6%` to `+10%` lightness)
  - **Front-left face:** mid base tone
  - **Front-right face:** deepest shade (`-8%` to `-14%` lightness)
- **Two stroke weights only:** Crisp outer silhouette & primary seams (`1.5px` dark neutral ink); fine internal grooves, ticks, and cutaway hatch lines (`0.75-1px` muted ink at `35-55%` opacity).
- **Grounded cast halo:** Place the entire assembly over a single soft ground shadow/halo beneath its base plate or feet so the object sits firmly in space instead of floating.

## 3. Painter's-Order Layering & Clean Callouts
- **Draw strictly back-to-front, bottom-to-top:**
  1. Ground halo / ambient shadow
  2. Base feet & base slab (sorted back-to-front by isometric depth `x + y`)
  3. Rear enclosures, back walls, and far-side pipes
  4. Mid-plane core mechanism / cutaway interior (split coils or pipes wrapping around rods into back-half -> rod -> front-half so occlusion is exact)
  5. Foreground panels, knobs, dials, and surface seams
  6. Callout leader lines and crisp monospace/sans annotations
- **Clear callouts with zero crossings:** Route leader lines cleanly along isometric axes or horizontal/vertical elbows to an uncluttered margin; keep label copy short (`2-4` words + optional measurement/spec), `tabular-nums` for numbers, and verify zero text collisions with the illustration.

## 4. Anti-Patterns to Refuse
- Never tweak a single overlapping part by eye without checking its depth order against neighbors.
- Never place bright neon gradients over every face — keep material tones calm, architectural, and physically plausible, reserving **one** accent color for active flow, indicators, or the hero cutaway element.
- Never crowd more than `6-8` callouts onto one diagram; split dense systems into two focused views.
