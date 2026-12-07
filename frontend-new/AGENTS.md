# frontend-new: rules for every agent

The new Nomi frontend: SvelteKit 2, Svelte 5 runes, Tailwind v4, rebuilt from the pen.dev design
system in `Nomi.pen`. These rules apply to every agent and every person working in this folder
(Claude Code reads them through `CLAUDE.md`). Read them before you change anything.

`frontend/` is the old app: read it for business logic and API usage, never import from it or
edit it. The two run side by side against the same backend until the cutover.

---

## 0. The one rule: the pen, 1:1

The pen file is the source of truth for how everything looks. The gallery at `/design-system`
rebuilds its four design sheets from the real components, and CI holds it there.

- **Match the pen exactly**: sizes, paddings, gaps, alignment, colours, strokes, radii, type,
  icons and copy as drawn. Read the frame before you write the component; measure, don't guess.
- **The pen wins** over these rules and over your taste. Where it breaks a rule here (a 10px
  citation number, a 13px icon, an inline link without an underline), follow the pen and say so in
  the component's comment.
- **Only an obvious slip in the pen** (copy pasted from another frame, text spilling out of its
  box) may be left out, and only by listing it in [§9](#9-known-pen-slips-we-dont-copy) with the
  reason. Never silently.
- **Prove it**: `e2e/pen-parity.e2e.ts` fails when any section or board of the gallery moves off
  the pen's bounds by a single pixel. `scripts/pen/` shows you where (see [§6](#6-proving-11)).
- The design sheets: *Design System / Nomi* (`YOYH1`, foundations and core components),
  *Design System / Chat responses* (`Ljvtr`), *Design System / Build* (`DcG0H`), *Design System /
  Projects* (`URIB6`); plus 40 flows, each with a light twin, and the app screens. The prototype
  `marioprasetyo/nomi-prototype` is the reference for behaviour, timings and copy where the pen is
  silent.

## 1. Boundaries

- Change files only inside `frontend-new/` (and `.github/workflows/frontend-new.yml`). Never
  touch `backend/`, `frontend/`, `native/`, `relay/` or the other workflows.
- The backend API is used exactly as it is. Anything the UI needs that the API doesn't have goes in
  `BACKEND_TODO.md` (checked against the real backend routes first) and is left out of the UI,
  never faked.
- Never commit secrets or `.env` files (`.env.example` holds placeholders only).

---

## 2. The visual language

### Character: "An instrument, not a toy"

Calm, dense, precise. Neutral surfaces do the hierarchy; colour is rare and always means
something. It should feel like a well-made tool for people's money, plans and projects, not a
playful chat toy.

- **One accent, under 10% of a view.** Mint (`accent`) marks the single thing to act on: the
  primary button, the live dot, the chosen option. Everything else is neutral. Inside panels the
  main action is **inverse** (text-coloured fill), so mint stays rare.
- **Mono for anything a machine produced**: paths, IDs, URLs, tokens, money amounts with units,
  costs, timestamps, durations, model names, versions, keyboard keys. Everything a person wrote or
  reads as prose is Geist.
- **Borders over shadows.** Edges come from 1px strokes. Shadows only on things that truly
  float: menus, toasts, dialogs, the floating ask bar.
- **Honest states.** Show the real tool and target, elapsed time and the current step when the
  duration is unknown. No fake progress, no spinners that pretend. Cost always visible. Empty,
  loading, error and populated states ship together.
- **Mascots are identity, not decoration.** One per crew member, in their own agent shape and
  gradient, only where that member speaks or works.

### Colour (tokens, themed for dark and light)

Values live in `src/lib/ds/tokens/tokens.css` (exported from the pen, written with `light-dark()`).
Tailwind knows only these names (drop the `nm-` prefix: `bg-surface`, `text-text-2`, …).

| Token | Role |
|---|---|
| `bg` | The page. Never pure black or white. |
| `surface`, `surface-2` | Raised areas: cards, headers, chips; `surface-2` for fills inside them, hover, tracks. |
| `border`, `border-strong` | Dividers and quiet outlines; inputs, buttons, emphasis. |
| `text`, `text-2`, `text-3` | Primary text; secondary (body copy, icons); tertiary (meta, captions, placeholders). |
| `accent`, `accent-ink`, `accent-bg` | The one action and live state; text on accent; the quiet accent tint. |
| `danger`, `danger-bg`, `danger-border` | Errors and destructive actions. |
| `warning`, `warning-bg` | Needs attention, waiting, interrupted. |
| `focus` | Focus ring and the field glow. |
| `overlay` | Dialog scrim. `shadow`: the colour of the one shadow. |
| `code-*`, `diff-*`, `heat-*`, `kb-*`, `peer-1/2(-bg)` | Syntax, diffs, heatmaps, the phone keyboard, teammates in a shared project. |

**Crew colours** (`crew-<member>`, `crew-<member>-bg`, `crew-<member>-ink` for nomi, koda, dana,
kala, rena, tara, maya, raga, personality, supervisor): only on surfaces that belong to that member
(their cards, tiles, who-it's-from markers, their usage). Never for buttons, links, focus, live
state, errors or page backgrounds.

### Type

Geist for everything, Geist Mono for machine output (§ above). Glyphs Geist Mono lacks (⌘ ⇧ ↵)
fall back to the system font, as in the pen. Sentence case everywhere; capitals only in the mono
section labels (`tracking-label`, CSS `uppercase`). Weights 400, 500, 600 only. At most four sizes
on a screen.

| Class | Size / line | Use |
|---|---|---|
| `text-display` | 28 / 36, −0.4 | Page and section titles, the greeting |
| `text-heading` | 20 / 26 | Large card titles where the pen draws them |
| `text-body` | 15 / 19 | Message body, page intro |
| `text-ui` | 13 / 17 | Default UI: buttons, nav, rows, labels |
| `text-caption` | 12 / 16 | Descriptions, secondary rows |
| `text-label` | 11 / 14 | Mono meta, kbd, section labels |
| `text-micro`, `text-nano` | 10 / 13, 9 / 12 | Only where the pen draws them (citations, tiny badges) |
| `text-phone-title / phone-heading / phone / phone-sm` | 17/22, 18/23, 16/21, 14/18 | Phone screens (16pt body so iOS doesn't zoom) |

Line heights are Geist's natural height rounded to a whole pixel, built into each size. Where the
pen sets an explicit line height use the leading token, rounded the same way: `leading-tight`
1.25, `firm` 1.3, `snug` 1.35, `cozy` 1.4, `comfy` 1.45, `normal` 1.5, `relaxed` 1.6 (prose),
`code` 1.7.

### Space, radius, elevation

- **Spacing** 2 / 4 / 6 / 8 / 12 / 16 / 20 / 24 / 32 / 48 (Tailwind `0.5 1 1.5 2 3 4 5 6 8 12`),
  plus the pen's own paddings where it draws them (9 → `2.25`, 10 → `2.5`, 14 → `3.5`, 28 → `7`).
  Tailwind's quarter steps are 1px each.
- **Radius** `xs` 4 (kbd, tags), `sm` 6 (buttons, chips, rows, inputs), `inner` 8 (a button inside
  a 10–12 container on phones), `md` 10 (panels, cards, composer, callouts, boards), `lg` 12,
  `xl` 14, `2xl` 16, `3xl` 18 (phone cards and bubbles), `device` 44, `full` for pills.
- **Shadows**: `shadow-float` (0 8 24) only on floating layers; `shadow-focus` is the field's focus
  glow, not elevation. Nothing else casts a shadow.

### Icons and mascots

- Lucide only, stroke 1.5, through `foundations/Icon.svelte`: 16px in nav and buttons, 14px inline
  with text, 12px in chips; 13, 15, 18 and the phone's 20–26 only where the pen draws them.
  Decorative unless it carries meaning alone (then it gets a label).
- Mascots (`agents/Mascot.svelte`) at 96 / 32 / 20 / 16: frontend's agent shapes (`agents/shapes.ts`), not
  the pen's flat paths (see §9).

### Layout and screens

- Desktop screens are 1512 × 862 at 1×; phones 390 wide. Check every screen at both, in dark and
  light.
- Shells (`src/lib/ds/shells`): **App** (sidebar 248, top bar 52, content padded 32–56, crew panel
  300–380), **Workspace** (project bar 52, agent chat 440 resizable 360–720, preview never under
  480), **Focus** (one column 480–720: onboarding, dialogs, checkout).
- Phones: one column, sheets instead of popovers, 44pt targets (`pointer-coarse:`), 16pt body,
  the composer above the keyboard, banners at the top.
- Below 768 a screen the pen draws for the phone (Flow / Mobile Chat, Mobile Build) is that screen,
  not the desktop one squeezed: `phoneView` (`lib/phone.svelte.ts`) says which to render, from the
  server's guess by the browser (so a phone's first paint is already right) and then the window's
  width; render one or the other, never both (hidden copies trip tests and screen readers). The
  top-level screens share the tab bar (`TabBar`: Home, Chats, Projects, Inbox, You) in place of
  the drawer, set through `phoneChrome`; a screen inside a tab (a chat) keeps its own bar. Phone
  menus are `BottomSheet`s of `SheetRow`s.

### Interaction and states

- Every interactive element has hover, `focus-visible` (the 2px focus ring, offset 2, or 3px on
  buttons), active and disabled states, and a 44px target on coarse pointers.
- Loading shows real progress in words ("Deploying · 00:14"). Spinners only for the current step,
  and `motion-reduce` stops them. No progress bars that creep toward 90%.
- Errors say what happened in plain words, quote the provider's own reason, and offer the next
  move. Never guess a cost on failure.

### Copy

Plain, specific, sentence case. Name the real thing ("Koda is building", "deploy #2"). No
"magic", "effortless" or "AI-powered". Every string is a Paraglide message in English and
Indonesian (§4).

### Don't

Gradients, glass, glows or a second accent hue · emoji or illustrations in UI chrome · shadows on
flat cards or rows · fake progress · Title Case or ALL CAPS outside the mono label · pure #000 or
#FFF surfaces · raw colours or arbitrary values in classes.

---

## 3. From the pen to code

These are the translations that make the gallery land on the pen. Each one cost a sweep to find.

**Strokes are drawn inside the frame and never move content.** In the pen a 1px stroke takes no
room; a CSS `border` does. So:
- A container that isn't interactive (card, panel, menu, board, list) draws its stroke as
  `outline -outline-offset-1 outline-border` (or `-border-strong`, `-accent`…) and keeps the pen's
  paddings exactly. The pen's own HTML export does the same.
- Buttons, links, inputs and labels keep `border` (their outline is the focus ring) and take 1px
  off the pen's padding on each bordered side: 16 → `3.75`, 14 → `3.25`, 12 → `2.75`, 10 → `2.25`.
  A fixed height (`h-7.5`) already includes the border.
- A side stroke (`border-t`/`border-b` on a header, footer or row) takes 1px off that side's
  padding: a header `[10,14]` with a bottom stroke is `pt-2.5 pb-2.25`. A divider the pen draws as
  its own 1px rectangle *is* layout: keep a plain `border-t` and the full padding. Check which one
  the pen uses.
- Images and phone frames: draw the stroke over the edge (`outline`), as the pen does. The phone
  bezel is an 8px outline offset −4 around a 330 × 640 frame.

**Read layout, don't eyeball it.** Pen `gap` → `gap-*`; `padding [t,r,b,l]` → per-side classes;
`width: fill_container` → `flex-1 min-w-0` or full width; a fixed width → `w-*`; no `alignItems`
means top (`items-start`), not centre. A text frame with `textAlign: right` and fill width is a
right-aligned note. Line heights the pen leaves "normal" come from the size token; explicit ones
use the leading tokens (they round like the pen does).

**Draw what the pen draws open.** Menus, dialogs, tooltips and filled-in cards appear open on
the sheets. The components take `inline` (Menu, Dialog, ShareDialog, MoveDialog, RegenerateMenu,
AttachMenu, ChatMenu) or initial state (`initialReasons`, `initialChosen`…) for the gallery;
states without a pointer use `data-hover`, `data-focus`, `data-active`, `data-dragging`.

**Mirror the pen's components.** When the pen has a part as its own component (Segment, Tab, Menu
Item, Tooltip, Dialog), so does the code (`Segment`, `Tab`, `MenuRow`, `MenuPanel`,
`TooltipBubble`, `DialogPanel`), and the interactive wrapper composes it.

**A value the pen uses that no token has**: add a named token in `src/app.css` with a comment
saying where the pen draws it (as `text-micro`, `radius-inner`, `leading-firm`). Values that only
belong to a gallery illustration of something that isn't Nomi's UI (the phone's keyboard, a demo
app's heading) go in that file's scoped `<style>` with a comment.

---

## 4. Components and code

- **Where**: `src/lib/ds/<section>/` (`actions`, `inputs`, `navigation`, `identity`, `status`,
  `conversation`, `lists`, `overlays`, `shells`, `chrome`, `agents`, `foundations`, `chat`,
  `build`, `mobile`, `auth`). Each file starts with a comment naming the pen frame it implements
  (`// Design System / Nomi → Overlays / Menu: …`) and anything it does differently on purpose.
- **Presentational only**: no `$app/*`, no API types, no fetching. Links, active state, data and
  actions come in as props and callbacks; pages and flows adapt API data to those props.
- **Svelte 5 runes, TypeScript strict.** `$props()` with a `Props` type; `$bindable` for
  two-way values; `$props.id()` for ids; initial state copied with a closure
  (`const initial = () => prop; let x = $state(initial())`); snippets for slots. Export shared
  types from `<script module>`. Never name a variable `state`.
- **Tailwind v4 with the design tokens only.** No raw colours, no arbitrary values (`[…]`), no
  `dark:` (the tokens carry the theme), no shadows other than `shadow-float`/`shadow-focus`.
  Write classes in the markup (class strings or `class={[…]}` arrays), not in script variables:
  `src/lib/ds/lint` reads the markup and fails the unit tests otherwise.
- **Theme**: light, dark or system from the `nm_theme` cookie on `<html data-theme>`; any
  `[data-theme]` subtree re-themes everything inside it (the light phone preview in the dark
  workspace).
- **Accessibility**: real elements and roles (radiogroup, tablist, menu, dialog, tree, switch,
  meter, status/alert), full keyboard support as the platform does it, visible `focus-visible`,
  names for icon-only controls, decorative things `aria-hidden`, `motion-reduce` respected.
- **i18n**: every string a person reads is a message in `messages/en.json` and `messages/id.json`
  (Paraglide), added at the end of both files with the Indonesian written at the same time.
  `src/lib/messages.test.ts` fails on a missing key, an empty string or a dropped placeholder.
  The gallery's own copy is documentation and isn't translated.
- **Server**: every backend call from a load or action goes through `apiFetch(event, path, init)`
  (`src/lib/server/api.ts`), which renews the sign-in at most once per request. `server.js` runs
  in production: uploads stream to the backend (`ws-proxy/upload-proxy.js`), live updates go
  through the WebSocket relay (`ws-proxy/ws-proxy.js`), which refuses other sites' pages and
  renews an expired token before giving up. `vite dev`/`preview` run the same relay.

## 5. The docs and the gallery (`/design-system`)

`/design-system` is the design system's documentation for every team (Get started per role,
Foundations, Content, Components, Patterns, Tokens, Resources), built from the real components in
`src/routes/design-system/(docs)` and `src/lib/docs`. The four pen sheets sit beside it in
`(sheets)`.

- **Every component has a docs entry.** Adding or changing a component in `src/lib/ds` means
  adding or updating its `ComponentDoc` in `src/lib/docs/entries/<category>.ts` (summary, when to
  use it, do/don't, writing, accessibility) in the same PR; a test fails on a component without
  one. Props are never written by hand: the docs read them from the type given to `$props()` at
  build time (`src/lib/docs/api`), and the comments above it become "Notes from the source".
- Live examples are `src/lib/docs/examples/<component-slug>/<nn>-<name>.svelte`, first line
  `<!-- Title: description -->`; what renders is what the page shows as code.
- Patterns are the Chat responses and Build sheet sections (`src/lib/docs/patterns.ts`), with
  their guidance in `src/lib/docs/pattern-docs/`. Guide pages are listed in `src/lib/docs/nav.ts`.
- Internal links go through `docHref` so they work in the static copy as well.

### The sheets

- `/design-system/nomi`, `/chat`, `/build`, `/projects` rebuild the four sheets section by section with the
  real components, laid out like the pen: 64 around the sheet and between sections, the pen's DS
  header (`SheetHeader`, `NomiHeader`), each section a `GallerySection` (28px title, the line
  beside it).
- Boards are `GalleryBoard`, matching the pen's three board styles: default (Chat sheet: note
  right-aligned, 20 between parts), `inline` (Build sheet: note after the title, tops aligned),
  `nomi` (Nomi sheet: note after the title, centred, 16 apart); plus `phone` (430 wide),
  `spacious` (28 apart) and `tight` (16 apart, note right-aligned).
- On in `npm run dev` and wherever `PUBLIC_DS_GALLERY=1` (CI, e2e, review builds); off in
  production. `?theme=dark|light` forces a theme.
- Adding a section: read the pen section's structure, build or reuse the components (tests first),
  add the section in the pen's order, add its bounds to `pen/bounds.json` (pen/README.md), and run
  the guard. A new Chat, Build or Projects section is also a pattern: add it to `src/lib/docs/patterns.ts`
  with its guidance.

## 6. Proving 1:1

1. **Read the frame** with the Pencil MCP tools (`mcp__pencil__execute` with `Get(id,
   {depth})`, see pen/README.md): every frame's padding, gap, alignment, stroke, fill, radius and
   text style, and `ctx.bounds` for exact positions. Never read the `.pen` file directly.
2. **Write the test first** (component tests run in real Chromium, so assert the geometry the pen
   gives you: heights, insets, computed styles; `src/lib/ds/pen.svelte.test.ts` collects them).
3. **Compare** with the dev server running (`npm run dev`):
   - `npm run pen:report` — every section and board against `pen/bounds.json`.
   - `npm run pen:compare -- <sheet> <section-slug>` — every text in a section against the pen's
     own HTML export (`pen/export/`); the first line marked ◀ is where the drift starts.
   - `npm run pen:boxes -- <sheet> '<css selector>'` — an element's boxes, to set next to the pen's
     frame bounds.
4. **CI**: `e2e/pen-parity.e2e.ts` asserts every section's offset and height and every board's
   box on all four sheets. It must stay green; if the pen itself changed, re-export
   `pen/bounds.json` and `pen/export/` in the same PR. The e2e browser and the `pen:*` tools run
   Chromium with `--font-render-hinting=none`, so Linux measures text as the Mac the pen is drawn
   on does (hinted, Linux rounds every glyph to whole pixels and lines wrap early). Keep it.
5. Look at it in both themes, at 1512 and 390.

The HTML export is a good reference, not a perfect one: it collapses trailing spaces between
inline runs (code tokens, inline prose), mis-sizes negative gaps and a few fill widths. When
`compare` flags something odd, check the pen's own `ctx.bounds` before changing a component.

## 7. Tests and gates (test-first, always)

- Write the failing test, then the code, then refactor. Nothing ships without a test.
- `*.svelte.test.ts`: real Chromium (Vitest browser mode) with the app's CSS: components, roles,
  keyboard, focus, ARIA, events, and pen geometry.
- Every other `*.test.ts` (and `ws-proxy/*.test.js`): Node — pure modules, server code, the relay,
  messages, tokens, the class lint.
- `e2e/*.e2e.ts` (Playwright): the production server on 4175 against the stub backend in
  `e2e/stub-api.mjs`, including the pen-parity guard.
- `e2e/backend/*.e2e.ts` (`npm run test:e2e:backend`, `playwright.backend.config.ts`): the flows
  against the **real backend** on 8080 (its fake model, `LLM_PROVIDER=fake`), Postgres, EMQX and
  Mailpit, with the production server on 4176. Every flow step and case the backend can reach is
  tested here. Accounts are made as people make them: `createAccount()` registers and reads the
  code from Mailpit (`e2e/backend/support`). Locally: the backend's docker compose, Mailpit
  (`docker run -d -p 1025:1025 -p 8025:8025 axllent/mailpit`) and an e2e database
  (`nomi_e2e_v2`, or `E2E_DATABASE_URL`). CI runs it in its own job.
- Gates, chained so a failure stops the chain (CI runs the same):
  `npm run check && npm run test:unit && npm run test:components && npm run build && npm run test:e2e`.
  Never report a gate as passing without having run it.
- `npm run test:coverage` runs unit and component tests together with one merged coverage report
  (`coverage/`); CI runs it and puts the summary on the run page.

## 8. Git and pull requests

- Never commit to `main`. One branch per task (`feat/…`, `fix/…`), stacked on the previous one
  while it's unmerged; rebase a stack with `git rebase --update-refs`.
- One PR per branch against `main` (or the branch below it in a stack), describing the changes,
  the tests and how it was validated. Wait for green CI and fix failures on the branch.

## 9. Known pen slips we don't copy

Each of these is a deliberate difference, kept because the pen looks wrong, not because it was
hard. Add to this list instead of deviating silently.

- Crew-working banner: the button reads "Stop all"; the pen's says "Team and invites" (pasted
  from another frame).
