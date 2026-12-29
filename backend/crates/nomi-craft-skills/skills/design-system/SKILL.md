---
name: design-system
audience: koda
delivery: auto_when
description: "Keep multi-screen apps clean with one-way component layers, semantic tokens and closed typed variant props."
license: MIT
source: Nomi
---

# App Component Structure

When an app has 3 or more pages, keep its UI components predictable so changes stay consistent across every screen.

## One-way layers
- Primitives (`src/lib/components/ui/`): generic blocks (`Button`, `Input`, `Card`, `Badge`, `Dialog`) that know nothing about business entities.
- Composites (`src/lib/components/`): feature-specific pieces (`OrderPanel`, `ProductCard`, `ReceiptModal`) built from primitives.
- Imports flow one way: pages -> composites -> primitives. Primitives never import composites. Promote a repeated UI block into `src/lib/components/` only once a second screen needs it.

## Typed variants and clean placement
- Model visual choices as closed TypeScript unions (`variant?: 'primary' | 'secondary' | 'ghost' | 'destructive'`, `size?: 'sm' | 'md' | 'lg'`), not stacks of boolean flags (`isPrimary`, `isOutline`, `isSmall`).
- Use `class` on primitives only for outer placement (`w-full`, `mt-4`, `shrink-0`), not to override internal colors, padding or typography ad-hoc.
- Keep all theme colors, radii and font tokens centralized in `src/routes/layout.css` and referenced via semantic Tailwind classes across every screen.
