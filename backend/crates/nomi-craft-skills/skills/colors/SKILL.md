---
name: colors
audience: both
delivery: always
description: "Neutral and accent ramps, semantic tokens, contrast thresholds, dark-mode elevation and primary emphasis."
license: MIT
source: Nomi
---

# Colors

Use color for hierarchy, state and recognition rather than decorating every card.

## Palette and semantic tokens
- Build from one neutral ramp (canvas, surface, subtle surface, border, muted text, primary text), one accent ramp, and only the semantic status colors the screen renders (success, warning, danger).
- Ground: page, surfaces, borders and text are untinted greys, never pure `#000000` or `#FFFFFF`. Light: page `#F4F4F4-#FAFAFA`, surface up to `#FDFDFD`, text `#1A1A1A`. Dark: page `#0E0E0E-#161616`, surface lighter, text `#EDEDED`. No cream, sand or green-grey ground, even if the subject or a reference has it, unless the person asks for it.
- Define raw values once, then reference semantic tokens everywhere (`--background`, `--surface`, `--border`, `--foreground`, `--muted-foreground`, `--primary`, `--primary-foreground`, `--destructive`). Never reuse a border token as text or a text token as a border.
- Prefer `oklch()` in Tailwind v4 (`layout.css`) for even lightness steps, or stay consistent with hex when matching Sora's `.pen` tokens.

## Emphasis, dark mode and restraint
- Fill only one primary action per view with the solid accent (`bg-primary text-primary-foreground`); keep peer buttons neutral, outlined or ghost.
- Give each hue one meaning across the app (hues within 15 degrees read as the same color). Never use danger/red for a decorative accent.
- Never let color alone carry status, active state or error; pair with text, an icon, weight or underline.
- On dark themes, communicate elevation through lighter surface steps rather than heavy black shadows.
- Skip generic AI color clichés (unrequested purple glow or sparkles on AI features) and never use soft background gradients to fill an empty canvas; lift focal cards with surface and shadow rather than a fake accent focus-ring halo.

## Contrast minimums
Measure every foreground against the actual surface directly behind it (card, badge, tinted banner, photo overlay):
- Body and muted text: `>= 4.5:1`.
- Large text (`>= 24px` regular or `>= 18.67px` bold): `>= 3:1`.
- UI boundaries (input borders, switches, checkboxes, focus rings, meaningful icons): `>= 3:1`.
- Text over photography: add a scrim or opaque pill backing so contrast holds over bright and dark image areas.
