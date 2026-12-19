# Gold Exemplar: Indonesian Cafe POS (Light Mode, 1440px)

Key traits to imitate: 95% neutral surfaces (`#FFFFFF` + `#F4F4F5`), single primary accent CTA (`Charge`), neutral-ink active category tab, hairline list rows (`{"bottom": 1}`), zero cards-in-cards, `IBM Plex Mono` Rupiah totals, bespoke `_images/` product visual.

```json
{
  "type": "frame",
  "id": "pos-counter-desktop",
  "name": "Counter POS - Desktop",
  "x": 420,
  "y": 0,
  "width": 1440,
  "height": 900,
  "layout": "horizontal",
  "theme": { "theme": "light" },
  "fill": "$color-background",
  "children": [
    {
      "type": "frame",
      "id": "pos-catalog",
      "width": "fill_container",
      "height": "fill_container",
      "layout": "vertical",
      "gap": 24,
      "padding": [28, 36, 36, 36],
      "children": [
        {
          "type": "frame",
          "id": "pos-header",
          "width": "fill_container",
          "layout": "horizontal",
          "justifyContent": "space-between",
          "alignItems": "center",
          "children": [
            {
              "type": "frame",
              "id": "pos-brand",
              "layout": "vertical",
              "gap": 4,
              "children": [
                { "type": "text", "id": "pos-title", "content": "Kopi Teduh · Kasir Braga", "fontFamily": "$font-heading", "fontSize": 32, "fontWeight": 700, "letterSpacing": -0.8, "fill": "$color-foreground" },
                { "type": "text", "id": "pos-shift", "content": "Shift Pagi · Barista Raka · 26 Jul 2026", "fontFamily": "$font-body", "fontSize": 13, "fill": "$color-muted-foreground" }
              ]
            },
            {
              "type": "frame",
              "id": "pos-tabs",
              "layout": "horizontal",
              "gap": 8,
              "children": [
                { "type": "frame", "id": "tab-kopi", "height": 40, "padding": [0, 16], "cornerRadius": 8, "fill": "$color-foreground", "alignItems": "center", "children": [{ "type": "text", "id": "tab-kopi-txt", "content": "Kopi (12)", "fontSize": 14, "fontWeight": 600, "fill": "$color-background" }] },
                { "type": "frame", "id": "tab-nonkopi", "height": 40, "padding": [0, 16], "cornerRadius": 8, "fill": "$color-muted", "alignItems": "center", "children": [{ "type": "text", "id": "tab-nonkopi-txt", "content": "Non-Kopi (6)", "fontSize": 14, "fontWeight": 500, "fill": "$color-foreground" }] },
                { "type": "frame", "id": "tab-pastry", "height": 40, "padding": [0, 16], "cornerRadius": 8, "fill": "$color-muted", "alignItems": "center", "children": [{ "type": "text", "id": "tab-pastry-txt", "content": "Pastry (5)", "fontSize": 14, "fontWeight": 500, "fill": "$color-foreground" }] }
              ]
            }
          ]
        },
        {
          "type": "frame",
          "id": "menu-row-1",
          "width": "fill_container",
          "layout": "horizontal",
          "gap": 20,
          "children": [
            {
              "type": "frame",
              "id": "item-aren-oat",
              "width": "fill_container",
              "layout": "vertical",
              "gap": 12,
              "padding": 16,
              "cornerRadius": 12,
              "fill": "$color-muted",
              "children": [
                { "type": "rectangle", "id": "item-aren-img", "width": "fill_container", "height": 150, "cornerRadius": 8, "fill": { "type": "image", "src": "_images/kopi-gula-aren.jpg" } },
                { "type": "text", "id": "item-aren-name", "content": "Es Kopi Gula Aren Oat", "fontSize": 16, "fontWeight": 600, "fill": "$color-foreground" },
                { "type": "text", "id": "item-aren-price", "content": "Rp 34.000", "fontFamily": "$font-mono", "fontSize": 15, "fontWeight": 600, "tabularNums": true, "fill": "$color-muted-foreground" }
              ]
            }
          ]
        }
      ]
    },
    {
      "type": "frame",
      "id": "pos-cart",
      "width": 390,
      "height": "fill_container",
      "layout": "vertical",
      "justifyContent": "space-between",
      "padding": 28,
      "fill": "$color-muted",
      "stroke": { "align": "inside", "thickness": { "left": 1 }, "fill": "$color-border" },
      "children": [
        {
          "type": "frame",
          "id": "cart-top",
          "width": "fill_container",
          "layout": "vertical",
          "gap": 16,
          "children": [
            { "type": "text", "id": "cart-title", "content": "Pesanan #048 · Dine In", "fontSize": 20, "fontWeight": 600, "fill": "$color-foreground" },
            {
              "type": "frame",
              "id": "cart-line-1",
              "width": "fill_container",
              "height": 56,
              "layout": "horizontal",
              "justifyContent": "space-between",
              "alignItems": "center",
              "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$color-border" },
              "children": [
                { "type": "text", "id": "line-1-label", "content": "2x Es Kopi Gula Aren Oat", "fontSize": 14, "fontWeight": 500, "fill": "$color-foreground" },
                { "type": "text", "id": "line-1-amt", "content": "Rp 68.000", "fontFamily": "$font-mono", "fontSize": 14, "fontWeight": 600, "tabularNums": true, "fill": "$color-foreground" }
              ]
            }
          ]
        },
        {
          "type": "frame",
          "id": "cart-footer",
          "width": "fill_container",
          "layout": "vertical",
          "gap": 16,
          "children": [
            {
              "type": "frame",
              "id": "cart-total-row",
              "width": "fill_container",
              "layout": "horizontal",
              "justifyContent": "space-between",
              "alignItems": "baseline",
              "children": [
                { "type": "text", "id": "total-lbl", "content": "Total (termasuk PB1)", "fontSize": 14, "fill": "$color-muted-foreground" },
                { "type": "text", "id": "total-val", "content": "Rp 74.800", "fontFamily": "$font-mono", "fontSize": 32, "fontWeight": 700, "letterSpacing": -0.8, "tabularNums": true, "fill": "$color-foreground" }
              ]
            },
            { "type": "ref", "id": "pay-qris", "ref": "button-primary", "width": "fill_container", "descendants": { "button-label": { "content": "Bayar QRIS" } } }
          ]
        }
      ]
    }
  ]
}
```
