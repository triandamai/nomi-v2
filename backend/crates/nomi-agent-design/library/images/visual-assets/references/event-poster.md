# Gold Asset Exemplar: Swiss Editorial Event Poster (1080x1440)

Key traits: `1080x1440`, crisp warm off-white `#F4EFE6`, oversized `104px` tight headline, disciplined 2px horizontal rules, unmistakable date/time/venue block in `IBM Plex Mono`, zero cluttered icons.

```json
{
  "type": "frame",
  "id": "event-poster-main",
  "name": "Event Poster - 3:4",
  "x": 0,
  "y": 0,
  "width": 1080,
  "height": 1440,
  "layout": "vertical",
  "justifyContent": "space-between",
  "padding": 80,
  "fill": "#F4EFE6",
  "children": [
    {
      "type": "frame",
      "id": "poster-top",
      "width": "fill_container",
      "layout": "vertical",
      "gap": 32,
      "children": [
        {
          "type": "frame",
          "id": "poster-meta",
          "width": "fill_container",
          "padding": [0, 0, 20, 0],
          "layout": "horizontal",
          "justifyContent": "space-between",
          "stroke": { "align": "inside", "thickness": { "bottom": 2 }, "fill": "#111111" },
          "children": [
            { "type": "text", "id": "meta-ed", "content": "EDITION 04 · JAKARTA", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "fill": "#111111" },
            { "type": "text", "id": "meta-free", "content": "FREE RSVP · LIMITED 80 SEATS", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "fill": "#C81E1E" }
          ]
        },
        { "type": "text", "id": "poster-h1", "content": "Jakarta Design & Builders Night.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Space Grotesk", "fontSize": 104, "fontWeight": 700, "lineHeight": 0.98, "letterSpacing": -3.0, "fill": "#111111" }
      ]
    },
    { "type": "rectangle", "id": "poster-visual", "width": "fill_container", "height": 540, "cornerRadius": 6, "fill": { "type": "image", "src": "_images/mbloc-design-night.jpg" } },
    {
      "type": "frame",
      "id": "poster-footer",
      "width": "fill_container",
      "padding": [28, 0, 0, 0],
      "layout": "horizontal",
      "justifyContent": "space-between",
      "alignItems": "end",
      "stroke": { "align": "inside", "thickness": { "top": 2 }, "fill": "#111111" },
      "children": [
        {
          "type": "frame",
          "id": "poster-when",
          "layout": "vertical",
          "gap": 8,
          "children": [
            { "type": "text", "id": "when-date", "content": "Sabtu, 26 Jul 2026 · 18.30 WIB", "fontFamily": "IBM Plex Mono", "fontSize": 26, "fontWeight": 600, "fill": "#111111" },
            { "type": "text", "id": "when-place", "content": "Creative Hall, M Bloc Space · Blok M", "fontFamily": "Plus Jakarta Sans", "fontSize": 24, "fill": "#404040" }
          ]
        },
        { "type": "text", "id": "when-rsvp", "content": "nomi.build/night", "fontFamily": "IBM Plex Mono", "fontSize": 26, "fontWeight": 700, "fill": "#C81E1E" }
      ]
    }
  ]
}
```
