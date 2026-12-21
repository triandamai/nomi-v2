# Gold Exemplar: Consumer Mobile App (390px, Indonesian Fintech)

Key traits to imitate: `390px` width, `20px` outer margins, >= `16px` body text, >= `48px` tap targets, bold `38px` balance focal point, hairline participant rows with clear status text, single sticky primary action at bottom.

```json
{
  "type": "frame",
  "id": "patungan-split-mobile",
  "name": "Split Bill Detail - Mobile",
  "x": 420,
  "y": 0,
  "width": 390,
  "height": 844,
  "layout": "vertical",
  "justifyContent": "space-between",
  "padding": [56, 20, 32, 20],
  "theme": { "theme": "light" },
  "fill": "$color-background",
  "children": [
    {
      "type": "frame",
      "id": "mobile-body",
      "width": "fill_container",
      "layout": "vertical",
      "gap": 24,
      "children": [
        {
          "type": "frame",
          "id": "bill-hero",
          "width": "fill_container",
          "layout": "vertical",
          "gap": 6,
          "padding": 20,
          "cornerRadius": 16,
          "fill": "$color-card",
          "children": [
            { "type": "text", "id": "bill-meta", "content": "Makan malam Blok M · 26 Jul 2026", "fontSize": 12, "fontWeight": 500, "fill": "$color-muted-foreground" },
            { "type": "text", "id": "bill-total", "content": "Rp 486.000", "fontFamily": "$font-mono", "fontSize": 38, "fontWeight": 700, "letterSpacing": -1.1, "tabularNums": true, "fill": "$color-foreground" },
            { "type": "text", "id": "bill-progress", "content": "3 dari 4 orang sudah lunas (Rp 364.500)", "width": "fill_container", "textGrowth": "fixed-width", "fontSize": 16, "lineHeight": 1.45, "fill": "$color-muted-foreground" }
          ]
        },
        {
          "type": "frame",
          "id": "member-list",
          "width": "fill_container",
          "layout": "vertical",
          "children": [
            {
              "type": "frame",
              "id": "member-budi",
              "width": "fill_container",
              "height": 60,
              "layout": "horizontal",
              "justifyContent": "space-between",
              "alignItems": "center",
              "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$color-border" },
              "children": [
                { "type": "text", "id": "budi-name", "content": "Budi Santoso", "fontSize": 16, "fontWeight": 600, "fill": "$color-foreground" },
                { "type": "text", "id": "budi-status", "content": "Lunas · Rp 121.500", "fontFamily": "$font-mono", "fontSize": 14, "fontWeight": 600, "tabularNums": true, "fill": "$color-success" }
              ]
            },
            {
              "type": "frame",
              "id": "member-dimas",
              "width": "fill_container",
              "height": 60,
              "layout": "horizontal",
              "justifyContent": "space-between",
              "alignItems": "center",
              "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "$color-border" },
              "children": [
                { "type": "text", "id": "dimas-name", "content": "Dimas Pratama", "fontSize": 16, "fontWeight": 600, "fill": "$color-foreground" },
                { "type": "text", "id": "dimas-status", "content": "Belum · Rp 121.500", "fontFamily": "$font-mono", "fontSize": 14, "fontWeight": 600, "tabularNums": true, "fill": "$color-warning" }
              ]
            }
          ]
        }
      ]
    },
    { "type": "ref", "id": "remind-cta", "ref": "button-primary", "width": "fill_container", "height": 52, "descendants": { "button-label": { "content": "Kirim Pengingat WhatsApp" } } }
  ]
}
```
