---
name: pen-format
description: "Exact OpenPencil (.pen) scene graph specification for Design Studio: document schema, nodes, layout, sizing, fills, gradients, images, strokes, shadows, text, themes, reusable components, and limits."
license: "Written for Nomi"
source: "@open-pencil/pen 0.16 and Nomi design_artifact.rs"
---
# The Canvas Format (.pen)

Read this before your first `save_preview` for `kind: design` or `kind: asset`. Write only documented properties; unknown keys (`background`, `bg`, `color` on frames) silently draw nothing.

## Document Schema
```json
{
  "version": "1.0",
  "themes": { "theme": ["light", "dark"] },
  "variables": {
    "color-background": { "type": "color", "value": [{ "value": "#FFFFFF" }, { "value": "#09090B", "theme": { "theme": "dark" } }] },
    "space-4": { "type": "number", "value": 16 },
    "font-body": { "type": "string", "value": "Plus Jakarta Sans" }
  },
  "children": []
}
```
- Entry file is `canvas.pen`, written as **compact single-line minified JSON** (no indentation or pretty-print newlines). Keep `save_preview` v1 lean (`themes`, `variables`, tiny compact design-system strip, and **only the 1 primary screen**), then append every additional screen (mobile, secondary views, extra carousel slides) one at a time via `patch_preview` (`op: "insert", parent_id: "root"`).
- Place top-level frames with non-overlapping `x`/`y` (`120px` gap between frames). Widths: `390` mobile, `768` tablet, `1280` or `1440` desktop. Height: fixed px or `"fit_content"`.

## Supported Nodes
Every node requires `"type"` and `"id"` (unique lowercase letters, digits, dashes), plus optional `name`, `x`, `y`, `width`, `height`, `opacity` (`0-1`), `rotation`, `enabled: false`, `clip: true`.

| type | Purpose | Key Properties |
|---|---|---|
| `"type": "frame"` | Layout container (artboards, sections, cards, buttons) | `layout`, `gap`, `padding`, `justifyContent`, `alignItems`, `children`, `fill`, `stroke`, `cornerRadius`, `effect`, `reusable` |
| `"rectangle"` | Plain shape, image container, divider, swatch | `fill`, `stroke`, `cornerRadius`, `effect` |
| `"ellipse"` | Circle or oval (avatar, status dot) | `fill`, `stroke` |
| `"text"` | Text run or paragraph | `content`, `fontFamily`, `fontSize`, `fontWeight`, `lineHeight`, `letterSpacing`, `textAlign`, `textAlignVertical`, `textGrowth`, `fill` |
| `"path"` | Vector SVG icon or logo mark | `geometry` (SVG path string), `fill`, `stroke` |
| `"icon"` | Built-in 24×24 Lucide stroke icon (`arrow-right`, `check`, `search`, `menu`, `shopping-bag`, `star`, `clock`, `sparkles`, …) | `icon`, `fill`/`stroke`, `strokeWidth` |
| `"ref"` | Instance of a `reusable: true` component frame | `ref` (component id), `descendants` (child overrides) |

Standard Lucide names also work on `icon_font`; unknown icon names still need a raw `"path"` node (`stroke` with `cap: "round"`, `join: "round"`, no `fill`).

## Layout & Sizing
- `layout`: `"vertical"`, `"horizontal"`, or `"none"`. **Default without `layout` is horizontal**; always specify `"vertical"` for columns.
- `gap`: number or `$token`.
- `padding`: `16`, `[16, 24]` (v, h), or `[16, 24, 20, 24]` (t, r, b, l).
- `justifyContent`: `"start"`, `"center"`, `"end"`, `"space-between"`.
- `alignItems`: `"start"`, `"center"`, `"end"`, `"stretch"`, `"baseline"`.
- `width` / `height`: px number, `"fill_container"`, `"fit_content"`, `"fill_container(320)"`, `"fit_content(48)"`, or `$token`.

## Paint, Borders & Shadows
- `fill`:
  - solid color (`"#09090B"`, `"#09090B80"`, `"$color-background"`)
  - linear gradient (`{ "type": "linear", "angle": 180, "stops": [{ "offset": 0, "color": "#00000000" }, { "offset": 1, "color": "#000000B8" }] }`)
  - radial gradient (`{ "type": "radial", "cx": 0.5, "cy": 0.5, "r": 0.6, "stops": [...] }`)
  - image fill (`{ "type": "image", "src": "_images/hero.jpg" }`)
  - array of fills painted bottom-to-top (e.g. image fill + dark gradient scrim)
- `stroke`: `{ "align": "inside", "thickness": 1, "fill": "$color-border" }`. Single-edge hairlines use `thickness: { "bottom": 1 }` or `{ "left": 1 }`. Never omit `fill`.
- `cornerRadius`: number, `$token`, or `[tl, tr, br, bl]`.
- `effect`: `{ "type": "shadow", "color": "#00000014", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }` (optional `"shadowType": "inner"`, or an array for layered shadows).

## Text
- Set `"textGrowth": "fixed-width"` and explicit `width` (`"fill_container"` or px) on every paragraph so text wraps cleanly; add `textOverflow: "ellipsis" | "clip"` + `maxLines` to clamp titles; set `tabularNums: true` on prices, metrics, and counters.
- `fontFamily`: Google Font name or `"$font-…"`.
- `lineHeight`: `< 5` is a multiplier (`1.1` display, `1.5` body); `>= 5` is px.
- `fill` sets the text color.

## Themes & Reusable Components
- Set `"theme": { "theme": "light" }` or `"theme": { "theme": "dark" }` on every top-level frame and bind all surfaces/text/borders to `$color-*` tokens.
- Keep one compact design system strip on the left with `"reusable": true` frames (`Button / Primary / Default`), instantiated via `"type": "ref"` + `"descendants"`.

## Limits (Hard Validation)
- Max `1500` elements total, `200 KB`/file, `600 KB` total, `20` files.
- Every `id` must be lowercase (`a-z`, `0-9`, `-`), unique per top-level frame, and stable across edits.
- For concrete gold-standard screen structures, read one matching reference below: `app-pos-light`, `app-saas-dark`, `app-mobile-consumer`, or `web-editorial-landing`.
