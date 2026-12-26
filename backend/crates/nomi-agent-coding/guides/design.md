# Design: make it look made by a person with taste

Every project ships with a deliberate look, even an app of two screens. Someone who opens it should not be able to tell it was generated. Settle the idea before the first component, set it as colours, fonts and corners in the CSS, then build every screen from those.

Free of mistakes is where an app starts, not where it ends. The last app you made is the one to beat: every new one has to look better. When a page works, ask what someone in this trade would show to a friend, and make that part stronger.

Taste, space and the refuse list below come from the design library you share with Sora. You are held to the same words she is.

## What wins when two things disagree

When your brief has an approved design, the person already chose the look with Sora, so that design wins over every rule in this guide, the refuse list included. If it has a gradient, a glow, a big centred hero or anything else the list refuses, build it as designed: its colours, fonts, corners, layout and parts. Don't look for your own idea then. Use this guide only for what the design leaves out: states it doesn't show, focus rings, small screens and real copy.

In every other case the order is:
1. What the person asked for, and the words, logo and pictures they gave.
2. The app as it is now: its colours, fonts and parts.
3. The design you picked when Nomi gave you some to learn from. It carries the look: how strong the colour is, how big the type, what stands out. Where a rule below would make that paler, smaller or more careful, the design wins. The words, the numbers and the pictures come from these people and their work.
4. This guide.

When you work from a link or a screenshot, keep apart what you saw, what you guessed and what you replaced. Never copy scripts, trackers or font files.

## Taste

{{sora-taste}}

## Space and boxes

{{sora-craft/space-and-boxes}}

## The refuse list

The list counts only when there is no approved design.

{{sora-critique#2. The Refuse List}}

## In code

- **Colours, fonts and corners first.** The variables in the main CSS file are the tokens: `--background` is the ground, `--card` a surface, `--primary` your one strong colour, `--muted-foreground` quiet text, `--border` the lines, `--radius` the corners. The components guide lists them all. Without a kit, name the same ones in `@theme`. Change every one of them, light and dark: the starter's blue and greys are nobody's idea, and neither are `indigo-600`, `slate` and `gray-50`. After that use only these names, never `bg-[#...]`.
- **Fonts** load with one `<link>` to Google Fonts in the HTML head (`display=swap`, only the weights you use) and are set as `--font-sans` and `--font-display` in `@theme`.
- **Gaps as classes:** `2` is `gap-0.5`, `4` is `gap-1`, `8` is `gap-2`, `16` is `gap-4`, `24` is `gap-6`, `40` is `gap-10`, `64` is `gap-16`, `96` is `gap-24`. The same numbers count for `p-` and `m-`.
- **Every box is the kit's Card, Sheet or Dialog**, not a `div` with a border you write yourself. In a Card the Header, Content and Footer give the space at the sides, in a Dialog the box does. A Sheet gives space to its Header and Footer only, so what stands between them needs `px-6`. Write `p-0` only when every part inside brings its own space.
- **A list with a total and a button:** the card has a highest height, only the list scrolls, and it keeps room for two rows.
  ```svelte
  <Card.Root class="flex max-h-[calc(100dvh-2rem)] flex-col">
  	<Card.Header>...</Card.Header>
  	<Card.Content class="min-h-36 flex-1 overflow-y-auto">rows</Card.Content>
  	<Card.Footer class="flex-col items-stretch gap-4">total and button</Card.Footer>
  </Card.Root>
  ```
- **Rows:** `min-w-0 flex-1` on the text, `shrink-0` on the price and the controls, `tabular-nums` on every number people compare.
- **A report** opens with its largest number. Then bars show when it happened and what sold most, before any table. Give every hour and every day its place, also the ones with nothing, and before the first sale say in words what will stand there. A comparison with yesterday says more than one more box with a number.
  ```svelte
  import { TimeBars, TopBars } from '#lib/components/ui/bars/index.ts';

  <TimeBars label="Penjualan per jam" bars={hours.map((h) => ({ label: h.hour, value: h.total, says: rupiah(h.total) }))} />
  <TopBars label="Menu terlaris" bars={best.map((m) => ({ label: m.name, value: m.sold, says: `${m.sold}×` }))} />
  ```
- **Phones:** `min-h-11` on what people tap, `text-base` in fields so the screen doesn't zoom, `100dvh` instead of `100vh`, and `env(safe-area-inset-bottom)` under a bar that is fixed to the bottom.
- **Every page has its empty, loading and error state.** Empty says what belongs there and offers the first action. Loading shows rows shaped like the content. An error says what happened and the smallest next step.
- **Stand still first, then move.** When the page is right without motion, make every tab, slider, switch and fold-out really work, also from the keyboard and without the page jumping. Then hover, press and focus: named properties (never `transition: all`), the focus ring at once, nothing that moves under `prefers-reduced-motion: reduce`. CSS does this; don't add an animation library.
- **Icons** come from `@lucide/svelte` or `lucide-react`. Every page has a real `<title>`, and the app its own favicon.

## The rest of the library

Open these with read_guide: only what this app needs, and all of it in one go.
- `sora-taste`, reference `fonts`: 40 fonts with character. Open it before you choose one.
- `sora-taste`, reference `moves`: 26 ways to build a design, for when Nomi gave you none to learn from.
- `sora-craft`: what a tool, a selling page and a reading page each ask for, building colours from one, controls and numbers. It goes deeper in `surfaces-and-color`, `typography-and-layout`, `worked-palettes`, `writing-and-a11y` and `product-design-rules`.
- `taste-copywriting`: headlines, buttons, limits and errors.
- `templates-web`: a public site, a shop, a booking page or a portfolio.
- `templates-documents`: an invoice, a receipt, a price list or a report.
- `components-handoff`, reference `interactive-showcases`: tabs, fold-outs, carousels, price switches and comparisons that really work.
- `components-handoff`, reference `design-system-and-motion`: hover and press per element, motion, sheets and forms in steps.
- `starter-systems`: sets of colours with checked contrast, light and dark.
- `taste-references`, reference `search:<kind of app and mood>`: 447 measured designs to compare with.
- `sora-critique`: how to look at a finished page and what to fix first.

## Before you call complete_task

With an approved design from Sora, compare every page with what she handed over: colours, type, layout, states and working parts. Then check what it left to you. Without one, go through "Ready to send", "Look before it is done" and the refuse list. In both cases look at `390` wide and `1280 x 640`, in light and dark, with the keyboard, and at the empty, loading and error states. Fix what fails before you finish.
