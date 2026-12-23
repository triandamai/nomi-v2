---
name: starter-systems
description: "Contrast-checked semantic $color-*, $space-*, $radius-*, and $font-* variable packs (light and dark) ready to paste into canvas.pen and map cleanly to shadcn-svelte."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Starter Token Systems

The names and the contrast between steps are what to keep; the colours and fonts come from the direction the person picked. Use these pre-verified variable maps in `canvas.pen` so every surface, text, border, and semantic state meets WCAG AA contrast in both light and dark modes and maps 1:1 to Koda's shadcn-svelte tokens.

## Canonical Variable Names (MUST Use)
- Colors: `color-background`, `color-foreground`, `color-card`, `color-muted`, `color-muted-foreground`, `color-border`, `color-primary`, `color-primary-foreground`, `color-destructive`, `color-success`, `color-warning`.
- Spacing: `space-1` (`4`), `space-2` (`8`), `space-3` (`12`), `space-4` (`16`), `space-6` (`24`), `space-8` (`32`), `space-12` (`48`).
- Radii: `radius-sm`, `radius-md`, `radius-lg`, `radius-xl`.
- Fonts: `font-heading`, `font-body`, `font-mono`.

## Pack 1: Crisp Neutral App / SaaS (Light + Dark)
```json
"themes": { "theme": ["light", "dark"] },
"variables": {
  "color-background": { "type": "color", "value": [{ "value": "#FFFFFF" }, { "value": "#09090B", "theme": { "theme": "dark" } }] },
  "color-foreground": { "type": "color", "value": [{ "value": "#09090B" }, { "value": "#FAFAFA", "theme": { "theme": "dark" } }] },
  "color-card": { "type": "color", "value": [{ "value": "#FFFFFF" }, { "value": "#141416", "theme": { "theme": "dark" } }] },
  "color-muted": { "type": "color", "value": [{ "value": "#F4F4F5" }, { "value": "#1C1C20", "theme": { "theme": "dark" } }] },
  "color-muted-foreground": { "type": "color", "value": [{ "value": "#52525B" }, { "value": "#A1A1AA", "theme": { "theme": "dark" } }] },
  "color-border": { "type": "color", "value": [{ "value": "#E4E4E7" }, { "value": "#27272A", "theme": { "theme": "dark" } }] },
  "color-primary": { "type": "color", "value": [{ "value": "#18181B" }, { "value": "#FAFAFA", "theme": { "theme": "dark" } }] },
  "color-primary-foreground": { "type": "color", "value": [{ "value": "#FFFFFF" }, { "value": "#09090B", "theme": { "theme": "dark" } }] },
  "color-destructive": { "type": "color", "value": [{ "value": "#DC2626" }, { "value": "#F87171", "theme": { "theme": "dark" } }] },
  "color-success": { "type": "color", "value": [{ "value": "#15803D" }, { "value": "#4ADE80", "theme": { "theme": "dark" } }] },
  "color-warning": { "type": "color", "value": [{ "value": "#B45309" }, { "value": "#FBBF24", "theme": { "theme": "dark" } }] },
  "font-heading": { "type": "string", "value": "Plus Jakarta Sans" },
  "font-body": { "type": "string", "value": "Plus Jakarta Sans" },
  "font-mono": { "type": "string", "value": "IBM Plex Mono" }
}
```

## Pack 2: Warm Editorial / F&B / Hospitality (Light + Dark)
| Token | Light | Dark |
|---|---|---|
| `color-background` | `#FAF7F2` | `#141210` |
| `color-foreground` | `#1C1612` | `#F6F2EC` |
| `color-card` | `#FFFFFF` | `#1E1A17` |
| `color-muted` | `#F2ECE2` | `#27221E` |
| `color-muted-foreground` | `#57483D` | `#B5A79B` |
| `color-border` | `#E5DCCF` | `#342D27` |
| `color-primary` | `#9E471E` | `#E07A47` |
| `color-primary-foreground` | `#FFFFFF` | `#141210` |
| `font-heading` / `font-body` | `Fraunces` / `Plus Jakarta Sans` | `Fraunces` / `Plus Jakarta Sans` |

## Pack 3: Soft Consumer Mobile / Fintech / Clinic (Light + Dark)
| Token | Light | Dark |
|---|---|---|
| `color-background` | `#F9FAFB` | `#0B0D10` |
| `color-foreground` | `#0F172A` | `#F8FAFC` |
| `color-card` | `#FFFFFF` | `#14181F` |
| `color-muted` | `#F1F5F9` | `#1E242E` |
| `color-muted-foreground` | `#475569` | `#94A3B8` |
| `color-border` | `#E2E8F0` | `#262E3B` |
| `color-primary` | `#0F766E` | `#2DD4BF` |
| `color-primary-foreground` | `#FFFFFF` | `#0B0D10` |

## MUST
- Always declare `"theme": { "theme": "light" }` or `"theme": { "theme": "dark" }` on every top-level frame when `themes` is defined.
- Swap only `color-primary` (and `color-primary-foreground` for >= 4.5:1 contrast) when customizing a pack for a user's brand color.

## Out of scope
Koda component and motion handoff mapping lives in `components-handoff`.
