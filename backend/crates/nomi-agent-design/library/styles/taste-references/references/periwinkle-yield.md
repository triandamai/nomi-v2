# Taste Card: Periwinkle Yield
- **Archetype:** soft-consumer | **Mode:** hybrid | **Density:** airy| **Vibe:** plush consumer fintech washed in soft lavender mist, crisp white 32px cards, and obsidian contrast slabs
- **Best For:** consumer fintech apps, savings & treasury platforms, digital wallets, modern financial landing pages, mobile-first product showcases

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #fafaf9;
  --taste-surface-alt: #f7f6f6;
  --taste-obsidian: #0f0f10;
  --taste-ink: #252228;
  --taste-ink-soft: #636161;
  --taste-ink-muted: #8f8e8e;
  --taste-line: rgba(37, 34, 40, 0.07);
  --taste-accent: #9391fe;
  --taste-accent-deep: #8075ff;
  --taste-accent-soft: #efeeff;
  --taste-focus: #9898ff;
  --taste-earned: #01d062;
  --taste-sans: 'Plus Jakarta Sans', 'Inter', system-ui, sans-serif;
  --taste-ui: 'Inter', system-ui, sans-serif;
  --taste-mono: 'JetBrains Mono', ui-monospace, monospace;
  --taste-radius: 32px;
  --taste-pill: 99px;
  --taste-ease: cubic-bezier(0.33, 1, 0.68, 1);
  --taste-ease-out: cubic-bezier(0.19, 1, 0.22, 1);
}
```

## 5 Numeric Craft Rules
1. Display headlines use `Plus Jakarta Sans` 600 at `48–56px` (`1.08` line-height, `-0.03em` tracking); body copy sits at `16px/1.50` (`-0.011em` tracking).
2. Hold a 70/18/12 surface rhythm: `70%` pure white `#ffffff` and warm off-white `#fafaf9`, `18%` deep `#0f0f10` obsidian contrast slabs, and `12%` periwinkle mist (`#9391fe` / `#efeeff`).
3. Frame every major section inside a `32px`-radius card with a `1px solid rgba(37, 34, 40, 0.06)` hairline; pair with `99px` full-pill buttons and `36px` pill inputs.
4. Center the hero text stack across `55%` of the frame width above a `31%`-opacity lavender bottom wash (`#998dff` → `#ca8cff` → `#efedff`) with a cropped mobile preview rising from the lower edge.
5. Keep motion fluid and restrained: `150ms ease` hover transitions, `350ms cubic-bezier(0.33, 1, 0.68, 1)` vertical digit rolls, and a `1600ms` `#01d062` live-yield pulse (`opacity 1 → 0.25`, `scale 1 → 0.85`).

## Typography & Open-License Swaps
- **Primary Display & Body:** `Plus Jakarta Sans` (400, 500, 600, 700) — warm geometric counters with tight display tracking (`-0.03em`) and clean tabular numerals.
- **UI & Micro-Labels:** `Inter` (400, 500, 600) — neutral clarity for navigation links, pills, and captions (`12–14px`).
- **Live Numeric Rates:** `JetBrains Mono` (400, 500) — crisp monospace alignment for ticking balances and APY readouts.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
1. **Top Navigation:** Single crisp bar on `#ffffff` — minimal geometric arch mark left, 4 quiet `#636161` text links (`14px`) + one solid `#252228` full-pill CTA (`99px` radius) right.
2. **Periwinkle Mist Hero Card:** Large `32px`-radius white container (`1px` subtle plum-gray hairline) with a soft bottom-weighted radial/linear lavender glow (`rgba(153, 141, 255, 0.31)` fading to pure `#ffffff` at the top third).
3. **Centered Stack + Cropped Device:** Small periwinkle squircle app badge (`24px`), tight centered display headline, 1-line soft subtitle, dual `99px` pills (`#9391fe` primary + `#efeeff` tinted secondary), and a dark-bezel phone frame anchored to the bottom edge showing a bold tabular balance, pulsing `#01d062` earned line, and rounded periwinkle gradient bars.
4. **Cadence Below:** Alternate spacious `#ffffff` 32px metric/form cards (big `#9391fe` numbers separated by hairlines) with dramatic `#0f0f10` obsidian 32px slabs featuring frosted `backdrop-filter: blur(12px)` glass pills.

## Avoid
Sharp `0px` corners, heavy multi-layer drop shadows, high-saturation neon cyberpunk gradients, cramped data tables, uppercase body copy, cluttered multi-row headers, or competing accent colors outside periwinkle and live-earned green.
