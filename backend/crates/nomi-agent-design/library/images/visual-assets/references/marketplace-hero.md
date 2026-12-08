# Gold Asset Exemplar: Premium Marketplace Product Hero (1080x1080)

Key traits: `1080x1080`, warm stone neutral background `#F6F3EC`, clean hero product photo taking 60% of frame, restrained single tasting-notes pill, crisp Rupiah price in `IBM Plex Mono`, zero starburst discount stickers.

```json
{
  "type": "frame",
  "id": "tokped-hero",
  "name": "Marketplace Hero - 1:1",
  "x": 0,
  "y": 0,
  "width": 1080,
  "height": 1080,
  "layout": "vertical",
  "justifyContent": "space-between",
  "padding": 64,
  "fill": "#F6F3EC",
  "children": [
    {
      "type": "frame",
      "id": "mp-top",
      "width": "fill_container",
      "layout": "horizontal",
      "justifyContent": "space-between",
      "alignItems": "center",
      "children": [
        { "type": "text", "id": "mp-brand", "content": "SENJA ROASTERY", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "letterSpacing": 1.6, "fill": "#1C1917" },
        { "type": "frame", "id": "mp-badge", "padding": [10, 18], "cornerRadius": 999, "fill": "#EDE8DD", "children": [{ "type": "text", "id": "mp-badge-txt", "content": "250g · Whole Bean / Grind", "fontFamily": "Plus Jakarta Sans", "fontSize": 18, "fontWeight": 600, "fill": "#57534E" }] }
      ]
    },
    { "type": "rectangle", "id": "mp-product-img", "width": "fill_container", "height": 580, "cornerRadius": 16, "fill": { "type": "image", "src": "_images/gayo-natural-bag.jpg" } },
    {
      "type": "frame",
      "id": "mp-bottom",
      "width": "fill_container",
      "layout": "horizontal",
      "justifyContent": "space-between",
      "alignItems": "end",
      "children": [
        {
          "type": "frame",
          "id": "mp-name-grp",
          "layout": "vertical",
          "gap": 8,
          "children": [
            { "type": "text", "id": "mp-title", "content": "Arabika Gayo Natural", "fontFamily": "Fraunces", "fontSize": 52, "fontWeight": 600, "letterSpacing": -1.0, "fill": "#1C1917" },
            { "type": "text", "id": "mp-notes", "content": "Red berry · Brown sugar · Clean finish", "fontFamily": "Plus Jakarta Sans", "fontSize": 22, "fill": "#57534E" }
          ]
        },
        { "type": "text", "id": "mp-price", "content": "Rp 115.000", "fontFamily": "IBM Plex Mono", "fontSize": 44, "fontWeight": 700, "letterSpacing": -1.0, "fill": "#9A3412" }
      ]
    }
  ]
}
```
