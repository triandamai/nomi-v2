---
name: product-design-rules
description: Product design discipline for polished SaaS, consumer apps, dashboards, AI workspaces, and redesigns — distilled from smmd999/product-design-rules principles and aligned with Nomi's design system and Sora craft.
---

# Product Design Rules (Nomi Repo Blend)

Use alongside `nomi-design-taste`, `design-system`, and `sora-craft` whenever designing, redesigning, or auditing digital product UI, dashboards, AI workspaces, or component flows.

> **Local full reference checkout:** When working locally on a machine with `~/.gemini/config/skills/product-design-rules` installed, inspect individual full-resolution visual references (`reference-library/product/NOTES.md`, `avoid/*.png`) one at a time at full size before designing; never shrink them into low-res montages.

## Core Principles

1. **Core working screen first & focused scope:** Always design the primary working screen populated with real, plausible domain content—not just an empty home shell. Keep redesigns focused on the 1–2 moments that matter most unless the user explicitly asks for additional screens.
2. **Preserve brand essence on redesigns:** Fix the original product's structural UX problems and strip redundant pre-redesign labels (e.g., `"Free, no cost"`), while keeping colour shifts strictly within the brand's existing hue family (never jumping purple to red or green to blue).
3. **Minimal floating helper text:** Keep non-data screens free of floating muted helper copy outside containers; progressively disclose explanations via tooltips, popovers, or expandable rows.
4. **Typography & icon discipline:** Pick expressive, project-licensed typefaces (`Plus Jakarta Sans`, `Switzer`, `Söhne`, `Inter Variable`—avoid `Instrument Serif` and decorative monospace outside real code or tabular financial/telemetry values). Never use sparkle/magic-wand clichés for AI controls; use `+` instead of paperclip icons for attachments, and match filled vs. stroked icon tone to the product's personality.
5. **No generic initials avatars:** Replace flat 2-letter monogram circles (`JD`, `NK`) with real portraits (`_images/...`) or intentional geometric/dithered identity motifs.
6. **Border, divider, shadow & prompt-bar restraint:**
   - Skip borders on minor UI controls (small buttons, badges, reactions, avatars) and keep outlined containers restrained (`<= 8` per screen).
   - Separate adjacent options with whitespace—never vertical divider bars.
   - Keep AI prompt/composer bars flat (no drop shadow, compact height `<= 150px`) with a strictly concentric send button (`composer_radius = send_radius + gap`).
   - Keep elevation shadows subtle (`blur <= 12px`, low alpha) and never use soft gradients purely to fill empty backgrounds.
7. **Navigation, sibling & grid precision:**
   - Sidebar hover/selected states step darker than the sidebar in light mode and lighter in dark mode.
   - Keep tabs, segmented controls, and nav items free of cluttered inline numeric count badges unless explicitly required.
   - Give side-by-side sibling controls one uniform neutral surface fill, concentric nested panel radii (`outer = inner + gap`, equal 4-side gap `<= 24px`, matching stroke), and an even `2px`/`4px` spacing grid.
8. **Auto-layout first & edge audit:** Keep every screen and component in nested auto-layout frames (avoid raw manual x/y placement) and inspect every rendered edge and corner at full resolution before presenting.
