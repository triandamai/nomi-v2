# Interactive Showcases

Adapted from `Atharvsinh-codez/REA-Web` (`interactive-showcases`, MIT). A showcase is any section a visitor can operate—feature tabs, FAQ accordions, testimonial carousels, monthly/yearly pricing switches, before/after comparison sliders, copyable code samples, scripted product demos, disclosure menus, or lightbox dialogs. A static picture of tabs or sliders is not a showcase.

## 1. Workflow: Inventory -> Decide -> Collect -> Build -> Verify

1. **Inventory every showcase & its states:** Look past ARIA roles—many inspiration sites build tabs or sliders from plain elements; inspect screenshots for label rows above panels, prev/next arrows, pagination dots, `+`/chevron triggers, billing toggles, or play buttons, and record one row per widget:

   | Showcase | Pattern | States | Trigger | Auto-plays | Source |
   |---|---|---|---|---|---|
   | Feature switcher | tabs | Overview, Preview, Export | click, arrow keys | no | observed |
   | FAQ list | accordion | 6 items, 1 open at a time | click, Enter/Space | no | inferred |
2. **Decide Working Widget vs. Media:**
   - Anything a visitor can operate in the design or reference **must operate** in Koda's build.
   - Static device frames, product screenshots, or dashboard pictures with no interactive controls stay images.
   - Canvas, WebGL, Lottie, or 3D scenes stay captured media unless rebuilding them is explicitly requested.
   - Third-party embeds (video players, calendars) load lazily—never scrape or hand-copy their scripts.
3. **Collect every state into a typed array:** Store every panel, slide, or answer in a typed data array beside the component (never inline scattered strings). Label unobserved states **Inferred** and keep them minimal—never invent testimonials, partner logos, prices, or metrics.

## 2. Real Accessible DOM Patterns

Use established accessible primitives (`bits-ui` / `shadcn-svelte` / Radix / Base UI) or native HTML first. Never hand-roll focus traps when a native element handles them.

| Showcase | Pattern | Real Accessible DOM & Roles | Keyboard Contract |
|---|---|---|---|
| Feature or code switcher | Tabs | `role="tablist"`, `role="tab"`, `role="tabpanel"`, `aria-selected`, `aria-controls`, `aria-labelledby`, `tabindex` (`0` active, `-1` inactive) | `ArrowRight`/`ArrowLeft` (or `Up`/`Down` if vertical) move focus, `Home`/`End` jump, `Tab` leaves tablist |
| FAQ / expandable rows | Accordion | `<button type="button" aria-expanded aria-controls>` + panel, or native `<details name="faq">` | `Enter` and `Space` toggle |
| Testimonials / galleries / logos | Carousel | CSS `scroll-snap-type: x mandatory` list (`touch-action: pan-y`) + focusable Prev/Next `<button>`s | Buttons focusable; `ArrowLeft`/`ArrowRight` step when list is focused |
| Monthly / yearly pricing | Toggle | `<button role="switch" aria-checked>` or `<fieldset>` radio group | `Space` toggles switch; Arrow keys move radio group |
| Before & after comparison | Range slider | `<input type="range" min="0" max="100">` layered over two stacked images | `ArrowLeft`/`ArrowRight` move split handle smoothly |
| Code snippet | Copy button | `<button type="button">` + `aria-live="polite"` status + 1.5s check icon swap | `Enter` and `Space` copy |
| Looping product demo | Scripted demo | Real DOM driven by a deterministic timeline | Explicit Pause `<button>`, pauses on hover & focus, frozen under reduced motion |
| Nav dropdown / mobile menu | Disclosure | `<button aria-expanded aria-controls>` + panel | `Escape` closes and returns focus to trigger |
| Lightbox / video modal | Dialog | Native `<dialog>` opened with `.showModal()` | `Escape` closes, backdrop/focus trap native, focus returns on close |
| Video section | Native video | `<video poster="..." controls>` | Native media controls |

## 3. Zero-CLS & Resilience Invariants

- **Reserve tallest-state height (zero layout shift):** Switching tabs, slides, or billing intervals must never jump the page below. Stack panels inside one CSS Grid cell so the container automatically holds the tallest panel's height, keeping inactive panels unfocusable and hidden from assistive tech (`visibility: hidden` + `aria-hidden="true"` + `inert`, never `display: none`):
  ```css
  .panel-stack { display: grid; }
  .panel-stack > .panel { grid-area: 1 / 1; }
  .panel-stack > .panel[data-active="false"] { visibility: hidden; pointer-events: none; }
  ```
- **Server-rendered default state:** Render the first/default state directly in SSR HTML so the section is complete before JavaScript hydrates and matches static reference screenshots identically.
- **Single source of state truth:** Keep active index/toggle state in one component store; sync to URL hash or query parameters only when the design or user explicitly asks for deep linking.
- **Autoplay pause & reduced-motion contract:** Any auto-advancing tab bar, demo, or carousel **must**:
  1. Provide a visible Pause/Play `<button>` with an accessible label.
  2. Pause automatically on pointer hover and keyboard focus-within, and stop permanently once a visitor clicks or presses a key on a control.
  3. Stop advancing when scrolled off-screen.
  4. Render a clean, static, readable default state under `prefers-reduced-motion: reduce`.
- **SVG-only controls & inert forms:** Prev/Next chevrons and close icons are crisp SVGs (`currentColor`) with accessible names (`aria-label="Previous slide"`). Keep any embedded sign-up or checkout preview forms inert or clearly mocked unless an authorized backend exists.

## 4. Verification & Exit Checks

Before marking a showcase complete, verify every item in a real browser at desktop (`1280px`) and mobile (`390px`):
- [ ] Every tab set passes as `WORKS` with `Arrow keys move focus: yes` (`ArrowLeft`/`ArrowRight`, `Home`, `End`; `Tab` exits cleanly).
- [ ] Every accordion reports `OPENS and closes` via click, `Enter`, and `Space`, with `aria-expanded` updating accurately.
- [ ] Every carousel advances via Prev/Next buttons, touch swipe (`touch-action: pan-y`), and keyboard without horizontal page overflow; total widget counts match or exceed the reference.
- [ ] Switching any showcase state causes `0px` vertical jump (no CLS) on content below it.
- [ ] Autoplay sections expose a pause control, pause on hover/focus, and sit still under `prefers-reduced-motion: reduce`.
- [ ] Initial default render is complete with JS disabled and matches the approved static layout.