- Move to a project: the search says "Search projects"; the pen reuses the generic "Search chats,
  memory, files ⌘K".
- Sidebar recents: a long title is truncated on one line; in the pen it wraps out of its 30px row.
- Project cards: a description or the rename keys longer than the 262 column end in an ellipsis;
  the pen lets them run past it (warung-kopi-menu's line by 7px, the keys by 2px).
- Apostrophes are typographic (’) in messages; the pen's are straight.
- Shared link (b8Flw8): an expired and a turned-off link show one screen ("This link isn't
  available", the pen's layout), since the backend answers both alike so links can't be probed. The
  screens' "What is Nomi?" is left out (there's no page to open), and so are the owner's banner,
  "Shared by…" and "Report this page" (BACKEND_TODO.md).
- Mascots wear frontend's agent shapes (its `shapePath` outlines, each member's gradient and the
  two-dot face, as frontend's twin draws them), not the pen's flat "Mascot / <name>" frames, by
  choice so both apps show the crew alike. The pen's version is kept in
  `src/lib/rollback/PenMascot.svelte` (with `agents/mascots.ts`) to roll back to.
- Crew rows (`CrewRow`, and `CrewPanel`'s row for a member without a mascot) keep what a member does
  on one line, cut short with an ellipsis and whole on hover, so a long description never doubles a
  row's height. The pen's Identity board wraps Dana's "Transactions, budgets, subscriptions" onto
  two lines at 300 wide; `pen/bounds.json` holds that board at 225 high (the pen's 242) for it.
- Inline prose uses the font's own spaces; the pen draws inline examples as frames 4px apart.
- A wrapped user bubble can be up to 2px wider than the pen's (CSS sizes a wrapped block to its
  max width, not its longest line).
- Copied although it may be a slip: the standard menu keeps its items 220 wide inside the 236
  panel, as drawn.
- Sign-in screens' crew feed (Auth / Sign in or create, Enter code, First run): each bubble wears
  its own member's mascot. The pen's Kala bubble wears Rena's and its Dana bubble Maya's.
- First run on a desktop (jPO7K) is drawn from the Enter code frame with its copy left in ("We sent
  a 6-digit code…" under the title, a "Name Field" label with a mail icon): the page uses the
  design system's FirstRun (Build → First run) in the sign-in layout's form column instead,
  without the greeting above it (FirstRun has its own mascot).
- Sign in or create (vDaAQ) is the pen's one step: the email alone and "Continue with email", whose
  code signs an address with an account in, or makes the account for a new one (then First run).
  "Use a password instead", which the pen draws as a link to nowhere, is the email and password
  form (`?with=password`), which adds what the pen leaves off: "Email me a code instead", "New to
  Nomi? Create an account" (the register form, with a workspace name) and "Forgot password?".

The app shell (App / Home `Vr4nn`, the account menu `LkJLt`, the workspace switcher `t24cE`)
leaves out what v2 or the backend can't do yet, rather than draw it dead:

- The sidebar's LIFE › Money group: Money isn't part of v2 yet.
- The top bar's search ("Search chats, memory, files ⌘K") is in Home's top bar and the app's list
  pages' (`QuickSearch`): the person's chats, memory and project files, found as they type, in
  groups, each opening where it lives (a file in its project's code view). The pen draws no
  results: they float under the field in the menu's style. The pen marks both the search and the
  sidebar's New chat ⌘K: ⌘K is search's (it reaches the field from any page, by way of Home where
  the page has none), as the old app's was, and New chat is ⌘⇧O. On a phone the field is left out
  of the bar.
- The sidebar's collapse button: the shell has no collapsed layout yet.
- The account menu's "Help & docs" (Nomi has no help site to open) and What's new's "new" dot
  (the notes open on their own once per version instead); What's new shows the version, as drawn,
  and opens the running version's release notes (`ReleaseNotesDialog`, which the pen doesn't draw):
  the GitHub releases of the build's own environment (a `-staging` tag is staging's), which
  `release.yml` and `staging.yml` read and bake into the image as `RELEASE_NOTES`.
- The workspace switcher's invited workspace with "Join" (the API doesn't list a person's pending
  invites) and its PERSONAL tag (the API doesn't say which workspace is personal; web sign-ups
  make a named one): both in BACKEND_TODO.md. The tiles take the pen's plain, teal and amber in
  turn, since workspaces have no colour of their own.
- The switcher's note says "Projects and their chats" are shared; the pen adds "shared crew
  templates", which Nomi doesn't have. Choosing a workspace there picks where projects come from,
  and nothing else (the active workspace can't be switched: BACKEND_TODO.md).
- On a phone (Flow / Mobile Chat — Start & answer, step 1) the tab bar replaces the sidebar and
  Chats is the pen's: the large title, the search pill, the days in mono, phone rows and New chat
  floating above the tab bar. Each row's avatar is the crew member who answered last (or works in it
  now), its line "Tara: …", and the groups are the desktop's (Working now, Pinned, Today, Previous 7
  days, Earlier) in place of the days. There are no crew filters (All, Dana, Kala…): the desktop's
  filters are drawn without them, and the phone draws none of its own. The pen's sheet for a chat comes
  from a long press (or More, for the keyboard) with Pin to top and Delete chat, the two things the
  desktop row does; its subtitle is when the chat last moved, not the pen's "14 messages · Dana"
  (the list says neither how many messages nor who answered: BACKEND_TODO.md).
