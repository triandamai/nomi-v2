---
name: pen-format
description: "Exactly how to write the OpenPencil scene graph the Design Studio draws: the document, every node type and property it understands, tokens and themes, components, the gotchas, and Nomi's rules for ids and size."
license: "Written for Nomi"
source: "@open-pencil/pen 0.16 and Nomi design_artifact.rs"
---
# The canvas format (.pen)

Exactly how to write the OpenPencil scene graph the Design Studio draws: the document, every node type and property it understands, tokens and themes, components, the gotchas, and Nomi's rules for ids and size.

Read this before your first save_preview in a chat. Write only what is listed here: a property the canvas doesn't know is ignored, so a guessed name (`background`, `bg`, `color` on a frame) draws nothing.

## The document

```json
{
  "version": "1.0",
  "themes": { "theme": ["light", "dark"] },
  "variables": {
    "color-background": { "type": "color", "value": [{ "value": "#F7F4EE" }, { "value": "#141311", "theme": { "theme": "dark" } }] },
    "space-4": { "type": "number", "value": 16 },
    "font-body": { "type": "string", "value": "Instrument Sans" }
  },
  "children": [ /* top-level frames: the design system, then each screen */ ]
}
```

- `children` holds the top-level frames. Each is one artboard on the canvas: a screen, or a part of the design system. Give each a `name` (its title in the Studio), a `width` (390 phone, 768 tablet, 1440 desktop) and an `x`/`y` so they don't overlap (leave 120 between them). Its height can be a number or `"fit_content"`.
- Several `.pen` files in one preview are merged into one canvas in path order: `children` are joined and `variables` combined. Keep `themes` and every variable in `canvas.pen`; put screens in more files (`screens-order.pen`, `screens-account.pen`) when one would pass the size limit.

## Nodes

Every node has `"type"` and `"id"`, and may have `"name"`, `x`, `y`, `width`, `height`, `opacity` (0–1), `rotation` (degrees), `enabled: false` (hidden), `clip: true` (crops children).

