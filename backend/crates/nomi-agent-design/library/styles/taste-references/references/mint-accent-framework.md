# Taste Card: Mint Accent Framework
- **Category:** Developer Tools & IDEs | **Archetype:** dark-technical | **Mode:** dark | **Fonts:** Outfit, Inter
- **Best For:** open-source web frameworks, dark documentation hubs, single mint-green accent

An analysis of this design language — a dark-native developer site on near-black neutrals, where Outfit display headlines, a single mint-green accent and hairline-ringed panels frame code windows, module and template catalogues, and long-form documentation...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #0a0a0a;
  --taste-surface: #0f0f0f;
  --taste-surface-2: #091f16;
  --taste-ink: #fb848e;
  --taste-ink-muted: #a1a1a1;
  --taste-line: #262626;
  --taste-accent: #00dc82;
  --taste-accent-ink: #171717;
  --taste-success: #00dc82;
  --taste-warning: #fdc700;
  --taste-danger: #ff6467;
  --taste-sans: 'Outfit', system-ui, -apple-system, sans-serif;
  --taste-radius: 8px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Outfit` — 72px / w500 / lh 72px / ls -1.8px
- **card-title:** `Inter` — 18px / w600 / lh 28px
- **body:** `Inter` — 16px / w400 / lh 24px
- **button:** `Inter` — 14px / w500 / lh 20px
- **caption:** `Inter` — 14px / w400 / lh 20px
- **heading-xl:** `Outfit` — 48px / w500 / lh 48px / ls -1.2px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `6px`, md: `8px`, lg: `12px`, xl: `16px`.
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.sm}`, padding 8px 12px, 40px tall. No border or shadow; `button-subtle-lg` sits immediately to...
- `{colors.primary}` fill, `{colors.on-primary}` label in `{typography.button}`, `{rounded.sm}`, padding 6px 10px, 32px tall, with a trailing arrow icon.

## Do & Avoid
- Keep the page on `{colors.canvas}` and separate sections with a `{colors.hairline}` rule, not with lighter bands.
- Reserve `{colors.primary}` for the main path: `button-primary`, active links, `badge-official` and the second headline line.
- Use `button-white` for secondary section CTAs on dark bands, paired with `button-outline` when two actions sit this system.
- Draw button and input edges as 1px inset rings in `{colors.hairline-strong}`; cards use `{colors.hairline}`.
- Set headlines in Outfit 500 with the negative tracking of `{typography.display}` and `{typography.heading-xl}`.
