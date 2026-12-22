---
name: attention-to-detail
description: >-
  Pixel-level interface craft and seam-hygiene gate for Nomi. Enforces zero-gap hairline
  T-junctions, flush split-pane dividers, unobstructed container borders, elimination of
  orphan dividers and double borders, strict deletion of redundant titles and filler
  descriptions, zero uppercase eyebrows or bold >=600 weights, single-action discipline,
  0px cross-route chrome parity, and mandatory 2x zoomed seam inspection in Dark and Light
  modes. Use alongside final-visual-gate before finishing any UI change.
---

# Attention to Detail (Pixel-Level Craft & Seam Hygiene)

Software feels extraordinary or sloppy in the **1–4px details** most people stop looking at once a layout "roughly works": a hairline stopping 1px short of a corner, a 4px dead channel beside a split divider, an orphan vertical line hanging above a full-width panel, a title repeated twice in 40px, or a filler subtitle repeating the project name already shown in the topbar.

Run this skill on **every** UI change alongside `final-visual-gate` and `.agents/rules/nomi-minimal-taste.md`.

---

## 1. Hairlines, Seams & T-Junction Continuity (0.0px Tolerance)

Every intersecting horizontal and vertical `1px` border must meet flush at **0.0px gap, 0.0px step, and 0.0px overhang**.

1. **Never pair `border: 1px solid transparent` with an outer `box-shadow: 0 0 0 1px ...` ring on a structural frame (`.as-stage`, cards, panels):**
   - `border: 1px solid transparent` creates an invisible **1px moat** between the outer ring and every child touching the frame perimeter, disconnecting every internal topbar, header, and split hairline by 1px (2px on Retina).
   - Use `border: 0` with `box-shadow: var(--nv-panel-shadow)` (and `@media (forced-colors: active) { border: 1px solid CanvasText; }` for High Contrast), or a real `border: 1px solid var(--nv-border)` without a duplicate outer ring.
2. **Never let children paint over a container's `border-bottom` / `border-top`:**
   - When a header has fixed `height: 52px` and `border-bottom: 1px solid var(--nv-border)`, its inner content height is `51px`.
   - Always set `box-sizing: border-box` and `grid-template-rows: minmax(0, 1fr)` (and `min-height: 0` on flush children like `.pb-desk`) so opaque child backgrounds stop at `51px` and never overwrite the `1px` hairline.
3. **Zero dead channels beside split dividers:**
   - A resize divider must occupy **only its `1px` hairline** in layout flow (`width: 1px`), with an expanded invisible drag hit-target (`::before` with `inset-inline: -4px; cursor: col-resize; z-index: 6`).
   - Never give `.sp-divider` a layout `width: 5px` with `border-inline-start: 1px`, which leaves a 4px empty channel between the hairline and the adjacent pane (`Preview`, `Code`, `Design`, `Database`).
4. **Zero orphan dividers when a split collapses:**
   - When a split pane collapses (e.g., `chatOpen === false` / `data-chat-open="false"`), remove the topbar's matching vertical `border-inline-end`, switch the grid to `auto minmax(0, 1fr)`, and unify the topbar background so no hanging vertical line or two-tone step floats above a full-width panel.
5. **Exact 0px co-linear split alignment:**
   - When a split pane is open, the topbar seam (`leftCell.right`) and body divider (`divider.left + 1`) must align within `<= 0.5px` across initial render, resize, and hover/drag highlight.
6. **Clean border-radius nesting:**
   - Inner radius = `outer radius - padding`, or `0` when flush against a straight hairline clipped by `overflow: hidden`.

---

## 2. Radical Copy & Title Simplicity (Zero Redundancy)

Apply `.agents/rules/nomi-minimal-taste.md` ruthlessly to every screen, panel, and dialog:

1. **One title per view — never repeat it:**
   - If the shell header (`.ws-inline-head` or `<Dialog title>`) already displays `Skills`, `Personalize`, `Roadmap`, or `Email`, the panel body **must never** render a second `<h2>Skills</h2>` or `<h2>Personalize</h2>` directly beneath it.
2. **Delete context-echo subtitles:**
   - Never print the project/app name (`warung-kopi-menu`) as a subtitle inside a workspace panel header when the topbar and left rail already display it right next to it.
3. **Delete filler explanatory sentences:**
   - Cut generic descriptions (`"Every version is saved…"`, `"Manage your app's basic settings…"`, `"Attach reusable instructions…"`) whenever the title, tabs, or controls already communicate the action.
   - Keep copy only where it conveys **real constraint, status, or consequence** (e.g., billing limits, destructive confirmation, live URL/status, empty-state next step).
4. **Zero uppercase eyebrows & zero `font-weight >= 600`:**
   - Never render `text-transform: uppercase` labels (`FILES`, `GENERAL`, `SETTINGS`) or `font-weight: 600/700/bold` anywhere in product UI. Use `--nv-text-sm/md/lg` (`12/14/18px`) and `--nv-weight-regular` (`400`) / `--nv-weight-medium` (`500`).

---

## 3. Single-Action Discipline & Cross-Route Parity

1. **One control per action:** Never ship two controls that perform the same action on the same screen (e.g., a topbar chat-collapse icon AND an inline `Hide chat` pill).
2. **Exact 0px shared-chrome parity:** Shared shells and navigation (`AppSpine`, `WorkspaceModeSwitch`, topbars, pills) must come from one reusable `$lib/ui/` component and match to `0px` coordinates and dimensions across routes (`/chats`, `/projects`, `/projects/:id`, `/inbox`, `/`).
3. **4px spacing grid everywhere:** Audit `padding`, `gap`, and `margin` to strict multiples of `4px` (`4 / 8 / 12 / 16 / 20 / 24 / 32px`).

---

## 4. Mandatory 2× Zoom Seam Inspection Protocol

Full-page screenshots hide 1–4px seam defects. Before finishing any UI task, run a Playwright `deviceScaleFactor: 2` crop pass in **both Dark and Light modes** and inspect every crop with `read_file`:

1. **Stage top-left & top-right perimeter seams:** Verify `.ws-topbar` and `.ws-inline-head` horizontal hairlines touch `.as-stage`'s outer outline with **0px gap**.
2. **Topbar ↔ Split-divider T-junction (chat open):** Verify the vertical line runs unbroken from the top edge through the topbar bottom hairline down to the bottom edge, and the right pane (`Preview` / `Code`) starts **0px flush** against the hairline.
3. **Collapsed-chat topbar (full-width tool panel open):** Verify zero orphan vertical border, zero two-tone step, single clean header (`[Icon] [Title]` + `[×]`), and zero duplicate inner heading or filler subtitle.
4. **Cross-route spine & rail parity:** Compare `/chats` vs `/projects/:id` at 2× zoom to verify identical icon size, padding, and alignment.

### Automated Geometry Assertions to Add in Tests
- `getComputedStyle(stage).borderTopWidth === '0px'` and `borderLeftWidth === '0px'`
- `topbarLeft.getBoundingClientRect().bottom <= topbar.getBoundingClientRect().bottom - 1`
- `divider.getBoundingClientRect().width === 1` and `Math.abs(trailing.left - divider.right) <= 0.5`
- When chat is collapsed: `getComputedStyle(topbarLeft).borderInlineEndWidth === '0px'`
- Inline panel header has zero redundant subtitle (`.ws-inline-sub === null`) and panel body never duplicates the panel title heading.
