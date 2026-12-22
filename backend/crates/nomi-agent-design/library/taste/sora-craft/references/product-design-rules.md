# Product Design Rules & SaaS Polish (Distilled for Sora)

Product-UI discipline distilled in our own words from `smmd999/product-design-rules` (adapted for OpenPencil `.pen`, Nomi Design Studio, and web app builds). Where these notes overlap with `sora-craft`, apply the stricter rule while preserving Nomi's `.pen` icon/tabular-number contracts.

## 1. Redesign & Core-Screen Focus
- **Design the core working screen first:** Show the screen where the user's real job happens, populated with realistic local data—never stop at a bare home or empty shell.
- **Stay focused on 1–2 primary moments:** Unless the brief asks for extra states or flows, invest craft into polishing the 1–2 most important screens rather than sprawling across redundant variations.
- **Keep brand essence intact:** On redesigns, solve the original's UX failures and remove redundant filler labels (e.g., `"Free, no cost"`), shifting accents only within the same hue family (green to lime or blue to sky is valid; purple to red or green to blue breaks brand continuity).

## 2. Text, Typography & Icons
- **Zero floating muted helper copy:** On non-data views, avoid orphaned muted helper sentences floating outside containers. Place guidance inside structured containers, tooltips, or progressive disclosure rows.
- **Deliberate typography:** Avoid `Instrument Serif` and bland stock defaults when sharper loaded pairings fit (`Plus Jakarta Sans`, `Switzer`, `Space Grotesk`, `Fraunces` when editorial serif is requested). Keep monospace strictly functional (code blocks, commit SHAs, tabular Rupiah/KPI metrics)—never decorative mono eyebrows or `001` section prefixes.
- **No AI sparkle clichés & clean attachment affordances:** Never reach for sparkle/magic-wand icons (`sparkle`, `sparkles`, `wand`) to signify AI features; use `+` (`plus`) rather than a paperclip icon for file/prompt attachments. Match filled vs. stroked icon weights deliberately to the product's tone.
- **No generic initials avatars:** Never ship flat 2-letter monogram circles (`NK`, `RP`, `JD`) for people or team lists; use real portraits (`_images/...`) or intentional geometric/dithered motifs.

## 3. Borders, Dividers, Shadows & Prompt Bars
- **No borders on minor controls:** Avoid 4-sided borders on small buttons, badges, reactions, and avatars; keep outlined card boxes restrained (`<= 8` per screen) and separate groups with whitespace or single-edge hairlines.
- **Whitespace over vertical dividers:** Separate adjacent horizontal options or metadata pairs with clean gaps rather than vertical divider rules.
- **Flat AI prompt & composer bars:** Keep chat/prompt composer containers flat with **zero drop shadow**, compact height (`<= 150px`), and a strictly concentric send button (`outer_radius = send_radius + gap`).
- **Restrained shadows & backgrounds:** Avoid heavy diffuse drop shadows (`blur > 12px` with high opacity) and never wash an empty canvas in decorative soft gradients just to fill space.

## 4. Navigation, Sibling Parity & Nested Panels
- **Directional sidebar states:** Active/selected/hover sidebar rows step **darker** than the sidebar surface in light mode, and **lighter** than the sidebar surface in dark mode.
- **Clean tabs & segmented controls:** Keep segmented controls, tabs, and sidebar nav labels free of noisy inline count badges unless counts are operationally required.
- **Uniform sibling surfaces & 2px/4px grid:** Side-by-side sibling controls share identical neutral surface fills, identical corner radii, and an even `2px`/`4px` spacing and padding rhythm.
- **Concentric nested panels (`<= 24px` gap):** When an inner panel floats inside an outer surface with a gap `<= 24px`, measure equal inset gaps on all 4 sides, match stroke width/color, and enforce `outer_radius = inner_radius + gap`.
- **Auto-layout everywhere & edge inspection:** Build screens with nested auto-layout (`horizontal`/`vertical`) instead of brittle manual `x`/`y` coordinates, and zoom into every edge and corner of the rendered PNG to fix clipped avatars, rows, or misaligned controls before presenting.
