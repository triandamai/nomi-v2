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
| `"ref"` | A placed copy (instance) of a reusable frame | `ref`, `descendants`, plus anything you override |

`icon_font` exists too, but the Studio doesn't load icon fonts, so it shows the icon's name as words. Draw icons as `path` nodes instead (below).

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

- `fill`: a solid colour (`"#1F6F5C"`, `"#1F6F5C80"` with alpha, or a `"$color-…"` token), a **linear gradient** (`{ "type": "linear", "angle": 165, "stops": [{ "offset": 0, "color": "$color-background" }, { "offset": 1, "color": "$color-card" }] }`), an **image fill** (`{ "type": "image", "src": "_images/hero.png" }`), or a list of these painted bottom to top (e.g. an image fill under a dark bottom gradient scrim so white text stays readable).
- `stroke`: `{ "align": "inside", "thickness": 1, "fill": "$color-border" }`. `align` is `"inside"`, `"center"` or `"outside"`. `thickness` can be per side: `{ "bottom": 1 }` for a hairline divider. A stroke without a `fill` draws nothing. Prefer tonal surface contrast and whitespace over borders; never nest a stroked card inside another stroked card.
- `cornerRadius`: `12`, a `$token`, or `[12, 12, 0, 0]` (top-left, top-right, bottom-right, bottom-left).
- `effect`: shadows only. `{ "type": "shadow", "color": "#0000001F", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }`, with `"shadowType": "inner"` for an inner one. A list for several.

### Text

- `content` is the words. `fontFamily` is a Google Font family name (`"Fraunces"`, `"Instrument Serif"`, `"Plus Jakarta Sans"`, `"Space Grotesk"`, `"IBM Plex Mono"`, `"Inter"`) or a `"$font-…"` token. The Studio dynamically loads Google Fonts on the canvas.
- `fontSize` in px. Give every screen real typographic contrast: display headings at least 2.2x body size (`36`–`56` px vs `15`–`16` px body).
- `fontWeight`: 100–900, or `"light"`, `"medium"`, `"semibold"`, `"bold"`.
- `lineHeight`: below 5 it is a multiple of the size (`1.1` for display, `1.5` for body), otherwise px (`24`).
- `letterSpacing` in px (`-1.2` for 48 px display, `0` for body, `0.8` for uppercase 11 px labels).
- `textAlign`: `"left"`, `"center"`, `"right"`, `"justified"`.
- Text is one line that grows sideways unless you set `"textGrowth": "fixed-width"` with a `width` (a number or `"fill_container"`): then it wraps. Set it on every paragraph.
- Colour is the text's `fill`.

### Icons and marks

Draw an icon as a `path`: `{ "type": "path", "id": "icon-cart", "width": 20, "height": 20, "geometry": "M3 3h2l2.4 12.2a2 2 0 0 0 2 1.6h7.7a2 2 0 0 0 2-1.6L21 7H6", "stroke": { "align": "center", "thickness": 1.75, "fill": "$color-foreground", "cap": "round", "join": "round" } }`. Outline icons are stroked with no `fill`. Keep one stroke width and one icon size per role.

### Photos and pictures

Real imagery separates a studio-grade design from a wireframe. For 1–2 signature visuals (a hero photograph, a product shot, an editorial illustration), call `generate_image` first and apply the returned `_images/<file>` path with `{ "type": "image", "src": "_images/<file>" }` on a `rectangle` or `frame` (it crops with aspect-fill cover inside `cornerRadius`). For secondary repeated thumbnails where you don't generate an image, use a palette-tinted frame with a short `Photo · …` note for Koda — never leave an entire editorial or consumer screen with only grey placeholder boxes.

## Tokens and themes

- `variables` holds the tokens: `"type": "color"` (hex), `"number"` (spacing, sizes, radii) or `"string"` (font families). Use them anywhere as `"$name"`: fills, strokes, `gap`, `padding`, `cornerRadius`, sizes, `fontFamily`.
- Name colours by their shadcn role with a `color-` prefix, so each maps to the CSS variable Koda sets: `color-background`, `color-foreground`, `color-card`, `color-primary`, `color-primary-foreground`, `color-muted-foreground`, `color-border`, `color-ring`, `color-destructive` (the full set is in components-kit). Then `space-1`…`space-12`, `radius-sm`…`radius-2xl`, `font-heading`, `font-body`.
- Give every top-level frame its own `fill`: one without is painted the Studio's default background.
- Themes: add `"themes": { "theme": ["light", "dark"] }`; the axis must be named `theme`. Give a colour its value per theme as a list: `[{ "value": "#FFFFFF" }, { "value": "#0E0E10", "theme": { "theme": "dark" } }]`. The first entry is light.
- Put `"theme": { "theme": "dark" }` or `"theme": { "theme": "light" }` on **every** top-level frame once the document has themes: a theme set on one frame carries on to the frames after it.

## Components and instances

