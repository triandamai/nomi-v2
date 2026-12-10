# Gold Exemplar: Dark-Mode Developer / SaaS Dashboard (1440px)

Key traits to imitate: True neutral obsidian (`#09090B` -> `#141416` -> `#1C1C20`), zero neon buttons or glowing badges, 1px `#FFFFFF14` hairlines, crisp `IBM Plex Mono` KPIs with >= 2.2x scale jump, semantic status text only (`#4ADE80`, `#F87171`).

```json
{
  "type": "frame",
  "id": "layar-overview-dark",
  "name": "Observability Overview - Dark",
  "x": 420,
  "y": 0,
  "width": 1440,
  "height": 900,
  "layout": "horizontal",
  "theme": { "theme": "dark" },
  "fill": "$color-background",
  "children": [
    {
      "type": "frame",
      "id": "sidebar-nav",
      "width": 232,
      "height": "fill_container",
      "layout": "vertical",
      "gap": 8,
      "padding": [24, 16, 24, 16],
      "fill": "$color-card",
      "stroke": { "align": "inside", "thickness": { "right": 1 }, "fill": "$color-border" },
      "children": [
        { "type": "text", "id": "brand-wordmark", "content": "Layar · prod-jkt", "fontFamily": "$font-heading", "fontSize": 16, "fontWeight": 700, "fill": "$color-foreground" },
        { "type": "frame", "id": "nav-overview", "width": "fill_container", "height": 36, "padding": [0, 12], "cornerRadius": 8, "fill": "$color-muted", "alignItems": "center", "children": [{ "type": "text", "id": "nav-overview-txt", "content": "Overview", "fontSize": 14, "fontWeight": 600, "fill": "$color-foreground" }] },
        { "type": "frame", "id": "nav-logs", "width": "fill_container", "height": 36, "padding": [0, 12], "alignItems": "center", "children": [{ "type": "text", "id": "nav-logs-txt", "content": "Live Logs", "fontSize": 14, "fill": "$color-muted-foreground" }] },
        { "type": "frame", "id": "nav-billing", "width": "fill_container", "height": 36, "padding": [0, 12], "alignItems": "center", "children": [{ "type": "text", "id": "nav-billing-txt", "content": "API Billing", "fontSize": 14, "fill": "$color-muted-foreground" }] }
      ]
    },
    {
      "type": "frame",
      "id": "main-pane",
      "width": "fill_container",
      "height": "fill_container",
      "layout": "vertical",
      "gap": 28,
      "padding": [32, 40, 40, 40],
      "children": [
        {
          "type": "frame",
          "id": "top-bar",
          "width": "fill_container",
          "layout": "horizontal",
          "justifyContent": "space-between",
          "alignItems": "center",
          "children": [
            { "type": "text", "id": "page-h1", "content": "API Observability", "fontFamily": "$font-heading", "fontSize": 34, "fontWeight": 600, "letterSpacing": -0.9, "fill": "$color-foreground" },
            { "type": "ref", "id": "deploy-cta", "ref": "button-primary", "descendants": { "button-label": { "content": "New Deployment" } } }
          ]
        },
        {
          "type": "frame",
          "id": "kpi-strip",
          "width": "fill_container",
          "layout": "horizontal",
          "gap": 16,
          "children": [
            {
              "type": "frame",
              "id": "kpi-p95",
              "width": "fill_container",
              "layout": "vertical",
              "gap": 8,
              "padding": 22,
              "cornerRadius": 12,
              "fill": "$color-card",
              "children": [
                { "type": "text", "id": "kpi-p95-lbl", "content": "P95 LATENCY", "fontSize": 11, "fontWeight": 600, "letterSpacing": 0.9, "fill": "$color-muted-foreground" },
                { "type": "text", "id": "kpi-p95-val", "content": "42 ms", "fontFamily": "$font-mono", "fontSize": 36, "fontWeight": 700, "letterSpacing": -1.0, "fill": "$color-foreground" },
                { "type": "text", "id": "kpi-p95-delta", "content": "-11 ms vs yesterday", "fontSize": 13, "fontWeight": 500, "fill": "$color-success" }
              ]
            },
            {
              "type": "frame",
              "id": "kpi-err",
              "width": "fill_container",
              "layout": "vertical",
              "gap": 8,
              "padding": 22,
              "cornerRadius": 12,
              "fill": "$color-card",
              "children": [
                { "type": "text", "id": "kpi-err-lbl", "content": "ERROR RATE", "fontSize": 11, "fontWeight": 600, "letterSpacing": 0.9, "fill": "$color-muted-foreground" },
                { "type": "text", "id": "kpi-err-val", "content": "0.08%", "fontFamily": "$font-mono", "fontSize": 36, "fontWeight": 700, "letterSpacing": -1.0, "fill": "$color-foreground" },
                { "type": "text", "id": "kpi-err-delta", "content": "3 spikes in jkt-edge-2", "fontSize": 13, "fontWeight": 500, "fill": "$color-destructive" }
              ]
            }
          ]
        }
      ]
    }
  ]
}
```
