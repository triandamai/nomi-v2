---
name: accessibility
audience: both
delivery: always
description: "Native semantics, keyboard navigation, focus rings, hit areas, accessible forms, live regions and reduced motion."
license: MIT
source: Nomi
---

# Accessibility

Build interactive UI so keyboard, touch, zoom and screen-reader users complete every task cleanly.

## Semantics and keyboard
- Use native elements first: `<button type="button">` for actions, `<a href>` for navigation, `<dialog>` (or `role="dialog"` + `aria-modal="true"` + background `inert`) for modals. Never put click handlers on bare `<div>` or `<span>`.
- Every pointer interaction has a keyboard path: `Tab` moves between controls, `Enter`/`Space` activates, `Escape` closes overlays/popovers, arrow keys move within tabs/menus/lists. Never use positive `tabindex`.
- Style `:focus-visible` with a clear `2px` ring reaching `3:1` contrast against adjacent surfaces; never remove outlines without a visible replacement.
- Move focus inside modals on open and return focus to the trigger on close.
- Provide one `<main>` landmark and a coherent heading outline.

## Touch targets and forms
- Keep interactive targets at least `24x24px` minimum, aiming for `44x44px` on touch and `40x40px` on desktop (extend hit area with padding or pseudo-element without overlapping neighbours). Mark decorative overlays `pointer-events: none`.
- Pair every input with a visible `<label for>` (never placeholder-only). Set appropriate `type`, `inputmode` (`numeric`/`decimal` for prices and phone numbers) and `autocomplete`. Never block paste.
- Keep submit buttons enabled and validate on submit: mark invalid fields `aria-invalid="true"`, link inline errors via `aria-describedby`, and focus the first invalid field.

## Announcements, images and motion
- Give icon-only buttons a verb-first `aria-label` (`Hapus item`, never `Ikon sampah`). Hide decorative icons with `aria-hidden="true"`.
- Render an empty polite status container (`role="status"`) before updating toast/result counts; reserve `role="alert"` for urgent untied errors.
- Set `alt=""` on decorative images and concise purpose-driven `alt` text on informative product/content photos.
- Respect `prefers-reduced-motion`: disable translate/scale/parallax flourishes when reduced motion is active, keeping simple opacity/state cues intact. Never disable viewport zoom (`user-scalable=no` / `maximum-scale=1`).
