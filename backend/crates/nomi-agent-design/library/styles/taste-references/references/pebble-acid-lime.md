# Taste Card: Pebble & Acid Lime
- **Archetype:** soft-consumer | **Mode:** light | **Density:** balanced| **Vibe:** Crisp white-ground enterprise SaaS softened by 40px pebble card radii, warm obsidian ink, and a high-energy split lime accent system.
- **Best For:** SaaS pricing pages, B2B product marketing, plan comparison matrices, self-serve onboarding flows, and modern customer-operations platforms.

## Measured Tokens (`:root`)
```css
:root {
  --taste-ground: #ffffff;
  --taste-surface: #f3f3f2;           /* #11110d at 5% over white */
  --taste-ink: #11110d;               /* warm obsidian charcoal */
  --taste-ink-soft: #575752;
  --taste-line: rgba(17, 17, 13, 0.11);
  --taste-line-strong: rgba(17, 17, 13, 0.47);
  --taste-accent: #d1f470;            /* electric lime button fill */
  --taste-accent-ink: #70a32a;        /* readable leaf green for display text */
  --taste-shadow-featured: 0 24px 36px 0 rgba(0, 0, 0, 0.16);
  --taste-sans: 'DM Sans', system-ui, sans-serif;
  --taste-radius-card: 40px;
  --taste-radius: 16px;
  --taste-radius-chip: 4px;
  --taste-radius-pill: 100px;
  --taste-ease: cubic-bezier(0.7, 0, 0.3, 1);
}
```

## 5 Numeric Craft Rules
1. **Pebble card geometry:** Standard cards sit flush on `#f3f3f2` with `40px` corner radii and zero shadow; the promoted tier flips to `#ffffff` with a `2px solid #11110d` stroke and `0 24px 36px rgba(0,0,0,0.16)` elevation.
2. **Split lime discipline:** Use `#d1f470` strictly as a fill on `16px`-radius primary CTAs paired with `#11110d` ink; use `#70a32a` for highlighted phrases inside `42px/1.15` headings so white-ground contrast stays legible.
3. **Neutral zero-tracking type:** Keep letter-spacing at `0` across `42px` (`500`) display headlines, `24px` (`500`) card titles, `16px/1.45` (`400`) body copy, and `14px/1.40` (`400`) feature lists inside a `1150px` grid with `88px` section rhythm.
4. **Tiered corner hierarchy:** Pair `100px` full-pill segmented switchers and dark `MOST POPULAR` badges with `16px` squircle buttons and crisp `4px` inline capability chips stroked at `1px #11110d @47%`.
5. **Two-speed motion grammar:** Snap button and nav hover fills instantaneously in `100ms linear`, while animating `2px` underline gap-wipes and border shifts smoothly over `600ms cubic-bezier(0.7, 0, 0.3, 1)`.

## Typography & Open-License Swaps
- **Primary face:** `DM Sans` (weights `400`, `500`, `600`, `700`) — clean geometric-humanist sans with neutral `0em` tracking and warm proportions that preserve scannable density across multi-column tables.
- **Weight map:** `700` for price numerals, `600` for CTAs/tabs/subheads, `500` for `42px` section headings and `24px` card titles, `400` for body copy and dotted-underline feature items.

## Signature Moment Recipe (How Sora Recreates It in `.pen` / HTML)
Build a centered hero pricing matrix over pure `#ffffff`:
1. Place a `100px`-radius `#f3f3f2` segmented pill switcher above a centered two-tone `42px` (`500`) headline whose final phrase switches from `#11110d` to `#70a32a`.
2. Lay out 3–4 equal columns (`16px` gap) of `40px`-radius `#f3f3f2` pebble cards containing a `24px` title, short `14px` summary, bold `$XX` + `14px` billing unit, a stacked `#d1f470` (`16px` radius) primary CTA and `1px rgba(17,17,13,0.47)` secondary CTA, a `1px` hairline divider, and dotted-underlined feature rows tagged with tiny `4px`-radius sparkle-AI badges.
3. Promote the recommended column by flipping its fill to `#ffffff`, wrapping it in `2px solid #11110d`, adding `0 24px 36px rgba(0,0,0,0.16)`, and centering a `#11110d` uppercase `MOST POPULAR` pill overlapping the top border by `-13px`.

## Avoid
- Sharp `0–8px` card radii that erase the tactile pebble personality
- Setting `#d1f470` acid lime as text color on `#ffffff`
- Applying drop shadows to non-featured cards or add-on modules
- Negative tracking on `42px` display copy or uppercase body headings
- Decorative gradients on card backgrounds
