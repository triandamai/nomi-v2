---
name: layout
audience: both
delivery: always
description: "Grouping, alignment, spacing, reading order, responsive structure and flex/grid shrink rules."
license: MIT
source: Nomi
---

# Layout

Build layouts that hold from 320px phones to wide desktops without overlaps, squashed controls or sideways scroll.

## Structure and spacing
- Match device, size and posture (one thumb, keyboard, or across a room): a stranger should tell if it is an app or a website from one picture. Follow native platform patterns unless the brief asks to break them.
- Group with whitespace first, subtle surface tint second, hairline dividers last. Put at least 2x as much space between groups as inside one (e.g. `8px` inside, `16-24px` between).
- Align elements to a small set of shared edges; indent nested levels by one spacing step (`16px`). Avoid near-tangents (edges 1-3px apart): either align flush or separate by at least `8px`.
- Keep visual order equal to DOM/reading order: lead with identifying content, trail with metadata and actions. Never reorder visually with `order` or `row-reverse`.
- One primary action per view. Move 4+ secondary actions into a menu. Give every interactive control a clear surface, border, underline or toolbar zone so it never looks like plain text.
- Separate adjacent bordered/filled controls by `8-12px`; separate borderless icon/text controls by `16-24px` between visible glyphs. Separate adjacent options with whitespace rather than vertical dividers.
- Keep full-width mobile buttons inside page margins (`16px` inline) unless they sit in bottom sheet/nav chrome. Full-bleed media may touch viewport edges while text and controls stay inside margins and `env(safe-area-inset-*)` (with `viewport-fit=cover`).
- Set `scroll-padding-top` equal to any sticky header's height so focused or anchored targets never land underneath it.
- Hint at off-screen horizontal content by letting the next item peek `16-32px` past the scroll edge or showing an explicit disclosure cue.

## Flex, grid and viewport resilience
- Never use `width: 100vw` (includes desktop scrollbar and causes sideways scroll); use `width: 100%`.
- Use `100dvh` (or `h-[calc(100dvh-4rem)]` under a 4rem sticky header) for full-height panes and sticky order/cart sidebars so only the inner list scrolls and totals + primary button stay in sight.
- In flex rows pairing fixed items (icons, avatars, checkboxes, action buttons) with text: set `flex-shrink: 0` on fixed items and `min-width: 0` on the text wrapper.
- Use `minmax(0, 1fr)` on grid tracks holding long strings or tables.
- Never fix `height` on containers holding dynamic text; use `min-height` or `max-height` with `overflow-y: auto`.
- Use `@container` queries inside reusable cards/panels so they adapt to narrow or wide slots; break layouts where content starts cramping, not by fixed device presets.