- Home, Inbox and You on a phone (Flow / Mobile — Home, Inbox & You M4PZDC, light C6xDTg) are the
  pen's screens, each with its own large title in place of the top bar. Home is not the pen's
  (2026-11-25, the person's own layout): `PhoneHomeHero` (Nomi at 96, the greeting and the line under
  it, centred on a fading grid), the starters, and `PhoneAskCard` held at the foot above the tab bar,
  `roomy` and with a + in front that attaches files (uploaded as picked, as in a chat, and sent as
  the first message's reference tags); the pen's date, Today rows (`PhoneTodayList`), crew row
  (`PhoneCrewRow`) and New chat floating are left off. Who it goes to and the model still open
  bottom sheets. The Inbox:
  Mark all read beside the title, the line under it (the desktop's meta, or "Nothing needs you · N
  coming up today"), `PhoneFilters`, Needs you as `PhoneInboxCard`s with phone pills, the day as
  `PhoneTimelineRow`s (⋯ opens a sheet of the desktop row's menu), then the week ahead, because a
  phone has no Coming up column; New reminder floats and opens the quick reminder in a sheet. You
  is `/settings` itself on a phone (the server still sends a desktop to Profile, and a window that
  widens goes there too): `PhonePerson`, `PhonePlanCard`, `PhoneSettingsGroup`s in the settings
  nav's own groups (Account, AI, Workspace; the pen was changed to match) and Log out. A row shows a
  value only where the shell already knows it (the crew's size, how many workspaces), so Models,
  Memory and Connections show none rather than load for it. A settings page opened from You keeps
  the tab bar and gets a back link to You before "Settings › Page"; You is where a phone reaches
  Settings' pages and Log out, so it has no drawer. Each of the three keeps the theme button the
  phone's other tops have (`ThemePickerButton`).
- A chat on a phone (Mobile Chat — Start & answer, steps 2–7) is the pen's: the nav bar
  (`PhoneChatNavBar`: back to Chats, the title, who answers with their 20 mascot, "· thinking" while
  they work, and More for the chat's sheet, "N messages · Dana": Rename, Pin to top, Move to a
  project, Export, Share whole chat, Delete chat), the thread padded [16,16,20,16] and sitting at
  the bottom while it's short (a thread of one day has no date divider), your messages in the
  18-round bubble (`PhoneMessageBubble`, its text at most 250), each reply under the Mobile byline
  with its prose at 16 / 1.55 and the round action bar, and `PhoneComposer` (the model chip and
  "@ Crew" open sheets). New chat is the pen's step 2: Nomi's mascot, the question at 22, the line
  and the pen's starters (`PhoneStarters`, at 15). Not yet: the composer's attach (+) and mic. The
  backend takes files and voice notes (`/api/attachments`), but no v2 composer sends them yet, the
  desktop's neither; they come to both at once (UXP-001), as the pen measures them (`PhoneComposer`
  already draws them with their handlers). The chat's sheet counts the messages only once every
  one is loaded (a long chat's sheet says who answers). A finished reply's thinking reads "Thought
  for 8s (461)" when the app timed it live; loaded later it reads "Thinking (461)": the backend doesn't
  keep how long a reply thought (BACKEND_TODO.md).
- A chat's controls on a phone (Like & dislike `M0VaJC`, Share & delete `yoVD6`, Message controls
  `ctP7Q`): a reply's More (or a long press on it) opens its sheet, the quick tiles (`SheetTiles`:
  Good, Bad, Copy, Share) over Regenerate (its own sheet: "Each result is kept as a version", the
  styles, then With another model), Try another model (the same sheet) and Edit question. Picking
  another model moves the chat to it, as the composer's chip then says, and runs the turn again on
  it: the backend regenerates on the chat's model; each of those models reads its name with what
  pays in mono ("your key", "Nomi credits"). Left out of the reply's sheet: Save to memory (nothing
  in the backend makes a memory from a reply: BACKEND_TODO.md). Delete reply asks in an
  `ActionSheet`: the pen's "Things the crew already did aren't undone" only where the reply's cards
  made nothing; where they did, it names what goes with it (the backend deletes the reminders and
  plans its cards show). Undo is the app holding the delete back for ten seconds (the backend can't
  bring a reply back: BACKEND_TODO.md), and the placeholder (`DeletedReply`) has no Regenerate: a
  deleted reply can't be asked again in its place.
  Bad opens `PhoneDislikeSheet` with the pen's six reasons (the desktop's "Unsafe or harmful" isn't
  drawn); Share opens `PhoneShareSheet`, whose footnote says when the link expires without the
  pen's "· revoke in Settings › Data" (v2 has no such page); deleting asks in an `ActionSheet`. A
  long press on your own message opens its sheet (Edit, Copy, Select text, which selects it where
  it stands), lifting your bubble over the scrim just above it (`BottomSheet`'s `lifted`), and
  editing is `PhoneMessageEditor` in place of the bubble. Still the desktop's: the crew picker's 300 width (the
  pen runs it the screen's width; MentionPicker is the old app's twin) and Export's PDF (the pen's
  "md · pdf": markdown only). The thinking level isn't on the phone's
  toolbar (the pen draws the model and the crew).
