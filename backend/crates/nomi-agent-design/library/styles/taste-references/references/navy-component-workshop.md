# Taste Card: Navy Component Workshop
- **Category:** Developer Tools & IDEs | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter
- **Best For:** design-system catalogs, UI component sandboxes, white docs with navy showcase

An analysis of this design language — a developer-tool site that opens on a midnight-navy home page lit by pink, orange and blue glows, then switches to bright white catalog and documentation pages built from thin zinc hairlines, Nunito Sans and a single...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #0d1026;
  --taste-ink: #0d64ca;
  --taste-ink-muted: #e2e8f0;
  --taste-line: #e4e4e7;
  --taste-accent: #029cfd;
  --taste-accent-ink: #ffffff;
  --taste-action-blue: #1778e9;
  --taste-brand-pink: #ff4785;
  --taste-glow-orange: #fc511f;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 6px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 56px / w700 / lh 70px
- **body:** `Inter` — 16px / w400 / lh 24px
- **caption:** `Inter` — 12px / w400 / lh 16px
- **heading-lg:** `Inter` — 40px / w700 / lh 48px / ls -0.4px
- **heading-xl:** `Inter` — 36px / w700 / lh 40px
- **heading-md:** `Inter` — 24px / w700 / lh 32px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, xs: `4px`, sm: `5px`, md: `6px`, lg: `22px`, pill: `42px`.
- `{colors.canvas}` fill, `{colors.ink}` label in `{typography.button-lg}`, `{rounded.full}`, padding 0 24px, 48px tall. No border or shadow; it is the only white-filled control in the hero.
- Transparent with a 1px white border, `{colors.on-primary}` label in `{typography.button-lg}`, `{rounded.full}`, padding 0 24px, 48px tall, with a small copy icon after the command.

## Do & Avoid
- Use `{colors.primary}` for every text link and active state, on navy and on white alike.
- Make header and hero controls pills at `{rounded.full}`; keep cards at `{rounded.xs}` to `{rounded.md}`.
- Separate cards with 1px borders (`{colors.hairline-strong}`, `{colors.hairline-slate}`, `{colors.hairline-midnight}`) instead of shadows.
- Pair a white `button-hero-light` with a white-outlined `button-hero-outline` on the navy hero.
- Switch the header "Get Started" between `button-header-light` on navy and `button-header-graphite` on white.
