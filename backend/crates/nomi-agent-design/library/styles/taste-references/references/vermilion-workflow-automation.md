# Taste Card: Vermilion Workflow Automation
- **Category:** Productivity & SaaS | **Archetype:** bento-product | **Mode:** light | **Fonts:** Inter Tight, Inter
- **Best For:** workflow automation SaaS, no-code integration builders, warm orange and cream surfaces

An inspired interpretation of this design language — a workflow-automation platform whose surface combines warm-cream neutrals (`#fffefb` canvas, `#f8f4f0` soft cream) with deep coffee ink (`#201515`) and a single saturated orange CTA accent (`#ff4f00`);...

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fffefb;
  --taste-ink: #201515;
  --taste-accent: #ff4f00;
  --taste-accent-ink: #fffefb;
  --taste-ink-soft: #2f2a26;
  --taste-ink-mid: #36342e;
  --taste-body: #605d52;
  --taste-body-mid: #939084;
  --taste-mute: #c5c0b1;
  --taste-canvas-soft: #f8f4f0;
  --taste-sans: 'Inter Tight', system-ui, -apple-system, sans-serif;
  --taste-radius: 12px;
  --taste-pill: 9999px;
}
```

## Typography & Open-License Swaps
- **display-xl:** `Inter Tight` — 56px / w500 / lh 56px
- **display-lg:** `Inter Tight` — 48px / w500 / lh 48px
- **caption:** `Inter` — 14px / w400 / lh 21px
- **display-md:** `Inter Tight` — 32px / w500 / lh 36px / ls 1px
- **display-sub-lg:** `Inter` — 48px / w500 / lh 49.92px
- **display-sub-md:** `Inter` — 32px / w400 / lh 40px

## Shapes, Elevation & Component Signature
- **Corner Radii:** none: `0px`, sm: `6px`, md: `12px`, pill: `9999px`, full: `9999px`.
- **Tokens**: `{spacing.xxs}` 2 px · `{spacing.xs}` 4 px · `{spacing.sm}` 8 px · `{spacing.md}` 12 px · `{spacing.lg}` 16 px · `{spacing.xl}` 24 px · `{spacing.2xl}` 32 px ·...
- **Section padding**: bands use `{spacing.4xl}` 64 px top/bottom.
- Background `{colors.primary}`, text `{colors.on-primary}` (warm white), label `{typography.button-md}`, padding `{spacing.md} {spacing.xl}`, shape `{rounded.md}` 12 px.
- Background `{colors.ink}`, text `{colors.on-primary}`, same typography / padding / shape.

## Do & Avoid
- Reserve `{colors.primary}` accent orange for every primary CTA. The saturated orange IS the conversion signature.
- Keep canvas WARM — `{colors.canvas}` `#fffefb` cream, not pure white. The temperature is the brand voice.
- Set hero headlines in `{typography.display-xl}` Degular Display weight 500. Sentence-case, no uppercase.
- Pair Degular Display (hero, eyebrow) with Inter (everything else). Two faces, two roles.
- Use `{rounded.md}` 12 px for buttons + cards. The middle radius is the brand's signature.
