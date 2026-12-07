---
name: taste-color
description: "Color architecture for Nomi designs: three neutral grounds, one disciplined brand accent, semantic status roles, WCAG AA contrast floors, and light/dark token parity."
license: "MIT (adapted from Leonxlnx/taste-skill for Nomi)"
source: "Nomi Design Library (adapted from github.com/Leonxlnx/taste-skill)"
---
# Taste Color

## MUST
1. **Use a 3-tier neutral ladder** covering 90-95% of visible pixels:
   - Light neutral: canvas `#FFFFFF`, subtle `#F8F9FA`, muted `#F4F4F5`, border `#E4E4E7`, ink `#09090B`, muted ink `#52525B`.
   - Warm editorial light: canvas `#FAF7F2`, subtle `#F3EDE3`, card `#FFFFFF`, border `#E6DDD0`, ink `#1C1612`, muted ink `#57483D`.
   - True dark neutral: canvas `#09090B`, surface `#141416`, elevated `#1C1C20`, border `#FFFFFF1A`, ink `#FAFAFA`, muted ink `#A1A1AA`.
2. **Use one brand accent only.** Keep accent fill under ~8% of screen area (primary CTA, active indicator, or key brand moment). Use neutral ink contrast (`$color-foreground` on `$color-background`) for active tabs and filter pills instead of flooding them with brand color.
3. **Meet WCAG AA contrast on every element:**
   - Body text (< 18px): `>= 4.5:1`.
   - Large text (>= 24px or 19px bold) and UI controls: `>= 3.0:1`.
   - Text over photography: always add a dark bottom/side linear scrim (`rgba(0,0,0,0)` to `rgba(0,0,0,0.72)`).
4. **Keep semantic colors distinct from brand accent:**
   - Success: `#15803D` (light) / `#4ADE80` (dark)
   - Warning: `#B45309` (light) / `#FBBF24` (dark)
   - Destructive: `#DC2626` (light) / `#F87171` (dark)
5. **Bind every color in themed `.pen` files to `$color-*` variables.** Never hardcode `#FFFFFF` or `#FEF2F2` inside a dark-themed frame.

## SHOULD
- Match accent saturation to the domain: earthy roast/terracotta (`#9E471E`, `#8A2A1C`) for F&B and craft; restrained cobalt/emerald/slate (`#1D4ED8`, `#0F766E`, `#18181B`) for fintech and SaaS.
- Use subtle linear gradients only for tonal depth (`#0D1016` to `#131822`) or photo scrims, never rainbow or multi-hue backdrops.

## NEVER
- Never use neon cyan/magenta/lime (`#00FF88`, `#FF2BD6`, `#38BDF8` glow) on dark grounds.
- Never tint every card or sidebar in light green, lavender, or cyan.
- Never use pure `#000000` on `#FFFFFF` for warm editorial brands when `#1C1612` on `#FAF7F2` fits better.

## Out of scope
Does not define brand extraction from uploaded logos or sites; use `brand-extract` when the user brings existing brand colors.
