# Gold Asset Exemplar: Social Feature Launch Card (1600x900)

Key traits: `1600x900`, true neutral obsidian `#09090B`, subtle 1px surface UI preview panel on right, sharp `76px` Space Grotesk headline on left, zero neon glow.

```json
{
  "type": "frame",
  "id": "launch-card-16x9",
  "name": "Feature Launch Card - 16:9",
  "x": 0,
  "y": 0,
  "width": 1600,
  "height": 900,
  "layout": "horizontal",
  "gap": 64,
  "padding": 84,
  "alignItems": "center",
  "fill": "#09090B",
  "children": [
    {
      "type": "frame",
      "id": "lc-copy",
      "width": 740,
      "layout": "vertical",
      "gap": 24,
      "children": [
        { "type": "text", "id": "lc-kicker", "content": "NOMI · FULL OWNERSHIP", "fontFamily": "IBM Plex Mono", "fontSize": 20, "fontWeight": 600, "letterSpacing": 1.8, "fill": "#A1A1AA" },
        { "type": "text", "id": "lc-h1", "content": "Export Your Full Repo Anytime.", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "Space Grotesk", "fontSize": 78, "fontWeight": 600, "lineHeight": 1.04, "letterSpacing": -2.2, "fill": "#FAFAFA" },
        { "type": "text", "id": "lc-sub", "content": "Zero lock-in. Clean Git repository, database schema, and deploy config ready to run anywhere.", "width": 620, "textGrowth": "fixed-width", "fontFamily": "Plus Jakarta Sans", "fontSize": 26, "lineHeight": 1.5, "fill": "#A1A1AA" }
      ]
    },
    {
      "type": "frame",
      "id": "lc-preview",
      "width": "fill_container",
      "height": 580,
      "layout": "vertical",
      "gap": 18,
      "padding": 36,
      "cornerRadius": 18,
      "fill": "#141416",
      "stroke": { "align": "inside", "thickness": 1, "fill": "#FFFFFF1C" },
      "children": [
        { "type": "text", "id": "lc-file", "content": "git clone kopi-teduh-pos.git", "fontFamily": "IBM Plex Mono", "fontSize": 22, "fontWeight": 600, "fill": "#FAFAFA" },
        { "type": "text", "id": "lc-tree", "content": "src/routes/\nmigrations/001_init.sql\nDockerfile\nREADME.md", "width": "fill_container", "textGrowth": "fixed-width", "fontFamily": "IBM Plex Mono", "fontSize": 22, "lineHeight": 1.8, "fill": "#A1A1AA" }
      ]
    }
  ]
}
```