- A frame with `"reusable": true` is a component. Keep the design system compact (one tight token + component strip on the left) so most of your budget goes into the actual screens. Name components `<Component> / <Variant> / <State>` (`Button / Primary / Default`).
- Place one with `{ "type": "ref", "id": "checkout-pay", "ref": "button-primary" }`, where `ref` is the component's `id`. It takes the component's size, layout, paint and children.
- Override what differs on the instance itself (`width`, `fill`…) and inside it with `descendants`, keyed by the child's id in the component: `"descendants": { "button-label": { "content": "Bayar Rp 249.000" }, "button-icon": { "enabled": false } }`. A descendant override can set `content`, `fill`, `enabled`, `x`, `y`, `width`, `height`, `rotation`, `name`, or `children` (replaces them).
- Change a component once and every instance follows: use refs for every repeated part.

## Nomi's rules (save_preview refuses a file that breaks them)

- Every node has an `id` of lowercase letters, digits and dashes (`order-summary`, `btn-pay-2`), unique within its top-level frame. The same element on several screens keeps the same id: that is how the person's feedback finds it. Keep an element's id for as long as it exists.
- `children` of the document can't be empty, and the JSON must parse.
- At most 1500 elements across the preview, 200,000 bytes a file, 600,000 bytes together, 20 files. The entry is `canvas.pen`.
- The top-level frames are the pages the Studio lists: a frame's `name` is its title, and an optional `"path"` names the page.

## High-craft screen exemplars

Study what makes these feel like a real designer made them: oversized display type with tight tracking, generous outer padding, tonal surface separation with **zero** border soup, real imagery or subtle gradients, and realistic domain copy.

### 1. Editorial asymmetric hero (light, image fill, zero borders)

```json
{ "type": "frame", "id": "home-desktop", "name": "Home — Desktop", "x": 0, "y": 0, "width": 1280, "height": "fit_content",
  "layout": "vertical", "gap": 56, "padding": [32, 72, 72, 72], "fill": "$color-background", "theme": { "theme": "light" },
  "children": [
    { "type": "frame", "id": "hero-split", "width": "fill_container", "layout": "horizontal", "gap": 56, "alignItems": "center",
      "children": [
        { "type": "frame", "id": "hero-copy", "width": "fill_container", "layout": "vertical", "gap": 24,
          "children": [
            { "type": "text", "id": "hero-kicker", "content": "BANDUNG · BAKED AT 05:00", "fontFamily": "$font-body", "fontSize": 11, "fontWeight": 600, "letterSpacing": 1.4, "fill": "$color-primary" },
            { "type": "text", "id": "hero-headline", "content": "Sourdough loaves shaped by hand, out of the deck oven at dawn.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "$font-heading", "fontSize": 52, "fontWeight": 500, "lineHeight": 1.06, "letterSpacing": -1.2, "fill": "$color-foreground" },
            { "type": "text", "id": "hero-lead", "content": "Twelve small-batch bakes every morning. Reserve your loaf before 09:00 for same-day pickup on Jalan Ciumbuleuit.", "width": 460, "textGrowth": "fixed-width", "fontFamily": "$font-body", "fontSize": 16, "lineHeight": 1.55, "fill": "$color-muted-foreground" },
            { "type": "ref", "id": "hero-cta", "ref": "button-primary", "descendants": { "button-label": { "content": "Reserve today's bake" } } }
          ] },
        { "type": "rectangle", "id": "hero-photo", "width": 520, "height": 560, "cornerRadius": 20, "fill": { "type": "image", "src": "_images/sourdough-hero.png" } }
      ] }
  ] }
```

### 2. Dark SaaS workspace (linear gradient + tonal layering + tabular mono)

```json
{ "type": "frame", "id": "overview-dark", "name": "Overview — Dark", "x": 1400, "y": 0, "width": 1280, "height": "fit_content",
  "layout": "vertical", "gap": 32, "padding": [36, 48, 56, 48], "theme": { "theme": "dark" },
  "fill": { "type": "linear", "angle": 170, "stops": [{ "offset": 0, "color": "#0D1016" }, { "offset": 1, "color": "#131822" }] },
  "children": [
    { "type": "frame", "id": "kpi-band", "width": "fill_container", "layout": "horizontal", "gap": 16,
      "children": [
        { "type": "frame", "id": "kpi-mrr", "width": "fill_container", "layout": "vertical", "gap": 10, "padding": 24, "cornerRadius": 14,
          "fill": "#171D28", "stroke": { "align": "inside", "thickness": 1, "fill": "#FFFFFF14" },
          "children": [
            { "type": "text", "id": "kpi-mrr-label", "content": "NET MRR", "fontFamily": "$font-body", "fontSize": 11, "fontWeight": 600, "letterSpacing": 1.1, "fill": "#8B95A7" },
            { "type": "text", "id": "kpi-mrr-val", "content": "Rp 418,4 jt", "fontFamily": "IBM Plex Mono", "fontSize": 32, "fontWeight": 600, "letterSpacing": -0.8, "fill": "#F3F6FA" },
            { "type": "text", "id": "kpi-mrr-delta", "content": "+14,2% vs June", "fontFamily": "$font-body", "fontSize": 13, "fontWeight": 500, "fill": "#34D399" }
          ] }
      ] }
  ] }
```
