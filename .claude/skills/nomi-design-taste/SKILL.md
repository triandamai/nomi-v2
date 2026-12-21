---
name: nomi-design-taste
description: Nomi's product-owner design taste, layout judgment, mobile gesture feel, surface cleanliness, and marketing/OG craft distilled directly from real visual reviews. Read before designing, restyling, or reviewing any Nomi UI screen, mobile drawer/sheet, dialog, card, or brand/OG asset.
---

# Nomi Design Taste & Visual Craft

Concrete design judgments learned directly from iterative visual reviews across Nomi Home, Chat, Crew creation, Mobile navigation, Waitlist, Referrals, Manifesto, Legal, and OG/brand assets.

**Mandatory workflow rule:** Whenever designing, exploring, restyling, or changing any UI in Nomi, ALWAYS read and apply the repo's design skills first (`nomi-design-taste`, `nomi-interface-craft`, `better-layout`, `better-ui`, `better-writing`, `better-typography`, `bahasa-indonesia-plain`, and `final-visual-gate`). Never improvise ad-hoc layouts or generic dashboard clutter outside Nomi's brand language.

---

## 1. Surfaces, Backgrounds & Shadows

- **Pure white + hairline borders over muddy grey:** On Light mode marketing frames, OG cards, onboarding sheets, and clean surfaces, use pure crisp white (`#FFFFFF` / `--nv-surface`) separated by subtle hairline borders (`1px solid var(--nv-border)` or `rgba(20, 20, 18, 0.09)`). Never wrap an Aura canvas in a dull grey backdrop — white makes Nomi's soft ambient Aura glow look fresh and luminous.
- **No stark black or glaring white chat bubbles:** User chat bubbles always use soft layered v4 tokens (`--nv-surface-2`, `1px solid var(--nv-border)`, `--nv-text`) — never pure black in Light mode or harsh pure white in Dark mode.
- **No dark scrims, no shrinking, no edge shadows on mobile slide-push drawers:** When a mobile side menu opens (Muse-style), the main screen translates right at full `100%` scale (`scale(1)`), stays bright (zero black overlay dimming it), and carries zero drop shadow along the drawer edge.
- **Clean selection states:** Selected cards, swatches, and chips use Nomi soft emerald accent (`--nv-accent-soft` + `--nv-accent` border), never harsh dark outlines or heavy muddy grey fills.

---

## 2. Minimalism, Anti-Slop & User Perspective

- **Nomi's 14 Minimal Taste Rules (`.agents/rules/nomi-minimal-taste.md`):**
  - **Delete text, delete eyebrow text, delete redundant section labels:** Remove filler subtitles, uppercase kickers (`text-transform: uppercase`), and section labels that merely repeat tabs or what clean spacing already groups.
  - **Ban middle dots (`·`) & ban arrow symbols (`→`, `↗`, `←`):** Separate metadata with clean flex `gap` instead of `·`; let crisp action verbs speak without arrow glyphs or decorative `ArrowUpRight` / `ArrowRight` icons.
  - **One typeface, three sizes, no serif in product, no bold weight:** Use `--nv-font-sans` only (`12px` / `14px` / `18px`), weights `400` and `500` only (no `600`/`700`/`800`).
  - **More neutrals, less purple:** Neutral surfaces (`--nv-bg`, `--nv-surface`, `--nv-surface-2`) + Nomi emerald (`--nv-accent`) for primary action & live state; eliminate decorative purple tints.
  - **One unified icon set, semantic token names, zero layout shift, design every state:** Single icon wrapper (`Icon.svelte`), role-based token names, `tabular-nums` + `0.00 CLS`, and all 5 states (Empty, Loading, Error, Populated, Mobile).
- **Subtract until only the core job remains:** If a screen or card feels crowded, remove secondary copy, extra pills, redundant URLs, or decorative layers before shrinking fonts.
- **Zero technical or dashboard clutter on consumer pages:** Keep public editorial pages (`/waitlist`, `/waitlist/verify`, `/manifesto`, `/legal`) on ONE unified `--ps-column` (`680px`) flush with the navbar and footer. Never dump multi-KPI SaaS dashboard cards, monospace URLs/stats, unexplained segmented bars (`Momentum`), stacked badge clusters, or gaming/crypto jargon (`verified invites`, `4/4`, `174M tokens pool`) onto everyday business users. Use warm, plain human language (`friends`, `Want free tokens at launch?`).
- **Design from the user's real perspective — never assume opt-in:** On confirmation pages (such as email verification), complete the user's primary goal calmly first (`Email confirmed. You're on the waitlist.` + quiet next links like `Read the manifesto` and `Add to calendar`). Introduce secondary programs (like referral campaigns) clearly below using warm inviting copy (`Want free tokens at launch?`) — never assume the user already joined, never print awkward labels like `"Optional ·"`, and separate sections with generous whitespace rather than horizontal divider lines (`better-layout`).
- **Honest counts & complete lists:** If a section is titled "Top 10", always render all 10 places (`#1`–`#3` spotlight cards + `#4`–`#10` ranked rows, showing calm `Open spot` rows for unfilled places) — never silently stop at 8.
- **Minimal spotlight cards + compact mobile adaptation:** Top-3 cards show only the essentials (mascot avatar + docked rank badge, builder name, friend count, launch reward — no internal dividers, no progress bars, no redundant tier chips). On mobile (`<= 560px`), collapse 3-column spotlight cards into sleek single-row horizontal cards instead of stacking tall vertical boxes.
- **Never duplicate the same input across steps:** In multi-step flows (such as New Crew), Step 1 collects the job/goal and Step 2 collects identity (name, avatar shape, color) — never ask for the job again on Step 2.
- **Never duplicate controls on one screen:** If Search is already in the top header, never place a second Search input inside the mobile side drawer.
- **Stick to recognizable native UX patterns:** Prefer familiar iOS, macOS, Linear, Lovable, and Replit interaction patterns. Never invent unfamiliar custom indicators or quirky layouts when a standard pattern reads instantly.
- **Terminology is always "Crew" / "Kru":** Never use "Agent" or "Agents" in user-facing copy.

