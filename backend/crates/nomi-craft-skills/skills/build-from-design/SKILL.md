---
name: build-from-design
audience: koda
delivery: auto_when
description: "Translates an approved Sora design in your brief into faithful SvelteKit + Tailwind v4 code without drifting."
license: MIT
source: Nomi
---

# Build from Approved Design

When your brief includes an approved design from Sora (preview files, tokens, component map or design screenshots), the approved design decides how the app looks. Do not redesign it or replace its palette, typography or layout with your own defaults.

## 1. Extract the design contract first
Read the approved design tokens, typography, spacing, radii and layout structure from your brief before writing code:
- Map Sora's color tokens directly into `src/routes/layout.css` (`@theme` / CSS variables) so every component reads semantic tokens instead of scattering raw hex values across `.svelte` files.
- Load the exact heading and body Google Fonts named by the design (with clean system fallbacks).
- Preserve the exact layout hierarchy: header/sidebar/bottom-nav shell, card density, grid column counts and primary vs secondary button roles.

## 2. Map onto starter parts cleanly
- Reuse existing starter components in `src/lib/components/ui/` wherever they match the design's role (`Button`, `Card`, `Dialog`, `Sheet`, `Input`, `Badge`, `Table`), restyling via the shared tokens and component variants.
- For one-off sections or bespoke hero/counter layouts from the design, write clean inline Svelte + Tailwind v4 markup instead of inventing unnecessary reusable primitives.
- Wire every designed screen to the app's real state/database (or clearly marked placeholder rows when the user has not supplied their own data yet).

## 3. Keep runtime states consistent
- Implement every state the design shows, plus the runtime states needed for a real app (empty, loading, error and 390px mobile reflow) styled in the exact same token palette and surface language as the approved design.
- If a design choice breaks a hard usability gate (unreadable contrast `< 4.5:1`, overlapping text, sideways scroll at 390px, clipped price), fix the breakage while keeping the design's visual direction intact.

## 4. Verify visually before finishing
- Use `open_app_page` and build checks to inspect desktop and mobile screens against the approved design. Fix any mismatch in alignment, spacing, font loading, contrast or broken images before calling `build_ready` / `complete_task`.