| type | What it is | Its own properties |
|---|---|---|
| `"frame"` | A box that lays out its children. Most of a design is frames. | `layout`, `gap`, `padding`, `justifyContent`, `alignItems`, `children`, `fill`, `stroke`, `cornerRadius`, `effect`, `reusable` |
| `"rectangle"` | A plain shape (a divider, a photo placeholder's tone, a swatch) | `fill`, `stroke`, `cornerRadius`, `effect` |
| `"ellipse"` | A circle or oval (an avatar, a status dot) | `fill`, `stroke` |
| `"text"` | Text | `content`, `fontFamily`, `fontSize`, `fontWeight`, `lineHeight`, `letterSpacing`, `textAlign`, `textAlignVertical`, `textGrowth`, `fill` (its colour) |
| `"path"` | A vector drawn from an SVG path, scaled to its `width`/`height` (icons, logos, marks) | `geometry` (SVG path data), `fill`, `stroke` |
| `"icon"` | Built-in 24×24 Lucide stroke icon (`arrow-right`, `check`, `search`, `menu`, `shopping-bag`, `star`, `clock`, `sparkles`, …) | `icon`, `fill`/`stroke`, `strokeWidth` |
| `"ref"` | A placed copy (instance) of a reusable frame | `ref`, `descendants`, plus anything you override |

Standard Lucide names also work on `icon_font`; unknown icon names still need a raw `"path"` node.

### Layout (frames)

- `layout`: `"vertical"` (a column), `"horizontal"` (a row) or `"none"` (children placed by their own `x`/`y`). **A frame without `layout` is a horizontal row.** Say `"vertical"` for every column and `"none"` only where you position by hand.
- `gap`: space between children, a number or a `$token`.
- `padding`: `16`, or `[16, 24]` (top and bottom, left and right), or `[16, 24, 20, 24]` (top, right, bottom, left). Numbers or `$tokens`.
- `justifyContent` (along the layout): `"start"`, `"center"`, `"end"`, `"space-between"`.
- `alignItems` (across it): `"start"`, `"center"`, `"end"`, `"stretch"`, `"baseline"`. Left out, children sit at the start, not the centre.

### Size

- A number is fixed pixels.
- `"fill_container"` takes the room left in a parent with layout (`layout: "none"` parents ignore it).
- `"fit_content"` hugs the children. A frame with layout and no `width`/`height` hugs anyway.
- `"fill_container(320)"` and `"fit_content(48)"` add a fallback size.
- A number token (`"$size-avatar"`) works too.

### Paint

- `fill`: a solid colour (`"#1F6F5C"`, `"#1F6F5C80"` with alpha, or a `"$color-…"` token), a **linear gradient** (`{ "type": "linear", "angle": 165, "stops": [...] }`), a **radial gradient** (`{ "type": "radial", "cx": 0.5, "cy": 0.5, "r": 0.6, "stops": [...] }`), an **image fill** (`{ "type": "image", "src": "_images/hero.png" }`), or a list painted bottom to top (e.g. an image under a dark scrim).
- `stroke`: `{ "align": "inside", "thickness": 1, "fill": "$color-border" }`. `align` is `"inside"`, `"center"` or `"outside"`. `thickness` can be per side: `{ "bottom": 1 }` for a hairline divider. A stroke without a `fill` draws nothing. Prefer tonal surface contrast and whitespace over borders; never nest a stroked card inside another stroked card.
- `cornerRadius`: `12`, a `$token`, or `[12, 12, 0, 0]` (top-left, top-right, bottom-right, bottom-left).
- `effect`: shadows only. `{ "type": "shadow", "color": "#0000001F", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }`, with `"shadowType": "inner"` for an inner shadow, or an array for layered shadows.

### Text

- `content` is the words. `fontFamily` is a Google Font family name (`"Fraunces"`, `"Instrument Serif"`, `"Plus Jakarta Sans"`, `"Space Grotesk"`, `"IBM Plex Mono"`, `"Inter"`) or a `"$font-…"` token. The Studio dynamically loads Google Fonts on the canvas.
- `fontSize` in px. Give every screen real typographic contrast: display headings at least 2.2x body size (`36`–`56` px vs `15`–`16` px body).
- `fontWeight`: 100–900, or `"light"`, `"medium"`, `"semibold"`, `"bold"`.
- `lineHeight`: below 5 it is a multiple of the size (`1.1` for display, `1.5` for body), otherwise px (`24`).
- `letterSpacing` in px (`-1.2` for 48 px display, `0` for body, `0.8` for uppercase 11 px labels).
- `textAlign`: `"left"`, `"center"`, `"right"`, `"justified"`.
- `textGrowth`: `"fixed-width"` wraps inside `width`; add `textOverflow: "ellipsis" | "clip"` + `maxLines` to clamp titles; set `tabularNums: true` on prices, metrics, and counters.
- Colour is the text's `fill`.

### Icons and marks

Use `{ "type": "icon", "id": "icon-cart", "icon": "shopping-bag", "width": 20, "height": 20, "fill": "$color-foreground" }` for common Lucide icons, or `"type": "path"` with custom SVG `geometry` (scaled from 24×24). Keep one stroke width (`1.75`) and one icon size per role.

### Photos and pictures

For 1–2 signature visuals (hero photo, product shot, illustration), call `generate_image` first and apply `_images/<file>` via `{ "type": "image", "src": "_images/<file>" }` on a `rectangle` or `frame` (aspect-fill crop inside `cornerRadius`). For secondary thumbnails without images, use a palette-tinted frame with a short `Photo · …` note for Koda — never leave an entire screen as grey placeholder boxes.

## Tokens and themes

- `variables` holds `"type": "color"` (hex), `"number"` (spacing, radii) or `"string"` (fonts), used anywhere as `"$name"`.
- Name colours with `color-` for shadcn mapping (`color-background`, `color-foreground`, `color-card`, `color-primary`, `color-primary-foreground`, `color-muted-foreground`, `color-border`, `color-ring`, `color-destructive`), plus `space-1`…`space-12`, `radius-sm`…`radius-2xl`, `font-heading`, `font-body`.
- Give every top-level frame its own `fill`.
- Themes: `"themes": { "theme": ["light", "dark"] }` (axis must be `theme`). Give themed colours `[{ "value": "#FFFFFF" }, { "value": "#0E0E10", "theme": { "theme": "dark" } }]` (light first).
- Put `"theme": { "theme": "dark" }` or `"theme": { "theme": "light" }` on **every** top-level frame once themed (theme carries forward). Bind every surface, text, border and alert fill in themed screens to `$color-*` tokens (never hardcode `#FFFFFF`/`#FEF2F2` inside a themed screen) and update stale frame titles when a palette changes. Single-edge hairlines (`{ "bottom": 1 }`) draw cleanly on canvas and screenshots.

## Components and instances

- `"reusable": true` marks a component. Keep the design system strip compact on the left; name components `<Component> / <Variant> / <State>` (`Button / Primary / Default`).
- Instantiate with `{ "type": "ref", "id": "checkout-pay", "ref": "button-primary" }`; override instance props or children via `descendants` keyed by component child id (`"descendants": { "button-label": { "content": "Bayar Rp 249.000" }, "button-icon": { "enabled": false } }`). Descendants accept `content`, `fill`, `enabled`, `x`, `y`, `width`, `height`, `rotation`, `name`, or `children`.

## Nomi's rules (save_preview refuses invalid files)

- Every node `id` uses lowercase letters, digits, and dashes (`order-summary`), unique within its top-level frame, kept stable across revisions.
- `children` can't be empty and JSON must parse. Limits: 1500 elements total, 200 KB/file, 600 KB total, 20 files. Entry: `canvas.pen`.
- Top-level frame `name` (and optional `"path"`) lists pages in the Studio.

## High-craft screen exemplars

Use oversized display type, generous padding, tonal separation with zero border soup, real imagery/gradients, and realistic local copy.

### 1. Editorial hero (light, image fill, zero borders)
```json
{ "type": "frame", "id": "home-desktop", "name": "Home — Desktop", "x": 0, "y": 0, "width": 1280, "height": "fit_content",
  "layout": "vertical", "gap": 56, "padding": [32, 72, 72, 72], "fill": "$color-background", "theme": { "theme": "light" },
  "children": [{ "type": "frame", "id": "hero-split", "width": "fill_container", "layout": "horizontal", "gap": 56, "alignItems": "center",
    "children": [
      { "type": "frame", "id": "hero-copy", "width": "fill_container", "layout": "vertical", "gap": 24, "children": [
        { "type": "text", "id": "hero-kicker", "content": "BANDUNG · BAKED AT 05:00", "fontFamily": "$font-body", "fontSize": 11, "fontWeight": 600, "letterSpacing": 1.4, "fill": "$color-primary" },
        { "type": "text", "id": "hero-headline", "content": "Sourdough loaves shaped by hand at dawn.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "$font-heading", "fontSize": 52, "fontWeight": 500, "lineHeight": 1.06, "letterSpacing": -1.2, "fill": "$color-foreground" },
        { "type": "text", "id": "hero-lead", "content": "Reserve your loaf before 09:00 for pickup on Jl. Ciumbuleuit.", "width": 460, "textGrowth": "fixed-width", "fontFamily": "$font-body", "fontSize": 16, "lineHeight": 1.55, "fill": "$color-muted-foreground" },
        { "type": "ref", "id": "hero-cta", "ref": "button-primary", "descendants": { "button-label": { "content": "Reserve loaf" } } }
      ] },
      { "type": "rectangle", "id": "hero-photo", "width": 520, "height": 560, "cornerRadius": 20, "fill": { "type": "image", "src": "_images/sourdough-hero.png" } }
    ] }] }
```

### 2. Dark SaaS workspace (linear gradient + tonal card + tabular mono)
```json
{ "type": "frame", "id": "overview-dark", "name": "Overview — Dark", "x": 1400, "y": 0, "width": 1280, "height": "fit_content",
  "layout": "vertical", "gap": 32, "padding": [36, 48, 56, 48], "theme": { "theme": "dark" },
  "fill": { "type": "linear", "angle": 170, "stops": [{ "offset": 0, "color": "#0D1016" }, { "offset": 1, "color": "#131822" }] },
  "children": [{ "type": "frame", "id": "kpi-mrr", "width": 360, "layout": "vertical", "gap": 10, "padding": 24, "cornerRadius": 14,
    "fill": "#171D28", "stroke": { "align": "inside", "thickness": 1, "fill": "#FFFFFF14" }, "children": [
      { "type": "text", "id": "kpi-mrr-label", "content": "NET MRR", "fontFamily": "$font-body", "fontSize": 11, "fontWeight": 600, "letterSpacing": 1.1, "fill": "#8B95A7" },
      { "type": "text", "id": "kpi-mrr-val", "content": "Rp 418,4 jt", "fontFamily": "IBM Plex Mono", "fontSize": 32, "fontWeight": 600, "letterSpacing": -0.8, "fill": "#F3F6FA" },
      { "type": "text", "id": "kpi-mrr-delta", "content": "+14,2% vs June", "fontFamily": "$font-body", "fontSize": 13, "fontWeight": 500, "fill": "#34D399" }
    ] }] }
```

### 3. Crisp light app / POS workspace (neutral grounds + hairline rows + 1 accent CTA)
```json
{ "type": "frame", "id": "counter-light", "name": "Counter Register — Desktop", "x": 2800, "y": 0, "width": 1280, "height": 760,
  "layout": "horizontal", "theme": { "theme": "light" }, "fill": "$color-background", "children": [
    { "type": "frame", "id": "catalog-pane", "width": "fill_container", "height": "fill_container", "layout": "vertical", "gap": 24, "padding": 32, "children": [
      { "type": "text", "id": "counter-title", "content": "Counter Register", "fontFamily": "$font-heading", "fontSize": 32, "fontWeight": 600, "fill": "$color-foreground" },
      { "type": "frame", "id": "tab-row", "layout": "horizontal", "gap": 8, "children": [
        { "type": "frame", "id": "tab-all", "height": 36, "padding": [0, 14], "cornerRadius": 8, "fill": "$color-foreground", "alignItems": "center",
          "children": [{ "type": "text", "id": "tab-all-lbl", "content": "All", "fontSize": 13, "fontWeight": 600, "fill": "$color-background" }] },
        { "type": "frame", "id": "tab-coffee", "height": 36, "padding": [0, 14], "cornerRadius": 8, "fill": "$color-muted", "alignItems": "center",
          "children": [{ "type": "text", "id": "tab-coffee-lbl", "content": "Espresso", "fontSize": 13, "fontWeight": 500, "fill": "$color-foreground" }] }
      ] },
      { "type": "frame", "id": "menu-row-1", "width": "fill_container", "height": 56, "layout": "horizontal", "justifyContent": "space-between", "alignItems": "center",
        "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$color-border" }, "children": [
          { "type": "text", "id": "item-1-name", "content": "Kopi Susu Arena", "fontSize": 15, "fontWeight": 600, "fill": "$color-foreground" },
          { "type": "text", "id": "item-1-price", "content": "Rp 28.000", "fontFamily": "IBM Plex Mono", "fontSize": 14, "fill": "$color-muted-foreground" }
        ] }
    ] },
    { "type": "frame", "id": "order-rail", "width": 360, "height": "fill_container", "layout": "vertical", "justifyContent": "space-between", "padding": 28,
      "fill": "$color-muted", "stroke": { "align": "inside", "thickness": { "left": 1 }, "fill": "$color-border" }, "children": [
        { "type": "text", "id": "ticket-total", "content": "Rp 114.000", "fontFamily": "IBM Plex Mono", "fontSize": 32, "fontWeight": 600, "fill": "$color-foreground" },
        { "type": "ref", "id": "checkout-btn", "ref": "button-primary", "width": "fill_container", "descendants": { "button-label": { "content": "Charge Rp 114.000" } } }
      ] }
  ] }
```