- Files in a chat (Flow / Chat — Attachments, voice & limits, Errors & recovery, Shared link; the UX
  contract `docs/ux/work/audit-chat-files/40-ux-contract.md`) are built on what the backend has. A
  file uploads as it's picked (`ComposerFile`): real bytes, then ready, failed (why, from the
  status: connection lost, server error, storage full, too large) with Retry · Remove (a phone's ⋯
  opens its sheet), or refused when the server won't take it (415). Retry starts the upload again:
  the backend can't resume one, so the chip and sheet say "Uploading again" and "starts the upload
  again" (M1), not the pen's "Resuming · 41%". Send waits, with its reason, until every file is
  ready or removed. A picture with a model that can't see (`capabilities` without `vision`) gets
  the fix line (`ModelFix`), the filtered menu (`VisionModelMenu`) and Send text only; its "Sent
  without…" note shows on this visit only, and the draft is kept in the tab for a trip to Settings.
  A sent file opens beside the chat (`FileViewer`: a PDF at page 1 in the browser's own reader) or
  large (`PhotoViewer`); other kinds download. A shared link names each file, locked and private.
  Its tab order follows the layout, as the amended contract says: chips, the field, the fix line,
  then attach and the toolbar. A message with files isn't edited in place (editing with files is
  P1). The sent note sits 6 under the bubble rather than in it (MessageUser is a twin), so that
  message leaves out its hover copy and time; the warning chip's icon is 12 (the pen's 11 isn't a
  size Icon takes). On a phone every 44pt target is a hit area around the control, so chips stay 43
  high and the fix line's pills 32.
  Left out until the backend has them (BACKEND_TODO.md, "Chat files"): the type check before
  upload and its helper line, resuming, the estimate before a big read (G7), the read results
  (locked, scanned, damaged, partly read: G9), files Maya makes (G11), citations to a page with
  highlights (G12 steps 25 and 29), the share dialog's files row and files open to viewers (G16),
  and masking file names (M3).
- A chat's flows on a phone (Flow / Mobile Chat — Clarify → plan `GCvfD`, Plan → approve → act
  `G1tK6L`, Approvals & background `xvntx`, Errors & recovery `AyrHG`; UX contract
  `docs/ux/work/phone-chat-flows`): a reply's questions open in `PhoneClarifySheet` on their own;
  closed, they park as the `PhoneFlowBar` "{n} questions waiting · Answer" (UXP-002 G1) and come
  back on the same question; the thread keeps their folded line. A proposed plan is
  `PhoneDraftPlan` (DRAFT, or V{n} with the steps a revision added marked "+") with one bar ("Plan
  ready · nothing runs yet" or "Plan v{n} ready", each with Review & run: the bar opens the sheet and
  runs nothing, so the pen's S2.1 bar "{n} steps · {owners}" with Run plan is the sheet's sub-line)
  and `PhoneRunSheet`, whose choice goes as the person's message (D1); Keep planning puts "Changing the
  plan · v{n}" over the composer. Decisions are `PhoneDecision`, forms the pen's reminder card (a
  form with a date or time and how it repeats) or `PhoneFormCard` (any other, "Edit {title}"),
  opening `PhoneFormSheet`, approvals the Mobile / Approval Card with `PhoneApprovalSheet` ("Don't
  send" for a tool that sends, Decline for the rest, on both layouts: D5), quick replies
  `PhoneQuickReplies`, the crew at work `PhoneCrewWorking`, a stop `PhoneSupervisor`, and failures
  `PhoneErrorCard` (with `PhoneCutNotice`, `PhonePendingMessage` and `PhoneSignedOutSheet`); a new
  needs-you approval in another chat shows Mobile / Toast while the person is elsewhere in the app.
  Left out until the backend has them (BACKEND_TODO.md): a recommended answer and a question's
  helper line (nothing is picked to start; Skip leaves it "Skipped"), each step's owner, line and
  timing, the plan's estimate and "Finished in", a run mode, Edit and "Don't ask again" on an
  approval (D3), View in Gmail, Undo after Don't send, Discard after a stop, the failure's code and
  the provider's words, Summarise & continue, a content-filter kind (it reads "Couldn't reply"),
  the paused plan's failed step and "waits for step {n}", "reconnected · resumed at step {n}", and
  the lock screen (the note says the request waits "here and on Home", G2). Not wired yet on the
  phone, though the backend has them: the model sheet's key health ("out of credits", "key
  rejected"), the credits left and the masked key in the error card's meta (the chat page doesn't
  read connections). A one-of-many question offers "Something else…" on both layouts (D4). Copy changes from the pen: Skip, not the pen's "Don't send" on the
  questions' left button (G5); the draft's intro "Tell Nomi what to change. Nothing runs until you
  say so." without reorder or reassign (G3); an approval's time is when it was decided (the pen's
  14:06 is a slip). The answered line counts defaults in its mono summary ("· 1 default"), since
  ClarifyAnswered is the old app's twin; a sheet's 30 close takes a 44 target from BottomSheet. The
  banners (offline, back online, credits, the crew at work) stay pinned under the nav bar. The pen's
  sparkles icon on "Switch to Nomi credits" (Mobile / Error Card) and after "Make the plan" is left
  out: Nomi's UI rules ban sparkles. "Research only" says "Nothing shared." without the research
  steps the pen names (the plan doesn't say which steps research).
- The Chats page (Flow / Chats — Find a chat `hWIUV`, the Chats page section of Chat responses): every
  chat of the person's and each project's own chat once someone has written in it (it opens its project),
  880 wide. A row wears who answered last, or who works in it now with how long ("Sora is working ·
  00:42", counted from the backend's `working_since`; the list looks again every 15 seconds while one
  works), and the project it sits in when that project is in the workspace projects come from (a chat in
  another workspace's project has no tag: its name isn't listed). A project's own chat has no Move or
  Delete in its menu: it belongs to the project. Rename is in place, as in the chat's top bar (the pen
  draws only the menu). The loading rows show while Retry reads the list again (the first load comes with
  the page), with "loading your chats…" under them; the error names "Nomi's server", as Projects' does.
  A search or filter with nothing in it says so; a filter offers All again.
