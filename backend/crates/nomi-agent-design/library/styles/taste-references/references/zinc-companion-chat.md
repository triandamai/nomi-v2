# Taste Card: Zinc Companion Chat
- **Category:** AI & Agents | **Archetype:** soft-consumer | **Mode:** light | **Fonts:** Inter
- **Best For:** conversational AI apps, chat companions, consumer messaging, onboarding modals

An analysis of this reference's design language — a quiet zinc-grey product shell where a single near-black pill carries every call to action, a rounded white sign-up card floats over a faded character video, and the company pages switch to this system...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #f4f4f5;
  --taste-surface: #fafafa;
  --taste-ink: #ffffff;
  --taste-ink-muted: #585962;
  --taste-line: #d9d9df;
  --taste-accent: #202024;
  --taste-accent-ink: #fafafa;
  --taste-primary-deep: #131316;
  --taste-canvas-soft: #f8f8f8;
  --taste-black: #000000;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 24px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **body:** `Inter` — 16px / w400 / lh 24px
- **button:** `Inter` — 14px / w400 / lh 20px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **display-hero:** `Inter` — 36px / w600 / lh 40px / ls -0.72px
- **display-page:** `Inter` — 36px / w700 / lh 40px
- **statement:** `Inter` — 36px / w400 / lh 40px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `12px`, lg: `24px`, xl: `28px`, pill: `30px`, frame: `32px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.pill}`, padding 0px 16px, 40px tall. No border or shadow; 12px left of "Login".
- Transparent fill with a 1px `{colors.hairline}` border, `{colors.primary}` label in `{typography.button}`, `{rounded.pill}`, padding 0px 16px, 40px tall, 80px wide; otherwise identical...

## Do & Avoid
- Use `button-primary-pill` in `{colors.primary}` for the one action that matters on a screen, and keep its label at weight 400.
- Pair the filled pill with `button-outline-pill` when a second action is needed; the 1px `{colors.hairline}` border is enough.
- Give auth actions their own shape: `button-auth-dark` and `button-auth-outline` at `{rounded.sm}` and 50px, never the header pill.
- Build story and topic cards as `{colors.black}` panels with `{colors.white}` type and this system corners, an image tile on top.
- Keep the page on `{colors.canvas}` and let the black footer and black cards create contrast.