---

## 3. Optical Alignment, Spacing & Sizing

- **Split two-column dialogs center on the mascot, footer stays anchored at the bottom:** When a preview/mascot sits centered in the left column and a form sits in the right column, align the form field on the exact same horizontal centerline as the mascot (`grid-template-rows: 1fr auto 1fr`), while keeping the primary CTA (`Next` / `Save`) anchored cleanly at the bottom — never let the button float up alongside the centered field, and never pin Step 1 awkwardly to the top.
- **Cross-screen parity is non-negotiable:** Identical controls across routes (Home vs Chat headers/sidebars, Waitlist vs Manifesto vs Legal navbars) must have identical sizing, spacing, font scale, and nav items.
- **Show all picker options clearly:** Avatar/shape pickers should render mascots large and completely visible — never squeezed or vertically sliced by arbitrary scroll heights.
- **Readable list & card typography:** Never ship cramped, tiny text lists on mobile or desktop. Use comfortable body sizing (`>= 14–16px`), clear title-to-preview hierarchy, and symmetrical left/right padding inside every card and drawer.
- **Keep wrapped inline controls flush:** When optically offsetting borderless inline links/buttons (`margin-inline-start: -8px`) to align text with the column edge, put the negative margin on the flex row container — never only on `:first-child` — so wrapped lines on `320px` screens stay flush too.
- **Inspect edge seams at 100% zoom:**
  - Never leave a double-border artifact when framing a screenshot inside a rounded card (crop cleanly past the screenshot's outer rail).
  - Never let inner controls (`Personal`, `Search ⌘K`) graze or touch the top edge of a card frame — preserve balanced inset breathing room (`>= 10–14px`).
  - Never slice a button or word in half at a frame edge (e.g., `"My ap"`). Either fit the whole control inside with clean margin or bleed intentionally past it.

---

## 4. Mascots & Brand Identity

- **Live animated mascots everywhere appropriate:** Use interactive live `<Mascot>` animations (`>= 20px`) rather than lifeless static marks on primary surfaces and onboarding/creation screens.
- **Keep mascots intact when grouped:** When showing a small crew pill (e.g., 4 core mascots: `nomi`, `koda`, `dana`, `kala`), space them cleanly with transparent backgrounds (`gap: 6px`) — never put solid opaque white circles behind overlapping mascots that bite crescent cutouts out of their neighbors.
- **Official Light & Dark Nomi lockups:** Always render `/brand/nomi-logo-light.webp` and `/brand/nomi-logo-dark.webp` at a restrained navbar height (`22px` desktop, `20px` on compact phones — optically balanced with `14px` nav links, never oversized) with explicit `width`/`height` for `0.00 CLS`.

---

## 5. Mobile-Native Ergonomics & Gestures

- **1:1 finger-tracking slide navigation everywhere (zero bottom tab bars):** The Muse-style left drawer opens with a top-left `PanelLeftOpen` button and tracks horizontal swipes 1:1 smoothly across **every** screen (Home, Crew, Projects, Inbox, Settings — generous edge/content touch target, never Home-only). Never add a bottom `MobileTabBar` on Nomi mobile screens.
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
  - Pure white outer canvas (`#FFFFFF`) with two clean hairline-bordered rounded sheets (`border-radius: 18px`, `1px solid rgba(20, 20, 18, 0.09)`), matching Nomi's onboarding macOS sheet grammar.
  - Left sheet: New Nomi Light logo lockup, bold concise title only (no cluttering paragraph description, no redundant domain text), and a clean 4-mascot pill (`nomi`, `koda`, `dana`, `kala`) with zero overlapping white cutouts.
  - Right sheet: Soft Nomi Aura wash over white framing **one** large, crisp **Home Desktop** workspace screenshot bleeding intentionally to the right/bottom edge — zero overlapping phone clutter, balanced top/left inset padding, zero double-border seams, zero half-sliced buttons.
- **Stream every video:** Use click-to-play WebP posters + adaptive HLS (`.m3u8`) or HTTP 206 byte-range streaming (`preload="none"`, `controlslist="nodownload"`). Never eagerly download full `.mov`/`.mp4` files on page load.

---

## 8. Zero-Tolerance Verification Habit

- Always run `final-visual-gate` before finishing: visually inspect screenshots via `read_file` at `1280×800`, `820×1180`, `390×844`, and `320px` in both Light and Dark modes.
- Verify interactive fields with **real pointer clicks** (`locator.click()` / `page.mouse.click`), never just `.focus()` or `.fill()`, to catch invisible overlay or 3D-layer click traps (such as turned book leaves on `/manifesto`).
- Never rationalize a spacing, clipping, contrast, or double-border defect as minor — fix it, re-capture, and re-inspect until 0 defects remain.
