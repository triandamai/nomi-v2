# Gold Asset Exemplar: Instagram 4:5 Carousel Cover + Content Slide (1080x1350)

Key traits: `1080x1350`, `72px` margin, full-bleed photo + bottom scrim on Slide 1, warm editorial paper with numbered rules (`01`, `02`, `03`) on Slide 2, crisp `01 / 03` counter.

```json
{
  "type": "frame",
  "id": "ig-slide-1",
  "name": "Slide 01 - Cover",
  "x": 0,
  "y": 0,
  "width": 1080,
  "height": 1350,
  "layout": "vertical",
  "justifyContent": "space-between",
  "padding": 72,
  "fill": [
    { "type": "image", "src": "_images/v60-manual-brew.jpg" },
    { "type": "linear", "angle": 180, "stops": [{ "offset": 0, "color": "#14121022" }, { "offset": 0.55, "color": "#14121044" }, { "offset": 1, "color": "#141210D9" }] }
  ],
  "children": [
    {
      "type": "frame",
      "id": "ig1-top",
      "width": "fill_container",
      "layout": "horizontal",
      "justifyContent": "space-between",
      "children": [
        { "type": "text", "id": "ig1-brand", "content": "KOPI TEDUH · BANDUNG", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "letterSpacing": 1.6, "fill": "#FAF7F2" },
        { "type": "text", "id": "ig1-idx", "content": "01 / 03", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "fill": "#FAF7F2" }
      ]
    },
    {
      "type": "frame",
      "id": "ig1-bottom",
      "width": "fill_container",
      "layout": "vertical",
      "gap": 24,
      "children": [
        { "type": "text", "id": "ig1-h1", "content": "Kenapa Kopi Manual Brew Rasanya Lebih Bersih?", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Fraunces", "fontSize": 84, "fontWeight": 500, "lineHeight": 1.05, "letterSpacing": -1.8, "fill": "#FAF7F2" },
        { "type": "text", "id": "ig1-sub", "content": "3 variabel kecil yang menentukan manis dan kejernihan rasa di cangkir.", "width": 780, "textGrowth": "fixed-width", "fontFamily": "Plus Jakarta Sans", "fontSize": 28, "lineHeight": 1.45, "fill": "#E5DCCF" }
      ]
    }
  ]
}
```
