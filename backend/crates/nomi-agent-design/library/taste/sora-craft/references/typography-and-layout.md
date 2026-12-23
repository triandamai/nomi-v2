# Typography, Wrapping & Spatial Layout (Taste 2.6 + DS v4 Craft)

Distilled from Taste Skill 2.6.0 (`Leonxlnx/taste-skill`), Nomi's `better-typography`, `better-layout`, and `nomi-interface-craft` skills for `.pen`, decks, and web interfaces.

## 1. Type Scale, Width-First Fitting & Clearance
- **Fewer fonts, sizes, and weights:** Stick to 1–2 loaded font families and at most `5–6` semantic steps (`display`, `heading`, `subheading`, `body`, `ui`, `caption`). A serif is right when the brand or the idea asks for it. Nothing people must read drops below `12px` (`15–16px` minimum for mobile body and inputs).
- **Adjust width and line breaks before tightening tracking:** When a headline or label feels too wide, adjust container width (`max-width` / `width`) and intentional line breaks **first**—never crush letter-spacing just to cram oversized words onto one line. Tighten display tracking gently (`-0.02em` to `-0.03em`) only after line breaks read cleanly; keep body tracking at `0`.
- **Check accents, descenders, and line-height gaps:** Inspect stacked display lines, diacritics, and ascenders/descenders (`g`, `j`, `p`, `q`, `y`) so tight display leading (`1.0–1.1`) never collides across lines or clips inside `overflow: hidden` / tight padding boxes.
- **Role-based line height:** Display `1.0–1.1`, section headings `1.2–1.3`, UI labels `1.25–1.35`, body prose `1.45–1.6`.
- **Sentence case & no uppercase mono chrome:** Keep authored headings, nav, and labels in sentence case. Leave out uppercase monospace eyebrow labels (`01 // SYSTEM`) and accent italics unless the idea asks for them, and always inside product screens.
- **Tabular numbers everywhere values compare or change:** Always apply `tabularNums: true` (`font-variant-numeric: tabular-nums`) on currency (`Rp 4.250.000`), deltas (`+ Rp 150.000`), timestamps, OTP slots, step counters (`2 dari 5`), KPI tiles, and tables.

## 2. Navigation, Grouping & 320px Large-Font Reflow
- **~16px native-spacing navigation:** Set top-level navigation links near `16px` (`15–16px`) at natural font letter-spacing so menus read effortlessly without looking microscopic or artificially spaced. Keep the `brand` wordmark outside the collapsible menu trigger when folding crowded links at narrow widths.
- **Quarter-size scattered-copy check:** Zoom out / inspect the layout at quarter size (`25%`). If copy reads as scattered orphan snippets floating across unrelated boxes, regroup related labels, values, and units into fewer, tighter clusters before styling. Verify exact type, crops, and wording back at full size.
- **320px and large-font reflow:** Every mobile layout (`393px` primary) MUST still reflow cleanly down to `320px` width and larger text sizes without horizontal overflow, clipped buttons, squashed avatars, or colliding label/value columns.
- **Reserve translation room:** Leave `20–30%` extra horizontal room for Bahasa Indonesia and localized UI labels so buttons, tabs, and metric headers never collide or truncate awkwardly.
- **Deliberate `.pen` wrapping & zero collisions:**
  - Cap prose line length at `45–75` characters.
  - On `.pen` frames, EVERY multi-word text node inside a bounded container MUST set `textGrowth: "fixed-width"` and explicit or `fill_container` width so text wraps inside its parent instead of bleeding horizontally.
  - Never lock a wrapping text node to a single-line fixed height; let auto-layout frames expand vertically around wrapped lines (`height: "fit_content"`).

## 3. Spatial Rhythm, Edges & Scroll Budgets
- **Space by relationship:** A scale only lists the numbers you may use; it never says which one. For any two neighbours, ask these in order and stop at the first yes:

  | Relationship | Gap |
  |---|---|
  | Two parts of one fact (a title and its line, an amount and its unit) | `2` |
  | One labels the other (a field label and its field, an icon and its text) | `4` |
  | Siblings in one group (list rows, chips, buttons side by side) | `8` |
  | Different groups | `16` |
  | Different sections | `24` |
  | Different regions of the page | `40`, or `64` on a phone and `96` on desktop for public pages |

  - **Containers:** card `16`, dialog `24`, large dialog `32`. Blocks inside a container sit as far apart as its padding.
  - **Never pick a value between two steps** because it looks a little better on one screen: the same relationship must look the same on every screen.
  - **What keeps its own size:** padding inside buttons, chips and inputs, page margins, and links that are only text side by side (`24`, so they read as separate).
  - **Check before saving:** list the gaps you used. Each one is a step above, and the same relationship never has two values.
- **Group with space, not lines:** Remove horizontal dividers whenever whitespace already communicates the boundary.
- **Align to shared edges & optical centers:** Keep consistent left/right content margins (`16–20px` mobile, `24–48px` desktop) across every section. In ledgers, catalogs, and cart rows, keep item text left-aligned in a `fill_container` column (with consistent left padding across selected and unselected rows so titles stay on one vertical line) and currency amounts pinned flush right (`textAlign: "right"`, `space-between`, `gap: 16`, `tabularNums: true`). Vertically center adjacent primary CTA pills and secondary text links along the same horizontal midline, and keep Taste 2.6 subskill discipline (`operations`: show both sides of slot moves & recompute rates from filtered counts; `data-picture`: direct end labels over legends; `photographic`: one light across a photo set, leave quiet area for type).
- **Pair controls with what they change:** Place filters, toggles, and choice previews directly beside or above the results/totals they govern so edits show immediate visual effects.
- **Carry a subject & vary distance:** On multi-section sites, carry one anchor subject across sections and shift visual scale midway (and change camera distance on project two in portfolios).
- **Clean scroll clearance:** End scrollable mobile feeds cleanly above bottom tab bars or raised FABs (`>= 24px` extra clearance) so fixed chrome never slices the middle of a row or covers an action button.
