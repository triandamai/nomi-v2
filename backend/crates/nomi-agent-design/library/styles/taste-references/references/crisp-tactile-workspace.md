# Taste Card: Crisp Tactile Workspace
- **Archetype:** bento-product | **Mode:** light | **Density:** balanced| **Vibe:** daylight-bright, Mac-native SaaS precision with hairline shadows and one warm vermilion spark
- **Best For:** Collaborative SaaS workspaces, async productivity tools, developer utilities, calm editorial product launches

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f5f5f5;
  --taste-paper: #fffdf9;
  --taste-ink: #171717;
  --taste-ink-soft: #737373;
  --taste-ink-muted: #a3a3a3;
  --taste-espresso: #451a03;
  --taste-amber-soft: #fef3c7;
  --taste-line: rgba(0, 0, 0, 0.10);
  --taste-accent: #fb432c;
  --taste-accent-grad: linear-gradient(to left top, #fb432c, #ff591e);
  --taste-sans: 'Inter', system-ui, sans-serif;
  --taste-mono: 'JetBrains Mono', ui-monospace, monospace;
  --taste-radius: 12px;
  --taste-radius-pill: 9999px;
  --taste-ease: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## 5 Numeric Craft Rules
1. Display `Inter` 700 at `52px/1.05` (`-0.035em` tracking); section headings `600` at `29px/1.20` (`-0.017em`), always sentence case.
2. Keep `#ffffff` ground at ~68% and `#171717` ink dominant; hold the vermilion gradient (`#fb432c` → `#ff591e`) under 3% visual area.
3. Pair `1px solid rgba(0,0,0,0.10)` hairlines with `9999px` pill controls, `12px` card radii, and an inset `1px #ffffff` top highlight on tactile buttons.
4. Center hero/editorial copy in a `672px` column separated by `64px–96px` vertical rhythm, contrasting with tight `8px–12px` spacing inside `88%`-width app frames.
5. Limit interaction motion to snappy `100ms cubic-bezier(0.4,0,0.2,1)` color/border/opacity transitions and a quiet `2s` presence pulse.

## Typography & Open-License Swaps
- **Primary UI & Display:** `Inter` (400, 500, 600, 700) — open-license Google Font match.
- **Metadata & Memo Kickers:** `JetBrains Mono` (400, 500) — clean swap for `ui-monospace`.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
Stack two slim centered announcement pills (`9999px` radius: one crisp white tactile pill with a dark `NEW` tag, one vermilion gradient pill) directly above a tight-tracked two-line sentence-case headline (`52px`) and muted `22px` subhead. Anchor the fold with a wide 3-column macOS-framed product preview (`12px` top radius, multi-layer soft drop shadow, `1px` hairline border) flanked on left and right edges by subtle warm orange/amber painterly brushstroke accents bleeding off the viewport. Follow below with a 3-layer stacked post preview card (`#ffffff` top card over two inset peek-out edges) and a warm `#fffdf9` editorial memo surface in `#451a03` ink.

## Avoid
Heavy dark drop shadows, multi-accent rainbow palettes, wide all-caps headlines, bouncy spring animations, cluttered hero backgrounds, or low-contrast grey-on-grey body text.
