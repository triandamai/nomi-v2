# Taste Card: Crisp Pastel Bento
- **Archetype:** bento-product | **Mode:** light | **Density:** balanced | **Vibe:** Sunlit hardware-minimal commerce clarity with pastel stages, split-tone headings, and floating interactive UI miniatures
- **Best For:** E-commerce SaaS suites, conversion & checkout tooling, consumer fintech apps, multi-module product launches, clean B2B product showcases

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f6f6f7;
  --taste-tint-lavender: #e9e6f2;
  --taste-tint-slate: #e4e8f2;
  --taste-tint-sage: #e4eae8;
  --taste-ink: #111112;
  --taste-ink-soft: #5d5e63;
  --taste-ink-muted: #6f7075;
  --taste-line: #dedee0;
  --taste-line-soft: #ededee;
  --taste-accent: #2a5fc4;
  --taste-pos: #1f7a37;
  --taste-sans: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
  --taste-brand: 'Outfit', 'Inter', sans-serif;
  --taste-mono: ui-monospace, SFMono-Regular, Menlo, monospace;
  --taste-radius: 14px;
  --taste-radius-card: 20px;
  --taste-ease: cubic-bezier(0.22, 0.61, 0.36, 1);
  --taste-spring: cubic-bezier(0.2, 0.7, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. Split-tone Inter headings shift from `#111112` to `#6f7075` mid-phrase at `40px–52px`, weight `500–600`, tracking `-0.03em`, leading `1.08–1.15`.
2. Hero pairs a `42%` left editorial column with a `58%` browser mockup + floating KPI card on a `#f6f6f7` stage with `104px` section rhythm.
3. Asymmetric bento cards (`1.32fr / 1fr`, `20px` radius) use low-saturation pastel fills (`#e9e6f2`, `#e4e8f2`, `#e4eae8`) to frame crisp `#ffffff` UI widgets (`14px` radius, 3-layer soft elevation shadow).
4. Full-pill `999px` buttons pair solid `#111112` primaries (`hover #262629`) with `1px #dedee0` inset secondaries; `#2a5fc4` marks progress bars and rotating display emphasis, `#1f7a37` marks savings and sparklines.
5. Motion stays restrained: `150ms ease` state shifts and `6s` stepped `64px` vertical highlight loops using `cubic-bezier(0.2, 0.7, 0.2, 1)` with tabular numerals throughout.

## Typography & Open-License Swaps
- **UI & Display:** `Inter` (`400, 500, 600, 700`) — tight negative tracking (`-0.03em` display, `-0.013em` body), `font-variant-numeric: tabular-nums` on all prices and metrics.
- **Wordmark Accent:** `Outfit` (`500, 600, 700`) — geometric rounded wordmark only.
- **Swaps:** Both families are open-license Google Fonts matching the measured variable faces directly.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
Build a `#f6f6f7` hero stage containing a `42% / 58%` split. On the left, stack a 3-tone display headline (`#111112` lead, `#6f7075` continuation, `#2a5fc4` closing emphasis), a `16.5px–19px` `#5d5e63` lead sentence, a solid `#111112` pill CTA next to an outlined `#ffffff` pill, and a 3-part inline trust row (`<b>` bold lead + muted tail). On the right, place a `14px`-radius browser frame with a dimmed product backdrop on the left `38%` and an open `#ffffff` cart drawer on the right `62%` (progress bar + savings row + full-width `#111112` checkout button), flanked by a floating `14px`-radius KPI card showing a tabular dollar total, a `#1f7a37` polyline sparkline, and 3 color-coded attribution dots. Below the fold, transition to pure `#ffffff` ground with asymmetric `20px`-radius pastel bento tiles cradling floating UI miniatures above `38px` colored squircle app icons (`10px` radius).

## Avoid
- Outer drop shadows on the pastel bento containers (shadows belong only on the floating white UI widgets inside them)
- Dark-mode neon glows, saturated background fills, or glossy gradients
- All-caps wide-tracked headings or sharp `0px` rectangular buttons
- Dense text paragraphs without floating UI proof alongside them
