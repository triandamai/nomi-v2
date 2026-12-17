# Taste Card: Warm Paper Vermilion
- **Archetype:** light-editorial | **Mode:** light | **Density:** airy| **Vibe:** warm paper surfaces, espresso ink, tight grotesque display type, one razor-sharp vermilion signal
- **Best For:** Careers & culture pages, human-centered SaaS marketing, distributed team handbooks, editorial product launches

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #fffefb;        /* 49% warm paper ground */
  --taste-surface: #f8f4f0;       /* 36% warm sand alternating section */
  --taste-surface-deep: #32372c;  /* 9% deep olive contrast band */
  --taste-ink: #201515;           /* primary espresso ink */
  --taste-ink-mid: #36342e;       /* body secondary ink */
  --taste-ink-soft: #605d52;      /* captions & muted labels */
  --taste-line: #eceae3;          /* 1px hairline borders */
  --taste-stone: #c5c0b1;         /* form borders & dividers */
  --taste-accent: #ff4f00;        /* <2% signal vermilion */
  --taste-accent-hover: #c93d00;  /* darkened hover fill */
  --taste-display: 'Instrument Sans', sans-serif;
  --taste-sans: 'Inter', sans-serif;
  --taste-radius: 4px;
  --taste-radius-media: 14px;
  --taste-radius-pill: 18px;
  --taste-ease: ease;
}
```

## 5 Numeric Craft Rules
1. Display headlines use `Instrument Sans` 500 at `56px/1.00` (h1) and `48px/1.00` (h2) with `0` tracking; body uses `Inter` 400 at `16px–18px/1.50`.
2. Section backgrounds strictly alternate `#fffefb` (49% area) and `#f8f4f0` (36% area) separated cleanly without drop shadows, paired with `#201515` ink and `1px solid #eceae3` rules.
3. Vermilion `#ff4f00` stays below 2% of total page area, reserved strictly for primary `4px`-radius action buttons and the `18px`-radius header CTA pill.
4. Above-the-fold splits `46%` copy left against `54%` rounded (`14px`) media right; subsequent editorial story splits use crisp `0px`-radius imagery with `96px` vertical section spacing.
5. Micro-interactions stay understated: buttons darken `#ff4f00` → `#c93d00` in `250ms ease`, while editorial reveals fade and rise over `500ms linear`.

## Typography & Open-License Swaps
- **Display:** `Instrument Sans` 500 (open-license swap for tight geometric display grotesques) — never set looser than `1.05` line-height.
- **UI & Body:** `Inter` 400 / 500 / 600 — subheadings (`20px–28px`) use weight `600`, `1.25` leading, and `-0.025em` tracking.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
Build a clean single-row `#fffefb` navbar with a `1px #eceae3` bottom rule and a single right-aligned `#ff4f00` pill (`radius: 18px`). Directly below, set an asymmetric 2-column hero (`max-width: 1280px`, `46% / 54%` split): left column holds a `56px/1.00` tight grotesque headline, a short `16px` mission sentence, and a rectangular `4px`-radius `#ff4f00` CTA button; right column holds a warm candid visual inside a `14px`-radius frame overlaid with a centered `64px` circular frosted play button (`rgba(54, 52, 46, 0.75)` + `backdrop-filter: blur(3px)`). Immediately transition into a full-bleed `#f8f4f0` warm sand band with centered `48px` editorial copy.

## Avoid
Cool blue-grey neutrals (`#f1f5f9`), card drop shadows, gradients, rounded corners on lower editorial photos, multiple accent colors, or bouncy spring animations.