- The crew thinking live (Chat responses → Live thinking and Working byline; Flow / Chat — Watch the crew
  think `w6Uzf`): a working agent's byline reads "{model} · Working for 20s" and `LiveThinking` sits under
  it, closed, counting what it has thought; each agent working at once has its own byline and row. The
  count is words, counted in the browser (the backend sends no reasoning tokens). Nomi's model is the
  chat's; another agent's comes with its thinking phase, and none shows until it does. The open text
  holds at 240 while it streams (the pen draws it as long as its text), with no fade. A phone (Flow /
  Mobile Chat — Watch the crew think `cznmK`) uses the same row 12 under its Mobile byline.
- Images Sora makes (`ChatImages`, her approval card) never show what they cost: the owner's call (2026-12-06),
  which overrides "Cost always visible" for images. The line under them says how many; the approval says
  what's made, in the chat's language, without the provider.
- A chat's plan on a desktop (Flow / Chat — Plan → approve → act): a plan nothing runs yet shows its
  steps with Plan Approval under them (Run it, Research only, Keep planning). Run and Research only go
  through the backend's run route, which posts the go-ahead as the person's message, and Keep planning
  sends what to change. The Draft plan card (reorder, reassign, add, discard) isn't used: the backend
  can't keep those edits, and its props are the old app's twin, so its controls can't be hidden.
- The rest of a chat on a phone (Flow / Mobile Chat — Rich replies `XO7DI`, Manage chat & long threads
  `W3a8j`, Crew, memory & connections `YuWzO`; UX contract `docs/ux/work/phone-chat-more`). The pen draws
  these with the desktop's own chat cards (Cart, Selection, Link preview, Code, Reminder, Boundary, Memory,
  Follow-ups, the jump pill and the NEW divider), so a phone renders those as they are. What's the phone's
  own:
  - **Moving a chat:** `PhoneMoveSheet`: search, the projects, Move chat. Once the chat is in a project,
    the nav bar names the project under the title. The moved toast says the chat "stays private to you",
    not the pen's "Keluarga members can see it now": the backend keeps a filed chat private (`moveTargets`).
  - **Connecting an app:** `PhoneConnectSheet` opens on its own for the latest reply that asks to connect,
    and the card in the thread stays. Google and GitHub start their sign-in from it and come back to the
    chat (`?connected=google` says "Google connected" once). Any other app opens Connections, and
    answering yourself focuses the composer. Its lines say what holds for every app ("Only what this
    request needs is read", "Nothing is created or changed without asking", "Disconnect in You ›
    Connections"), not the pen's Calendar-only "Read-only access" and "Read events and free/busy times".
  - **A saved memory:** Edit opens Settings › Memory, and Undo forgets it at once (`DELETE …/memory/:id`),
    on both layouts.

  Left out (BACKEND_TODO.md): the hand-off line ("Nomi handed this to Dana · Ask Nomi") and the diff card
  with Apply and Reject.
- Projects on a phone (Flow / Mobile Projects) is the pen's list: `PhoneProjectsHeader` (the
  workspace pill opening the Workspaces sheet, how many people are in it, Invite to the workspace's
  page, the large title and New), `PhoneProjectSearch` with Sort (a sheet of `SheetOption`s), the
  filters as `PhoneFilters` chips (Needs you first while anything needs the person), and each project
  a phone `ProjectCard` whose ⋯ opens its sheet (the desktop menu's items, from `projectMenu`). New
  opens the New project sheet with the phone `ProjectComposer`. Tapping a project opens its own
  screen (`PhoneProjectDetail`: back to Projects, the hero, what broke with its action, Open
  workspace and Visit, what's in it, its chats, and asking Koda at the foot) with no tab bar under
  it (`phoneScreen`); the pen's picture of the app's own data ("Next prayer") is left out, as on a
  desktop. Stopping asks in an `ActionSheet` (Export first, Stop building, Keep building), a draft
  deploys from the `DeploySheet`, and deleting a project wants its name typed in the
  `DeleteProjectSheet`, and moving it picks among workspace cards in the `ProjectMoveSheet`, as the
  pen draws them. Loading and a list that couldn't load keep the search and filters (counts left
  out while there are none) over phone loading cards or the centred error with Retry; that error's
  line names "Nomi's server" where the pen writes "api.nomi.app": the app reaches the backend at
  its own internal address, which means nothing to the person. The card's sheet and the project's
  screen say its state ("deploy #6 failed · #5 still live", "Koda is changing it · #15 stays live")
  without the pen's "1 of 3" (Koda's step isn't given: BACKEND_TODO.md) and, under what broke,
  without the build's error (not given with the list, as on a desktop). Deleting says what the backend does: the pen's "Your code stays in
  your account for 30 days" isn't so (the files go at once), so the sheet says the code goes for
  good, to export first. The project's ask bar has no mic until voice notes come to the composers
  (UXP-001), and what's typed in it is 16pt (the pen's 15) so iOS doesn't zoom. The Workspaces
  sheet's note says "Projects and their chats" are shared, without the pen's "shared crew
  templates", as the desktop switcher does. Not yet:
  offline (the desktop has none either), Koda checking an app that's down from its own flow, and
  Import from GitHub (BACKEND_TODO.md). The sort isn't saved per workspace (the pen's "Saved for Trian's space"):
  nothing keeps it. The Workspaces sheet's "Join" for an invitation waits for that flow.
- The landing page (`/welcome`, Figma: Nomi Builder → 05 Marketing → "Landing v2 · Playful (ID)" 170:2766;
  work item `docs/ux/work/landing`) is drawn in the marketing design system, not Nomi.pen: its values live
  in `src/lib/landing/landing.css` under `[data-landing]` (Figma's variables), its components in
  `src/lib/landing/` with scoped styles, and its mascots are the app's own (`LandingMascot`
  hosts `Mascot`: the agent shapes, live with open-bot-avatar, drawn at 96 and filled to the page's
  sizes), not the design's flat drawings, so the page shows the crew people meet in v2. Its body copy is Geist (the design's Inter isn't shipped) and
  its buttons keep the design's uppercase labels. Every section but the waitlist is built: the nav, the
  hero, How it works, the crew, Own everything, the FAQ, the closing call and the footer, with the
  design's motion played once (the hops and floats loop; reduced motion stops all of it). Both composers
  and the FAQ's "Ask Nomi yourself" post to sign in, then a new chat with the words in it
  (`/chat/new?q=`). The FAQ, the closing call and the footer are built from their layers' metadata and the
  page's render (the Figma MCP's call limit stopped their design context), to check again when it can be
  read. Changed to what Nomi does: an export holds the code and its data tables (not "its change
  history"); the offline line (Ollama or LM Studio) is left out (Nomi connects Ollama Cloud only); the
  FAQ's answers after the first, which the design doesn't write, say what the product does; the footer
  links only what has a page (Cara kerja, Kru, Tanya-tanya: not Harga, Template, Panduan, Status or the
  Nomi Labs column) and its languages switch the page. The waitlist is left out (BACKEND_TODO.md). The
  dark (170:3097) and 390 (170:3425) frames wait for their design to be read; until then the page is
  light, and narrower screens reflow the desktop layout.
- The legal pages (`/legal`, `/legal/<doc>`; docs/ux/work/legal/20-pen-changes.md, built without a UX gate
  by the owner's call, docs/ux/bypass-log.md) wear the landing page's own nav and footer
  (`LandingNav`, `LandingFooter`), as the owner asked ("follow the current style landing page"), not
  the pen's drawing of a landing nav and footer (its links to Templates, Showcase, Pricing, Docs,
  Changelog, Status, the social icons and "All systems normal" have no pages). Their colours point at
  the app's tokens there, so the pages follow the person's theme; the lockup is drawn in place so its
  wordmark takes the text colour. The documents, their versions and dates are the backend's (edited
  in Admin, `/api/legal/documents`); "Riwayat versi" leads to the version history at the foot of the
  page (the pen draws only the link), and each older version has its page (`/legal/<doc>/v/<version>`).
  Unduh PDF is made on request (`/legal/<doc>/pdf`, pdfkit's Helvetica: no browser in the image), so a
  document edited in Admin downloads as it now reads. Its marketing type (52, 17, 24, 36, 18 and the 16 / 1.6 prose) lives in the
  pages' scoped styles, as the landing's does. The AI statement wears `bot`, not the pen's sparkles.
  A table's header row shows on a desktop (the pen draws a two-column table without one); a phone
  stacks each row. Settings › Terms & privacy leaves out "Download my data" and "Export all data"
  (no account export: BACKEND_TODO.md) and the tip "Changes save as you go" (nothing on it saves); its
  group names are sentence case, as on General. The consent gate's phone boxes are the design system's
  16 (the pen's 20 has no checkbox of its own).
- The crew column lists every agent the backend has, so eleven: Iris (the inspector), whom the pen
  doesn't draw, shows her initial in place of a mascot.

The Inbox (App / Inbox `BFoiZ`) is built on what the backend has: notifications and Kala's
reminders, with the work agents will do later beside them.

- Its cards' actions are the backend's: a notification opens where it points ("Open") or is marked
  read; a reminder that went off is done or snoozed for an hour. The pen's per-kind actions
  (Accept/Decline an invite, "Ask Koda to fix", "Open log") have nothing to call.
- No snooze on a reminder that's still ahead (the pen's alarm-clock tool): the backend's snooze
  moves a reminder to N minutes from now, which would bring an upcoming one forward.
- How it reaches you: a link to Settings › Notifications (`/settings/notifications`), where each kind of
  notice has its push, email and Inbox switches and quiet hours live; the pen's per-row switches here
  are left out so the settings are in one place.
- "Earlier this week · 5 read" is "Earlier" with its count: it holds everything before today the
  pages loaded so far reach, with "Show older" for the next page of notifications.
- The quick reminder's hint ("↵ add") runs 9px into the field's right padding, as the pen's does.

Settings (App / Settings / *) are built as their pages land; the settings nav lists only those
that exist, so it never links to a page that isn't there. On Profile (`U9Gnrg`):

- The heatmap shows days only: the pen's Daily / Weekly / Cumulative switch draws no Weekly or
  Cumulative view. "Most active" names the busiest weekday without the hours (the backend counts
  tokens by day: BACKEND_TODO.md).
- The Insights panel ("Save ~18% on Nomi", "You work late") is left out: nothing works them out
  (BACKEND_TODO.md). Models and crew share the row.
- The top bar's Preview public profile and Copy link wait for a public profile page in v2.
- The username's helper follows the backend's rules ("Letters, numbers, underscores and
  periods"); the pen's "Lowercase, numbers and dashes" sits under Display name, where it spills
  out of the field, and the backend refuses dashes.
- Discard has no icon and Save no arrow: the pen's (a users icon on Discard, an arrow outside Save's
  box) are pasted-in slips. Change photo shows an upload icon before its label.
- A featured project's tile is its initial: the pen draws a screenshot of the app, which Nomi
  doesn't keep. The grip opens Move up, Move down and Remove (there's no drag to reorder).

