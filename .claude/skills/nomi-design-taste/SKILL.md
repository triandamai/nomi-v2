---
name: nomi-design-taste
description: Nomi's product-owner design taste, layout judgment, mobile gesture feel, surface cleanliness, and marketing/OG craft distilled directly from real visual reviews and Taste Skill 2.6. Read before designing, restyling, or reviewing any Nomi UI screen, mobile drawer/sheet, dialog, card, or brand/OG asset.
---

# Nomi Design Taste & Visual Craft

Concrete design judgments learned directly from iterative visual reviews across Nomi Home, Chat, Crew creation, Mobile navigation, Waitlist, Referrals, Manifesto, Legal, and OG/brand assets, blended with Taste Skill 2.6 opening, copy, restraint, and reflow craft.

**Mandatory workflow rule:** Whenever designing, exploring, restyling, or changing any UI in Nomi, ALWAYS read and apply the repo's design skills first (`nomi-design-taste`, `nomi-interface-craft`, `design-taste-frontend`, `taste-copywriting`, `better-layout`, `better-ui`, `better-writing`, `better-typography`, `bahasa-indonesia-plain`, and `final-visual-gate`). Never improvise ad-hoc layouts or generic dashboard clutter outside Nomi's brand language.

---

## 1. Surfaces, Backgrounds & Shadows

- **Pure white + hairline borders over muddy grey:** On Light mode marketing frames, OG cards, onboarding sheets, and clean surfaces, use pure crisp white (`oklch(1 0 0)` / `--nv-surface`, `#FFFFFF` in static OG assets) separated by subtle hairline borders (`1px solid var(--nv-border)`; `rgba(20, 20, 18, 0.09)` in static OG raster assets only). Never wrap an Aura canvas in a dull grey backdrop — white makes Nomi's soft ambient Aura glow look fresh and luminous.
- **No stark black or glaring white chat bubbles:** User chat bubbles always use soft layered v4 tokens (`--nv-surface-2`, `1px solid var(--nv-border)`, `--nv-text`) — never pure black in Light mode or harsh pure white in Dark mode.
- **No dark scrims, no shrinking, no edge shadows on mobile slide-push drawers:** When a mobile side menu opens (Muse-style), the main screen translates right at full `100%` scale (`scale(1)`), stays bright (zero black overlay dimming it), and carries zero drop shadow along the drawer edge.
- **Clean selection states:** Selected cards, swatches, and chips use Nomi soft emerald accent (`--nv-accent-soft` + `--nv-accent` border), never harsh dark outlines or heavy muddy grey fills.

---

## 2. Minimalism, 3-Second Openings, Anti-Slop & User Perspective

