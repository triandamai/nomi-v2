# Typography, Wrapping & Spatial Layout (DS v4 Craft)

Distilled from Nomi's `better-typography`, `better-layout`, and `nomi-interface-craft` skills for `.pen`, decks, and web interfaces.

## 1. Type Scale, Rhythm & Numbers
- **Fewer fonts, sizes, and weights:** Stick to 1-2 loaded font families and at most `5-6` semantic steps (`display`, `heading`, `subheading`, `body`, `ui`, `caption`). Nothing people must read drops below `12px` (`15-16px` minimum for mobile body and inputs).
- **Line-height by role:** Display `1.05-1.15`, section headings `1.2-1.3`, UI labels `1.25-1.35`, body prose `1.45-1.6`.
- **Letter-spacing by size:** Tighten tracking on large display headings (`-0.02em` to `-0.04em`), keep body at `0`, and widen uppercase micro-labels slightly (`+0.04em` to `+0.08em`) — keep authored copy in sentence case and apply caps deliberately only to short metadata.
- **Tabular numbers everywhere values compare or change:** Always apply `tabularNums: true` (`font-variant-numeric: tabular-nums`) on currency (`Rp 4.250.000`), deltas (`+ Rp 150.000`), timestamps, OTP slots, step counters (`2 dari 5`), KPI tiles, and tables.
- **Deliberate wrapping & zero collisions:**
  - Cap prose line length at `45-75` characters.
  - On `.pen` frames, EVERY multi-word text node inside a bounded container MUST set `textGrowth: "fixed-width"` and explicit/fill width so text wraps inside its parent instead of bleeding horizontally.
  - Never lock a wrapping text node to a single-line fixed height; let auto-layout frames expand vertically around wrapped lines (`height: "fit_content"`).
  - Reserve `20-30%` extra width for Indonesian and translated UI labels so buttons, tabs, and metric headers never collide or truncate awkwardly.

## 2. Grouping, Alignment & Screen Budgets
- **Group with space, not lines:** Make the gap *between* unrelated sections `2x-3x` larger than the gap *inside* a group (`24-32px` section gap vs `8-12px` item gap). Remove horizontal dividers whenever whitespace already communicates the boundary.
- **Align to shared edges:** Keep a consistent left/right content margin (`16-20px` mobile, `24-48px` desktop) across every section. In lists and ledgers (e.g., transaction history, POS cart), keep merchant/item info left-aligned in a `fill_container` column and currency amounts strictly right-aligned in a consistent right column.
- **Keep controls distinct from content:** Inset interactive buttons cleanly from container edges; borderless text/icon controls need extra hit-area clearance (`>= 8px` gap from neighbors).
- **Hint at scrollable content cleanly without slicing text:** If a mobile feed continues below the fold, end cleanly above the bottom tab bar with generous bottom padding — never let a fixed tab bar slice the middle of a transaction row or button label.
- **Content bleeds, controls float:** Full-bleed photos/cards can touch container edges, while navigation bars, FABs, and primary actions sit cleanly inside safe margins with clear separation.