On General (`m7lvY1`), every row is one the backend can keep; the rest are left out rather than
drawn dead:

- The email row's Change and the Delete account row's Delete open dialogs the pen doesn't draw,
  from the design system's Dialog, fields and the code boxes. Change: the new address, then the
  code sent to it (nothing changes until it goes in; a used-up code starts over). Delete says what
  goes and asks for the password, or an emailed code ("Email me a code instead", the only way for
  an account without a password); a workspace only they own with others in it is named, linked to
  its page, to hand over first. Closed, this device is signed out and sign in says so. The pen's
  "Export first in Data & privacy" is left out (v2 has no such page). Formats and "Show tokens under
  replies" are left out: the backend keeps both, but nothing in v2 formats by region or shows tokens
  under replies yet, so the rows would do nothing. Crew updates has nothing to keep it, and Reduce
  motion is left out because the app follows the device's own setting.
- The Chat group: "New chats start with" picks who Home's To starts on (Nomi or a built-in crew
  member; the backend keeps it as `default_agent`), with that member's mascot in the select as
  drawn. "Enter sends" off makes Enter a new line and ⌘ or Ctrl+Enter send, in every composer, and
  the keys under Home's say so.
- Notifications is one row, Manage, that opens Settings › Notifications (designed in Nomi.pen and built
  without a UX gate by the owner's call): a table per group of each kind of notice by Push, Email and
  Web (Inbox), the backend's `/api/notifications/settings`. Channels that can't be switched off
  (receipts and plan changes by email and in Inbox; account notices in Inbox) are checked and dimmed,
  with the reason on the info mark; chat replies and reminders are pushes only. Quiet hours moved there
  too. On a phone each type is a row naming its channels, opening a sheet of switches.
- The password row's "Change" (or "Set password", for an account made with a code or Google) opens
  a dialog the pen doesn't draw, built from the design system's Dialog and fields: the current
  password when there is one, the new one twice, and "Forgot it? Reset it by email" for the emailed
  reset. Other devices stay signed in, as the backend keeps them.
- The Google row shows "connected" with Disconnect beside it (the pen shows no way to remove it);
  it's hidden when this Nomi doesn't offer Google.
- Group names are sentence case ("Account & sign-in"): the pen writes most in capitals in sans,
  which the type rules keep for mono labels, and its Notifications group is already sentence case.
- Related links only Inbox, and the tip says "Changes save as you go." without the pen's "Press ⌘Z
  to undo the last one" (there's no undo).

On Plan & usage (`C0og49`):

- A plan without a price shows "Coming soon" and "Join the waitlist" (the pen's Pro card), then
  "You're on the waitlist". A plan above yours with a price has "Upgrade to {plan}": a month, paid on
  the payment gateway's own page (the pen draws no checkout), with "Payments aren't open on this
  Nomi yet" where no gateway is set up. Coming back from it (/billing?payment=…), the payment's
  outcome leads the page: received, waiting (with the payment page again), expired, failed or
  cancelled. Billing leaves out the payment method for now.
- Spend is in dollars at list price, as the backend keeps it; the pen's "Rp 1.800 ≈ $0.11 · you
  paid Rp 0" needs an exchange rate and what was paid.
- An own key's row shows its masked key only: the pen's "Balance empty" and "Use Nomi allowance"
  have nothing behind them, and "Add a key" waits for Models & providers in v2.
- The plan tag reads "Free plan" and the plan's name "Free" from the backend; a price without a
  figure ("Free") isn't followed by "/ month".

On Models & providers (`RbTgo`, Connect `voUxB`):

- Providers show their initial (Nomi's own models, Nomi's mascot): v2 doesn't carry the providers'
  logos yet.
- The models table has no Context column and no Fast / Reasoning / Vision / Code tags: the
  backend's model options don't say them (BACKEND_TODO.md). This month's tokens come from usage.
- "Each crew member" (per-agent models) waits for Crew settings in v2.
- The Connect list has no Gateways / Direct / Local filters: the catalog's `kind` is the API a
  provider speaks, not those. Search, the groups and the letters stay.
- The backend checks a key with its provider as it connects, so the pane's one action is "Check
  and connect"; its models then start switched off (nothing says which are "recommended"), and
  Cancel after a check disconnects it again. Signing in to a provider (OAuth) isn't offered.

On Memory & context (`hANTE`):

- Topics are the backend's kinds of memory (Preferences, People, Routines, Goals, Facts), not the
  pen's subjects (Communication, Money, Work); each opens to its memories, to correct, confirm or
  forget. Strength is five steps of a memory's weight.
- You is the profile every agent reads (`MemoryProfile`): its size against the profile budget
  ("312 / 1,375 tok"), the person's initials, when it last changed, Edit in place (its size counted
  as it's typed, Save refused past the budget) and Clear, with Undo. Empty, it says Nomi writes it
  about daily; with Keep a profile off, that it's off.
- Learned by is the member who learned most of a topic (the latest of a tie), a dash where none of
  its memories says; each memory's line says who learned it too. The column is shown once any
  memory says, and left off on a phone (each memory says it there).
- The settings column (`MemorySettings`) is beside the topics from 1280 and under them below it:
  Learning's three switches and the Memory and Profile budgets, each saved as it changes; a budget
  only once it's in the backend's range, which the field says otherwise. Storage (Provider),
  Context & compression, Import from another AI and Forget everything are left out: nothing in the
  backend is behind them.
- The search sits in the page's header, not the top bar. Export downloads the memories as JSON.
- Telling Nomi to remember or forget starts a chat with it, where the crew keeps or drops it.

On Connections (`OBmgS`), the apps are the three the backend connects: Google Workspace, GitHub
and Hevy.

- Left out, with nothing behind them (BACKEND_TODO.md): "Search 120+ apps", the category pills,
  the catalog's groups (SUGGESTED FOR YOUR CREW, HEALTH & FITNESS…) and the apps in them, "Add MCP
  server" (top bar and the custom row), "Needs you" with Reconnect, and access per service on the
  chips: a chip names what the crew may use ("Gmail", "Repos · import").
- The top bar says "N connected" without "used by N crew members"; who uses each app is the crew
  member it's for (Tara for Google, Koda for GitHub, Raga for Hevy), and Google shows no time,
  since the backend doesn't record when it was last used.
- Manage opens a dialog with the account, what it can do and Disconnect (Google also changes what
  Tara may use); there's no page of its own. Adding Google or GitHub goes off to sign in; a GitHub
  token or a Hevy key is checked as it connects. Google says "not set up" where this Nomi has no
  Google client.
- GitHub wears the GitHub mark the design system already draws (`GithubMark`), Google the pen's
  mail icon and Hevy its dumbbell.

On Crew (`vVUeh`), the roster is the backend's crew in the pen's groups (Core: Nomi and the
Supervisor; Specialists; Custom: members an admin made). Iris, whom the pen doesn't draw, wears her
initial as a custom member does.

- Left out, with nothing behind them (BACKEND_TODO.md): "Add crew member", New member (`u377E4`)
  and Templates (`u2auTN`), the On switch and the more button in the header, "paused" and "draft",
  Permissions, soul.md (its file, versions and Edit) and Activity.
- A member's state is the backend's: "on" when idle, "working", "waiting on you" (warning) or "done".
- How a member works: Model (a picker for Nomi, the chat model, and Koda, the coding one, saved
  through Models & providers' actions; the others work on the chat's model), Steps in, and Now (what
  they're doing). The pen's "Default is deepseek-flash · Rp 410 this month" needs per-member spend.
- Personality has a Versions tab: the versions of how Nomi speaks, from the backend's history, any of
  which can be restored, drawn in the pen's soul.md block.
- The roster's search has no ⌘K (that's New chat's). The tabs' line runs under the tabs' 28 inset,
  not the pane's whole width.

On Workspaces (`l222Mz`), "You're here now" / "Switch to" mean where projects come from, the one
choice of workspace the backend keeps: the card says "Projects come from here" or offers "Use for
projects", and Defaults › New projects go to sets the same thing.

- Left out (BACKEND_TODO.md): Invitations, each card's faces and last activity, the templates count,
  PERSONAL, the card's menu, "Open Nomi in", and the top bar's Create workspace (the create card
  does it).

On a workspace's page (`wZm9B`), everything follows the backend's rules: owners and admins rename,
invite and take invites back; admins move people between member and admin; only owners make or
change owners; nobody changes or removes themselves (they leave); the last owner can't leave.

- Left out (BACKEND_TODO.md): "created by … · date", the shared template stat, each member's
  projects and activity, Resend, and deleting the workspace. Hand-over is making someone an owner
  from their role.
- "Copy invite link" sits on each open invite (a link needs an address), not in the invite box.
- Each member's role is a picker only where the person may change it, with Remove (asked first);
  the pen's more button on each row is that Remove.
- The top bar's "Switch workspace" is left out: the backend has no active workspace; the side tip
  says where projects' workspace is chosen.
- The invite box keeps what's typed as text when it loses focus: turning it into chips then moved
  the role cards under a click (a person picking Admin got Member).

On Projects (`JyWON`), the cards are the backend's projects: building while Koda is at work in
the project's chat ("Koda is changing it" once it's live), deploying while a publish started from
the card runs, live once it has an address, stopped when Koda left a build unfinished (files
written, never reported done: an imported project starts here too), else a draft.

- A card's one action (Act from the card `syolc`): Stop asks first and tells the project's chat to
  stop, as the chat's own Stop does; the dialog says what's kept without the pen's step counts (the
  build's steps aren't given), and the toast offers Resume. Resume asks Koda, in the project's
  chat, to carry on where it stopped. Deploy (a draft with files, where this Nomi has Shipyard)
  confirms with the address it'll get (a new one under the apps domain: the name is picked on the
  first publish) and its data; the pen's "Uses · 1 build · 26 of 30 left" is left out (no build
  allowance to read). The card then shows the publish with its time ("Koda is deploying · 00:24"),
  without the pen's Stop (a publish can't be cancelled), and the toast says it's live with Copy URL,
  or why it failed. Open on a live card goes to its workspace.