- **3-second public opening (`design-taste-frontend` 2.6):** Make the offer and next step clear in three seconds. Let one subject or typographic idea dominate. Name the subject, add one fact the picture cannot tell you, and use at most one short readable paragraph. Cut slogans and setup questions. Unless requested for a direct decision, move prices with terms, captions, choices, and secondary controls below. Keep text alternatives.
- **Subtract until only the core job remains:** If a screen or card feels crowded, remove secondary copy, extra pills, redundant URLs, or decorative layers before shrinking fonts.
- **2.6 Anti-slop bans:** Use whitespace rather than decorative horizontal rules. Skip invented marks, routine arrows, repeated giant names, accent italics, `01/02` step numbers, eyebrows, uppercase mono labels, generic card trios, badge clusters, preset purple/neon, and decorative neon/purple glow (keep Nomi's intentional Aura halo `--nv-aura-1..5`). Use serif type only for supplied identity or explicit request. Keep icons one-color, keep illustration separate from photography, and match lighting when photos appear.
- **Taste Copywriting 2.6 precision:**
  - Use familiar menus and 2–4 word action-and-object button labels (`Send` must send). Leave price, count, and pitch outside buttons unless they change the action.
  - Keep limits beside actions, state what changed and the smallest fix on error (naming affected items on Retry), and never invent claims, outcomes, timings, commands, requirements, urgency, or proof. Label samples and proposals clearly.
  - Keep who, when, where, price terms, and next steps intact. When counts and rates diverge, explain why, verify the denominator, and round once from raw counts.
- **Zero technical or dashboard clutter on consumer pages:** Keep public editorial pages (`/waitlist`, `/waitlist/verify`, `/manifesto`, `/legal`) on ONE unified `--ps-column` (`680px`) flush with the navbar and footer. Never dump multi-KPI SaaS dashboard cards, monospace URLs/stats, unexplained segmented bars (`Momentum`), stacked badge clusters, or gaming/crypto jargon (`verified invites`, `4/4`, `174M tokens pool`) onto everyday business users. Use warm, plain human language (`friends`, `Want free tokens at launch?`).
- **Dashboard & working-tool restraint (`design-taste-frontend` 2.6):** When a screen *is* a working tool or dashboard, start inside the task. Pair answers with evidence and edits with effects. Group labels, values, and units at reading size. Explain blocked states plainly, and **reconcile totals after filtering** so visible sums match filtered rows.
- **Design from the user's real perspective — never assume opt-in:** On confirmation pages (such as email verification), complete the user's primary goal calmly first (`Email confirmed. You're on the waitlist.` + quiet next links like `Read the manifesto` and `Add to calendar`). Introduce secondary programs (like referral campaigns) clearly below using warm inviting copy (`Want free tokens at launch?`) — never assume the user already joined, never print awkward labels like `"Optional ·"`, and separate sections with generous whitespace rather than horizontal divider lines (`better-layout`).
- **Honest counts & complete lists:** If a section is titled "Top 10", always render all 10 places (`#1`–`#3` spotlight cards + `#4`–`#10` ranked rows, showing calm `Open spot` rows for unfilled places) — never silently stop at 8.
- **Minimal spotlight cards + compact mobile adaptation:** Top-3 cards show only the essentials (bare `<Mascot>` + docked rank badge — never inside a circular box — builder name, friend count, launch reward — no internal dividers, no progress bars, no redundant tier chips). On mobile (`<= 560px`), collapse 3-column spotlight cards into sleek single-row horizontal cards instead of stacking tall vertical boxes.
- **Never duplicate the same input across steps:** In multi-step flows (such as New Crew), Step 1 collects the job/goal and Step 2 collects identity (name, avatar shape, color) — never ask for the job again on Step 2.
- **Never duplicate controls on one screen:** If Search is already in the top header, never place a second Search input inside the mobile side drawer.
- **Stick to recognizable native UX patterns:** Prefer familiar iOS, macOS, Linear, Lovable, and Replit interaction patterns. Never invent unfamiliar custom indicators or quirky layouts when a standard pattern reads instantly.
- **Terminology is always "Crew" / "Kru":** Never use "Agent" or "Agents" in user-facing copy.
- **Real Indonesian builder fixtures:** Use authentic Indonesian builder/UMKM data (`Warung Kopi Kita`, `Rp 249.000`, `Bu Siti`, `kopikita.id`) in `/ds` and stories — zero lorem ipsum.

---

## 3. Optical Alignment, Spacing, Sizing & Reflow Craft

- **Split two-column dialogs center on the mascot, footer stays anchored at the bottom:** When a preview/mascot sits centered in the left column and a form sits in the right column, align the form field on the exact same horizontal centerline as the mascot (`grid-template-rows: 1fr auto 1fr`), while keeping the primary CTA (`Next` / `Save`) anchored cleanly at the bottom — never let the button float up alongside the centered field, and never pin Step 1 awkwardly to the top.
- **Cross-screen parity is non-negotiable:** Identical controls across routes (Home vs Chat headers/sidebars, Waitlist vs Manifesto vs Legal navbars) must have identical sizing, spacing, font scale, and nav items.
- **Show all picker options clearly:** Avatar/shape pickers should render mascots large and completely visible — never squeezed or vertically sliced by arbitrary scroll heights.
- **Readable list & card typography:** Never ship cramped, tiny text lists on mobile or desktop. Use comfortable body sizing (`>= 14–16px`), clear title-to-preview hierarchy, and symmetrical left/right padding inside every card and drawer.
- **Recompose for phones & `320px` large-font reflow (`20px`/`32px`):**
  - Recompose layouts deliberately for narrow screens rather than simply shrinking desktop frames; remove empty slots and fold crowded links cleanly. Read copy aloud in place so one new fact/decision sits per section and names/meanings stay intact on phones.
  - Keep wrapped inline controls flush: when optically offsetting borderless inline links/buttons (`margin-inline-start: -8px`) to align text with the column edge, put the negative margin on the flex row container — never only on `:first-child` — so wrapped lines on `320px` screens stay flush too.
  - Keep currency/amount pairs (`Rp 249.000`), units, and paired badges intact at `320px` width under `20px` body / `32px` heading scaling (`tabular-nums`, controlled wrapping, `min-width: 0` on flex children, `overflow-wrap: anywhere` on long IDs/URLs) so lines never split awkwardly mid-price or overflow horizontally.
- **Inspect edge seams at 100% zoom:**
  - Never leave a double-border artifact when framing a screenshot inside a rounded card (crop cleanly past the screenshot's outer rail).
  - Never let inner controls (`Personal`, `Search ⌘K`) graze or touch the top edge of a card frame — preserve balanced inset breathing room (`>= 10–14px`).
  - Never slice a button or word in half at a frame edge (e.g., `"My ap"`). Either fit the whole control inside with clean margin or bleed intentionally past it.

---

## 4. Mascots & Brand Identity

- **Live animated mascots everywhere appropriate:** Use interactive live `<Mascot>` animations (`>= 20px`) rather than lifeless static marks on primary surfaces and onboarding/creation screens. Never trap `<Mascot>` inside a circular avatar badge or colored box.
- **Keep mascots intact when grouped:** When showing a small crew pill (e.g., 4 core mascots: `nomi`, `koda`, `dana`, `kala`), space them cleanly with transparent backgrounds (`gap: 6px`) — never put solid opaque white circles behind overlapping mascots that bite crescent cutouts out of their neighbors.
- **Official Light & Dark Nomi lockups:** Always render `/brand/nomi-logo-light.webp` and `/brand/nomi-logo-dark.webp` at a restrained navbar height (`22px` desktop, `20px` on compact phones — optically balanced with `14px` nav links, never oversized) with explicit `width`/`height` for `0.00 CLS`.

---

## 5. Mobile-Native Ergonomics & Gestures

- **1:1 finger-tracking slide navigation everywhere:** The Muse-style left drawer opens with an open-drawer-right icon and tracks horizontal swipes 1:1 smoothly across **every** screen (Home, Chat, Projects — generous edge/content touch target, never Home-only).
- **Bottom drawers & sheets over cramped desktop popovers:**
  - Recent conversations on mobile Home live in a swipe-up/swipe-down **bottom drawer** using scannable **chat cards** (not tiny cramped pills).
  - Mobile pickers (like Model Picker) open as swipe-down-to-close **bottom sheets** (not floating desktop popovers that can glitch or re-open on trigger tap).
- **Airy mobile composers:** Keep mobile chat/home composers uncluttered with generous touch targets (`>= 44px`).
- **Voice dictation hygiene:** Deduplicate interim/final speech results so dictated phrases never repeat across phone, tablet, and desktop.

---

## 6. Desktop Power-User Interactions

- **Right-click / Mac two-finger context menus:** Crew rows and group chats support right-click context menus (`Pin`, `Rename`, `Manage crew`, `Delete`) positioned strictly inside viewport bounds.
- **Multi-crew state integrity:** Adding a crew member to a chat or creating a new multi-crew group must never overwrite existing groups, and creating a new multi-crew chat opens straight into that group room.

---

## 7. OG Images, Marketing Frames & Media

- **OG card recipe (`1200×630`):**
  - Pure white outer canvas (`#FFFFFF`, static OG asset only; live UI uses `--nv-surface` / `--nv-border`) with two clean hairline-bordered rounded sheets (`border-radius: 18px`, `1px solid rgba(20, 20, 18, 0.09)`), matching Nomi's onboarding macOS sheet grammar.
  - Left sheet: New Nomi Light logo lockup, bold concise title only (no cluttering paragraph description, no redundant domain text), and a clean 4-mascot pill (`nomi`, `koda`, `dana`, `kala`) with zero overlapping white cutouts.
  - Right sheet: Soft Nomi Aura wash over white framing **one** large, crisp **Home Desktop** workspace screenshot bleeding intentionally to the right/bottom edge — zero overlapping phone clutter, balanced top/left inset padding, zero double-border seams, zero half-sliced buttons.
- **Stream every video:** Use click-to-play WebP posters + adaptive HLS (`.m3u8`) or HTTP 206 byte-range streaming (`preload="none"`, `controlslist="nodownload"`). Never eagerly download full `.mov`/`.mp4` files on page load.

---

## 8. Zero-Tolerance Verification Habit

- Always run `final-visual-gate` before finishing: visually inspect screenshots via `read_file` at `1280×800`, `820×1180`, `390×844`, and `320px` (including `20px`/`32px` large-font reflow) in both Light and Dark modes.
- Verify interactive fields with **real pointer clicks** (`locator.click()` / `page.mouse.click`), real `Tab` focus traversal, and Event Timing `< 100ms` responsiveness — never just `.focus()` or `.fill()` — to catch invisible overlay or 3D-layer click traps (such as turned book leaves on `/manifesto`).
- Never rationalize a spacing, clipping, contrast, or double-border defect as minor — fix it, re-capture, and re-inspect until 0 defects remain, ending with a `Coverage:` line separating observed checks from anything `unverified`.
