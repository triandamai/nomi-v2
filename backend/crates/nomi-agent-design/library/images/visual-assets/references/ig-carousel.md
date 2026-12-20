# Gold Asset Exemplar: Instagram 4:5 Carousel Cover + Closing CTA Slide (`1080x1350`)

Key traits:
- `1080x1350`, `72px` margin on every slide.
- **NEVER ship a bare photo slide with zero headline or CTA copy.** ALWAYS put the full-bleed photo + dark linear scrim in the slide frame's `fill` array (`[{"type":"image","src":"_images/..."},{"type":"linear",...}]`), NEVER as a separate child rectangle sitting on top of text.
- **Slide 1 (Cover):** Bold display hook (`76-84px`; serif `Fraunces` only when brand identity supplies it or requested) + concise subtitle + top brand/counter bar (`1 / 3`) over full-bleed photo + bottom dark scrim.
- **Slide 2 (Value/Breakdown):** Warm editorial paper (`#FAF7F2`) with crisp hairline rows — strong contrast, zero card borders, no decorative `01/02` chrome.
- **Slide 3 (Closing CTA):** Full-bleed photo + rich dark scrim carrying a clear visit/order CTA headline, street address, opening hours, and single high-contrast CTA pill (`3 / 3`).

```json
[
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
      { "type": "linear", "angle": 180, "stops": [{ "offset": 0, "color": "#14121044" }, { "offset": 0.45, "color": "#14121066" }, { "offset": 1, "color": "#141210E6" }] }
    ],
    "children": [
      {
        "type": "frame",
        "id": "ig1-top",
        "width": "fill_container",
        "layout": "horizontal",
        "justifyContent": "space-between",
        "children": [
          { "type": "text", "id": "ig1-brand", "content": "Kopi Teduh · Bandung", "fontFamily": "Plus Jakarta Sans", "fontSize": 22, "fontWeight": 600, "fill": "#FAF7F2" },
          { "type": "text", "id": "ig1-idx", "content": "1 / 3", "fontFamily": "IBM Plex Mono", "fontSize": 22, "fontWeight": 600, "tabularNums": true, "fill": "#FAF7F2" }
        ]
      },
      {
        "type": "frame",
        "id": "ig1-bottom",
        "width": "fill_container",
        "layout": "vertical",
        "gap": 24,
        "children": [
          { "type": "text", "id": "ig1-h1", "content": "Kenapa Kopi Manual Brew Rasanya Lebih Bersih?", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Fraunces", "fontSize": 80, "fontWeight": 500, "lineHeight": 1.05, "letterSpacing": -1.6, "fill": "#FAF7F2" },
          { "type": "text", "id": "ig1-sub", "content": "3 variabel kecil yang menentukan manis dan kejernihan rasa di cangkir.", "width": 780, "textGrowth": "fixed-width", "fontFamily": "Plus Jakarta Sans", "fontSize": 28, "lineHeight": 1.45, "fill": "#E5DCCF" }
        ]
      }
    ]
  },
  {
    "type": "frame",
    "id": "ig-slide-3",
    "name": "Slide 03 - Closing CTA",
    "x": 2320,
    "y": 0,
    "width": 1080,
    "height": 1350,
    "layout": "vertical",
    "justifyContent": "space-between",
    "padding": 72,
    "fill": [
      { "type": "image", "src": "_images/barista-serving-v60.jpg" },
      { "type": "linear", "angle": 180, "stops": [{ "offset": 0, "color": "#14121044" }, { "offset": 0.4, "color": "#14121077" }, { "offset": 1, "color": "#141210EB" }] }
    ],
    "children": [
      {
        "type": "frame",
        "id": "ig3-top",
        "width": "fill_container",
        "layout": "horizontal",
        "justifyContent": "space-between",
        "children": [
          { "type": "text", "id": "ig3-brand", "content": "Kopi Teduh · Bandung", "fontFamily": "Plus Jakarta Sans", "fontSize": 22, "fontWeight": 600, "fill": "#FAF7F2" },
          { "type": "text", "id": "ig3-idx", "content": "3 / 3", "fontFamily": "IBM Plex Mono", "fontSize": 22, "fontWeight": 600, "tabularNums": true, "fill": "#FAF7F2" }
        ]
      },
      {
        "type": "frame",
        "id": "ig3-bottom",
        "width": "fill_container",
        "layout": "vertical",
        "gap": 28,
        "children": [
          { "type": "text", "id": "ig3-h1", "content": "Cicipi Seduhan Hari Ini di Braga.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Fraunces", "fontSize": 76, "fontWeight": 500, "lineHeight": 1.06, "letterSpacing": -1.4, "fill": "#FAF7F2" },
          { "type": "text", "id": "ig3-meta", "content": "Jl. Braga No. 42, Bandung · Buka setiap hari 07.00 - 22.00 WIB", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Plus Jakarta Sans", "fontSize": 28, "lineHeight": 1.45, "fill": "#E5DCCF" },
          {
            "type": "frame",
            "id": "ig3-cta",
            "layout": "horizontal",
            "padding": [20, 36],
            "cornerRadius": 999,
            "fill": "#E07A47",
            "children": [
              { "type": "text", "id": "ig3-cta-txt", "content": "Mampir ke bar manual brew", "fontFamily": "Plus Jakarta Sans", "fontSize": 28, "fontWeight": 600, "fill": "#FAF7F2" }
            ]
          }
        ]
      }
    ]
  }
]
```
