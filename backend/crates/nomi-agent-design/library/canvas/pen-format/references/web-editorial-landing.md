# Gold Exemplar: Editorial Product / Cafe Website (1440px)

Key traits to imitate: Warm paper ground (`#FAF7F2`), generous `72px` margins and `64px` section gaps, `56px` display headline (`3.5x` body; use serif `Fraunces` only when supplied by brand identity or requested), zero card borders, full-bleed bespoke `_images/` photography with subtle scrim when needed, clean 4-link navigation (`16px` links, no eyebrow kicker, price kept below the action).

```json
{
  "type": "frame",
  "id": "senja-landing-desktop",
  "name": "Home - Desktop",
  "x": 420,
  "y": 0,
  "width": 1440,
  "height": "fit_content",
  "layout": "vertical",
  "gap": 64,
  "padding": [32, 72, 88, 72],
  "theme": { "theme": "light" },
  "fill": "$color-background",
  "children": [
    {
      "type": "frame",
      "id": "top-nav",
      "width": "fill_container",
      "height": 48,
      "layout": "horizontal",
      "justifyContent": "space-between",
      "alignItems": "center",
      "children": [
        { "type": "text", "id": "nav-logo", "content": "Senja Roastery", "fontFamily": "$font-heading", "fontSize": 22, "fontWeight": 600, "fill": "$color-foreground" },
        {
          "type": "frame",
          "id": "nav-links",
          "layout": "horizontal",
          "gap": 32,
          "alignItems": "center",
          "children": [
            { "type": "text", "id": "lnk-beans", "content": "Biji Kopi", "fontSize": 16, "fill": "$color-muted-foreground" },
            { "type": "text", "id": "lnk-story", "content": "Cerita Kami", "fontSize": 16, "fill": "$color-muted-foreground" },
            { "type": "text", "id": "lnk-visit", "content": "Kemang", "fontSize": 16, "fill": "$color-muted-foreground" },
            { "type": "ref", "id": "nav-book", "ref": "button-primary", "descendants": { "button-label": { "content": "Reservasi Cupping" } } }
          ]
        }
      ]
    },
    {
      "type": "frame",
      "id": "hero-split",
      "width": "fill_container",
      "layout": "horizontal",
      "gap": 64,
      "alignItems": "center",
      "children": [
        {
          "type": "frame",
          "id": "hero-copy",
          "width": "fill_container",
          "layout": "vertical",
          "gap": 24,
          "children": [
            { "type": "text", "id": "hero-h1", "content": "Kopi single-origin Nusantara, disangrai kecil tiap Kamis.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "$font-heading", "fontSize": 56, "fontWeight": 500, "lineHeight": 1.06, "letterSpacing": -1.4, "fill": "$color-foreground" },
            { "type": "text", "id": "hero-sub", "content": "Ruang seduh di Kemang, Jakarta Selatan. Cicipi panen terbaru Gayo, Flores Manggarai, dan Kintamani atau pesan biji segar ke rumah.", "width": 520, "textGrowth": "fixed-width", "fontSize": 16, "lineHeight": 1.6, "fill": "$color-muted-foreground" },
            {
              "type": "frame",
              "id": "hero-actions",
              "layout": "horizontal",
              "gap": 16,
              "alignItems": "center",
              "children": [
                { "type": "ref", "id": "hero-cta", "ref": "button-primary", "descendants": { "button-label": { "content": "Pesan biji kopi" } } },
                { "type": "text", "id": "hero-note", "content": "Mulai Rp 115.000 / 250g", "fontFamily": "$font-mono", "fontSize": 14, "tabularNums": true, "fill": "$color-muted-foreground" }
              ]
            }
          ]
        },
        { "type": "rectangle", "id": "hero-photo", "width": 560, "height": 580, "cornerRadius": 16, "fill": { "type": "image", "src": "_images/senja-roastery-pour.jpg" } }
      ]
    }
  ]
}
```
