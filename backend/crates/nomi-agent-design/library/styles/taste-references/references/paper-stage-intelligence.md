# Taste Card: Paper Stage Intelligence
- **Category:** AI & Agents | **Archetype:** light-editorial | **Mode:** light | **Fonts:** Inter
- **Best For:** flagship AI product launches, editorial monochrome storytelling, full-bleed media essays

An editorial, library-like marketing system anchored on a near-monochrome stage — black ink, paper white, and a single soft-gray utility surface — that lets full-bleed photography and gradient-mesh artwork carry every chromatic note. The proprietary Sans...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-ink: #000000;
  --taste-line: #e5e7eb;
  --taste-accent: #000000;
  --taste-accent-ink: #ffffff;
  --taste-charcoal: #333333;
  --taste-graphite: #47484f;
  --taste-ash: #707070;
  --taste-steel: #767881;
  --taste-soft-cloud: #f1f1f1;
  --taste-sans: 'Inter', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display:** `Inter` — 48px / w500 / lh 1.16 / ls -1.44px
- **caption:** `Inter` — 13px / w500 / lh 1.0
- **heading-l:** `Inter` — 28px / w600 / lh 1.21 / ls 0.3px
- **heading-m:** `Inter` — 22px / w500 / lh 1.26 / ls -0.22px
- **heading-s:** `Inter` — 18px / w500 / lh 1.32 / ls -0.18px
- **body-lg:** `Inter` — 17px / w400 / lh 1.65 / ls -0.17px

## Shapes, Elevation & Component Signature
- **Corner Radii:** xs: `4px`, sm: `6px`, md: `12px`, lg: `24px`, xl: `40px`, full: `9999px`.
- **Gradient mesh artwork** (the GPT-5.5 launch panel, hero blocks across `this reference/overview`) functions as the system's primary atmospheric register — soft pastel-to-saturated...
- **Documentary photography** (people in fields, in workshops) appears in the Stories grid; images are always full-bleed inside their card with no inner padding, sitting directly above a...
- **Base unit:** 8px (`{spacing.xxs}`).
- **Tokens:** `{spacing.xxs}` 8 · `{spacing.xs}` 10 · `{spacing.sm}` 12 · `{spacing.md}` 16 · `{spacing.lg}` 20 · `{spacing.xl}` 24 · `{spacing.xxl}` 32 · `{spacing.section-sm}` 48 ·...

## Do & Avoid
- Reserve `{colors.primary}` for primary CTAs, headlines, and the wordmark — let everything else read in canvas + soft-cloud.
- Keep all interactive controls (buttons, inputs, chips, social-auth) on `{rounded.full}`. The pill is the system's recognition shape.
- Use `{rounded.sm}` (6px) for content cards. The contrast between pill controls and softly-cornered cards is the structural signature.
- Set every text role in `{typography.display}`–`{typography.body-md}` with negative tracking — tightness is the brand voice.
- Let imagery carry color. Story-card photos, hero gradient meshes, and brand-icon illustrations supply every chromatic note.