- What needs the person: a card whose chat has questions or approvals waiting on them is the pen's
  needs-answer card (Answer opens the project's chat); a live app the backend says is down after a
  crash is the down card (Ask Koda to check); a last deploy that failed is the failed card, saying
  the deploy still live (Ask Koda to fix). Check and Fix say it to Koda in the project's chat, and
  Needs attention holds these. The pen's failure reason ("build error in src/lib/pdf.ts") isn't
  given with the list; building cards show no step ("3 of 6") or file Koda is writing
  (BACKEND_TODO.md).
- The card menu (`M9O0iU`): Open, Visit, Rename, Duplicate, Move, Export, Settings, Share (once live), Take down (once
  live) and Delete. Share, Export, Settings and Take down open the workspace with that dialog or
  sheet open, as the flow says ("the same dialogs the workspace uses"). Move lists the workspaces
  the backend allows (never a personal one) and moves the project at once: the dialog's choice is
  the confirmation (the name the backend wants is the card's), and its note says the chosen
  workspace's owner gets the project, as the backend does, in place of the pen's "Trian approves
  the move"; so there's no "Waiting on the owner" (step 6). Rename edits the name on the card (F2),
  as the pen's renaming card draws it; Duplicate (⌘D) makes a copy in the same workspace (its
  files, stack, description and plan; not its publishing, data or people) and the toast opens it.
- The detail panel (`pgSon`) docks beside the list on a desktop of 1280 and wider (the first
  project in it, as drawn) and opens over the list below that, the phone's full width. Its
  picture of the app is the app's initial in its tint (Nomi keeps no screenshots). Code is the
  file count and stack (a commit, "main@a3f9c21", isn't given); Deploys counts the publishes that
  went live, with how long the last one took; Members is who can open it. Asking Koda for a
  change sends it to the project's own chat, where Koda builds it, not to a new chat as the pen draws
  (a chat moved into a project doesn't build it), so the field's note says where it goes.
- The first load comes with the page, so the loading cards show while Retry reads the list again.
  A list that couldn't be read says so with the status and time, and Retry; the toolbar waits
  (there are no counts to show). Offline (step 3) and Community are left out.
- Importing from GitHub (`qJxWu`) is left out: the backend imports a public repository into a
  project by `owner/name`, but can't list a person's repos, read a private one, or say what Koda
  found (BACKEND_TODO.md).
- The composer leaves the domain chip out where this Nomi has no base domain.

A project's workspace (Flow / Build — Sign in → live URL `o882RC`, Building and Live) is built in
steps; what isn't there yet is left out, not drawn dead:

- Publish (Workspace tools `U16wU`, steps 2–7) follows the backend's deploy overview: Ready with
  the count of changed files, Publishing with its time (the workspace looks again every few
  seconds), Failed with Retry (the live deploy stays up; the toast says why), Up to date. Where
  this Nomi has no Shipyard, there's no Publish and Deployments says publishing isn't set up.
  The confirm names the count, not the files (the backend counts them, it doesn't list them); the
  toast after a publish offers Roll back to the deploy before. The pen's "main@4be1c07" isn't
  shown: a publish has no commit, so a row says when and who.
- Domain (steps 8–9) is the app's own address under Nomi's apps domain: its row (live, linked),
  where it moves on the next publish, and, for the project's admins, Change address (the name
  checked as it's typed, with the hosting's reason and free names when it's taken). Before the
  first publish it says there's no address yet. A domain of the person's own (J2hPJ, Dd60u) sits
  under the app's address, waiting for DNS (the warning dot) or connected, with the records to set
  at the registrar (`DnsRecords`: each value to copy, found or waiting, when they were last checked
  and that they're checked every 5 minutes), the note on HTTPS, Check now, and for the project's
  admins Make primary (once every record is found) and Remove domain (asked first). The admins add
  one under "Use your own domain" once the app is live. The pen's "[hosting IP]" placeholders are
  the backend's real records. Until the hosting can serve more than one name, a domain's HTTPS says
  it's on its way rather than on (BACKEND_TODO.md).
- Monitor (step 10) shows what Shipyard measures of the live app over 1h, today or 7 days,
  refreshed every 30 seconds while open: requests, errors with their share, p95, and visitors in
  the place of the pen's uptime (not measured); requests per bucket; memory, CPU and bandwidth;
  the app's last lines. What wasn't measured says so, never 0. The pen's database size and its
  parsed log columns (method, path, status) aren't given: the log is the app's own lines.
- Database (step 11) reads a project's tables and the first 50 rows of one, from the development
  database (or, once published, the live one), read only: the statement is built on the server
  from a table the backend listed. Edit rows (the pen draws only the button) turns each cell
  outside the primary key into one that opens in place: Enter saves it through the backend (by the
  row's key, cast to the column's type; the database's reason when it refuses), Esc puts it back.
  A table without a primary key says why it can't be edited here. Download dump is the database
  shown, as a `.sql` file the backend writes. The pen's "showing 5 of 7" says the rows shown.
- Settings (steps 12, 15–17): Transfer, Take down and Delete, each through its dialog. Transfer goes
  to another workspace the person is in (the backend moves projects between workspaces, not to a
  person by email as the pen draws it), the project's name typed to confirm; Take down stops the
  live address (publishing brings it back); Delete wants the name typed, as the pen draws it,
  offers the export first, and Projects says it's gone. The pen's project-name field is left out
  (no rename: BACKEND_TODO.md).
- People (step 13) and Environment (step 14) open from Settings and close back to it. People is the
  project's workspace with each person's place on it: invite an address (can build & publish, can
  ask the crew, can view), change a role, take someone off, and who can open it (everyone in the
  workspace, or only the people added). Environment lists the variables' names (never their
  values), adds one (it applies on the next publish) and removes one. The pen's "INVITED" row for
  an invite still open isn't drawn: the project's members don't list open invites.
- Share (first flow, step 7) opens once the app is live: the link, its card (the project's name and
  description), and public or unlisted, which is whether it's on show in the community (the
  backend's showcase); Invite opens People. The pen's QR, embed and editing the card aren't there
  (no backend). Export (step 8) says what it holds (files and size, the database's tables, the
  variables by name), then a zip or one commit to GitHub (`owner/name`, made when asked, private
  when asked) with the GitHub connected in Connections. The pen's Share wears a download icon
  (pasted from Export): ours wears the share icon.
- Once a project is live the preview shows the live app, unless the project runs in the sandbox,
  whose preview shows the changes not yet published (below).
- Code (Code, terminal & phone preview `uR6dq`, steps 1–2) is the project's files in `CodeView`,
  read only, opening on the app's own page (the backend doesn't say which file Koda changed last);
  lines picked are quoted above the composer (`CodeQuote`, in `ChatView`) and sent ahead of the
  message. Its lines are coloured on the server (shiki, by the file's extension; plain for a file it can't read or one over 200,000 characters), and it fills the pane's height.
- Where the project runs in the backend's sandbox (and it may be used now), the workspace starts
  it on opening and keeps it awake while open; the preview shows the changes not yet published,
  with the sandbox's phase in words while it wakes and starts (and Start again once it stopped or
  failed). Its address holds a secret, so the URL bar says "changes not yet published" with no
  Open (the live app opens from the project bar). Terminal (steps 3–4) is the sandbox's own log as
  the backend keeps it, not runs with times: the pen's "run #2 · publish deploy #2" and each
  command's time aren't given, so the header names the dev server. A failed start sums up at its
  foot, and Ask Koda to fix quotes the error above the composer, to send as it is or with more.
- Elsewhere the preview shows the live app once there is one, or the project's own files when it's
  a static site. A framework's preview in the browser itself (WebContainer, the backend's
  `browser` runtime) isn't there yet: the pane says there's nothing to preview yet, and offers
  Preview and Code only.
- A site (Flow / Build — Landing page `WUiji`) uses the same workspace. Database shows only when the
  site keeps tables (step 3: "the tabs only show what this site has"). Share already leads with the
  card and its send-to apps, with no QR (step 4). Monitor (step 5) is the pen's: visits, form sends
  with their share of visits, P95 page load and uptime with how long it's been looked at; the bars
  count visits; "Where visits come from" stands in Resources' place, largest first. Its rows wear the
  globe: the pen's wear the resources' icons (memory, CPU), pasted from that section. What the site
  hasn't reported yet says so. The site reports through this app (`/hooks/sites/:id`, answered in
  server.js before SvelteKit, which reads no body without a content type, and the site's beacon
  sends none). The plan in the chat (step 2) is Koda's own.
- Building together (Flow / Build — Invite & build together `TnwQT`): inviting (steps 1–3) is
  Share's Invite, which opens People. While someone else has the project open, the bar shows your
  face and theirs (step 5) in place of your own. Pressing the faces lists who's here and where each
  is (step 7), with Follow (step 8): your view goes where they go, file by file, until Stop
  following, until you move on your own, or until they leave. Others' pointers show over the pane.
  Yours is only sent from the pane itself: a pointer over the preview frame belongs to the app
  inside it, which runs sandboxed. So a teammate sees your pointer over Code and Terminal, not over
  the running app. When two people's initials match, one face takes the name's first two letters
  (the faces are told apart by them). A teammate's message in the chat (step 6) wears their name and
  colour (by name: messages don't carry an id), with when and which crew member they asked.
  While more than one ask is waiting or running in the chat, the line of asks (step 9) sits at the
  end of the thread, read again whenever the chat moves on (a message, a turn starting, ending or
  moved up), never on a timer. It's `projects/AsksInLine`, drawn as the twin `build/RequestQueue`
  but for whose ask its button moves: a running ask can't wait and the next one is next already,
  so the pen's "Do Sari's first" beside Mario's running ask would do nothing. The button shows only
  for a teammate's ask waiting behind one of yours, and moves it up. A running ask says "running"
  without its time (the queue doesn't say when it started: BACKEND_TODO.md).
- Asking to publish (step 10): someone who can change the project but not publish it gets "Ask to
  publish" where Publish would be (also where this Nomi has no Shipyard, so the admins still
  hear), then "Asked to publish", which opens their request with Take it back. The pen draws no
  note, so none is asked for. An admin sees each request as the pen's card at the end of the chat:
  Publish approves it (publishing as the admin; where the publish can't start, the backend's
  reason is said and the request stays open), Review in preview opens the preview. Decline, which
  the pen doesn't draw, sits under the card, so a request never waits forever; the person who
  asked hears whether it was published or declined. The card's meta is the note, the files
  waiting to go live and when it was asked: the pen's "built and tested in the preview" and the
  "Sari's ask built in the preview · 2 files · tests pass" event above it have nothing behind them
  (BACKEND_TODO.md). On a phone the bar's ask is its icon, so the project's name keeps its room.
- The chat pane is the project's chat itself (`ChatView`), as on its own page; its header's history
  and collapse buttons are left out, and it names Koda and Nomi as the crew building.
- On a phone (Flow / Mobile Build: Sign in → live URL `zM0xh`, Workspace tools `tJh5G`, Landing page
  `yY8qf`, Roll back & hand-over `Wv14s`, Code, terminal & phone preview `r3IvZk`, Invite & build together
  `L8dgcS`) the workspace is the phone's own screen below 768, not the split squeezed. Both layouts read
  one `Workspace` (`projects/[id]/workspace.svelte.ts`: the deploy overview and its poll, the sandbox, the
  live link, the asks and requests, every tool's state and action), and only one is mounted. The phone
  (`projects/[id]/PhoneWorkspace.svelte`) has `PhoneWorkspaceNav` (the publish pill in every state: a
  member's ask is its icon, a viewer's pill a state with nothing to press; the desktop gives viewers the
  same since F1), Chat | Preview (the chat stays mounted under the preview, so switching never
  reconnects it), the presence strip and follow bar, the preview full width with Phone / Desktop (1440
  scaled to fit) and `PhoneAskBar`. ··· opens the desktop's tools as bottom sheets in its order, one at
  a time (one opened from Settings goes back to it); the confirms that can be undone are action sheets;
  Code, a file, Terminal and a failed publish's log are pushed screens. Toasts sit at the top
  (`PhoneToastRegion`). Database is read only (D4), Monitor is today (D5), Settings has no Name row
  (D3), and a build starts from Projects › New (D2). Left out, with the pen's slips: the pen's
  `deploy #2` over a `deploy #1` card (`bR1XV`), its lock-screen times (`I8tuK0`, `z0NpLc`), "Can edit"
  (`OgP6t`: the desktop's role words), "Ask Koda about this screen" (`I6z3D6`, `yS6ev`: the frame is
  sandboxed, so it's the pen's own "Ask Koda for a change…"), "~3 min left" (`SaEJ7`) and "About 5 min"
  (`jXfT8`) (no estimate), and the flow header's "ACCEPT TRANSFER → HANDED OVER" (`Wv14s`), which has
  no steps. Also left out, nothing behind them (BACKEND_TODO.md): the line a teammate is on, Stop on a
  running publish, the lock-screen push on the web, commits and RECENTLY CHANGED in Code, a running
  ask's time, PRE-ORDERS, QR and embed, the build allowance (`AqQ3n`) and a schema-change review
  (`CY7CO`). A publish's live and failed cards come from the deploy overview (the newest failed publish
  with its step, message and log; the live card for a publish that went live while the workspace was
  open), not from the chat's `project_event` block, which `ChatView` doesn't render yet. A role is
  changed from a sheet and someone is taken off after an action sheet; Transfer lists the workspaces
  as sheet options; Delete is the built `DeleteProjectSheet`. `AskQueue` (the twin) offers its button
  on the ask that's next, so the phone offers Let … go first only when that one is the teammate's ask
  behind yours. The Usage sheet (tokens & cost) isn't on the phone's ··· yet: the pen draws no row. Nor is Sora's Design pane (the desktop's Design tab, once a project has previews or
  directions): the pen draws no phone frame for it.
- Presentations and videos are projects too (Flow / Presentation Studio `eUQ70`, Video Maker Studio
  `dVvzU`): Projects shows them with their kind's card and panel, and the composer's kind switch starts
  one. A presentation opens in Presentation Studio inside the app's frame: its slides (each the deck's
  own page in its preview mode, sandboxed), the slide with where the deck is and its notes, Present and
  Approve, and Sora's chat beside it. Export is the pen's menu (PDF, or PowerPoint with the notes kept),
  rendered by the backend (`nomi-render`) while the person keeps working, then the toasts: making it,
  ready with the file's name, size and Download, or what went wrong with Try again. The making toast
  reads "version 4 · you can keep working", not the pen's "slide 5 of 12 · 00:14": the render doesn't
  report its progress, and a toast doesn't change once shown (the store is the old app's twin). The
  panel's Files row still reads a dash: exports aren't listed (BACKEND_TODO.md). A video opens in
  Video Maker Studio (Screen / Watch it `j2hkNi`): its scenes down the side, the video (its own page,
  sandboxed, played by the backend's video runtime, which reports the time and the scene back), the
  controls, the scene's notes (`data-notes` on its host; its name is `data-name`, else its id written
  out), Export MP4 with the same toasts, Approve, and Sora's chat. The size and rate read the short
  side ("1080p · 30 fps" for a 1080 × 1920 video too).
  On a phone each studio is the pen's own screen, not the desktop's squeezed (Flow / Mobile Presentation
  Studio `kchOv`, `PhonePresentationStudio`; Flow / Mobile Video Maker Studio `skj4u`, VideoStudio's phone
  branch): back to Projects with no tab bar, the title at 22 and what it is, the slide or video the
  screen's width, then for a deck the arrows (or a swipe), the strip of slides and the notes, for a video
  its controls, the scenes and the scene's notes; at the foot Present · Export · Approve (a video's Export
  MP4 · Approve) and Sora's ask bar, which opens the chat under its own nav bar, "Message Sora" in its
  composer (back returns to the studio). A deck's Export is the pen's sheet. Approved reads "Approved" in
  Approve's place, dimmed (the pen draws no approved state). Left out: the back bar's ⋯ (the pen draws
  nothing behind it), and, while Sora makes it, the pen's "Writing slide 7 of 12 · 01:12" or "Making
  scene 2 of 3" with its live step and the scenes still to come (the backend doesn't say which): it says
  Sora is making it, and the ask bar stays.
- The chat is 520 wide as the flow draws it, dragged between 360 and 720 by the resize handle:
  `ProjectWorkspace` lays it out. The shells' `WorkspaceShell` (440, fixed) is a twin of the old
  app's and stays as it is.

## 10. Running

- `npm run dev`: http://localhost:5175 (the gallery at `/design-system`; the old frontend keeps
  5173). `npm run preview`: 4175.
- `npm run build:gallery`: the docs and sheets alone as static files in `build-gallery/`, working
  from any path on any static host (`e2e/gallery-static.e2e.ts` serves it under a nested path).
- The docs site ships with each release: `release.yml` (`build-and-push-docs`) builds the static
  copy and pushes it to the Shipyard registry as a static bundle, which the docs site on Shipyard
  serves. `npm run docs:deploy` can still publish the same copy to Cloudflare Pages by hand (needs
  `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, or `npx wrangler login`).
- `npm run test:twins`: the old app's twin-parity test (`frontend/src/lib/dsParity.test.ts`) run on
  this app's Vitest. The old frontend keeps copies of `src/lib/ds/{build,chat,conversation,mobile}`
  and a few shared modules, so those files aren't edited in flow work; CI runs this on every PR.
