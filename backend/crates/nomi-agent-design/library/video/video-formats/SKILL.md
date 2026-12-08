---
name: video-formats
description: "Aspect ratios, safe zones, caption sizes, and hook pacing for Nomi short videos (9:16 Reels/TikTok, 16:9 YouTube/Keynote, 1:1 Feed) using window.__nomiSeek."
license: "Written for Nomi"
source: "Nomi Design Library"
---
# Video Formats & Safe Zones

## Aspect Ratios & Mandatory Safe Areas
Never place headlines, prices, logos, or CTAs outside these safe zones:

| Format | Canvas Size | Safe Padding (`top / right / bottom / left`) | Min Headline / Body Size |
|---|---|---|---|
| **9:16 Reels / TikTok / Shorts** | `1080 x 1920` | `260px / 140px (right UI icons) / 380px / 72px` | Headline `76-104px`, Body `34-44px` |
| **16:9 YouTube / Launch** | `1920 x 1080` | `96px / 120px / 96px / 120px` | Headline `72-104px`, Body `30-38px` |
| **1:1 Feed / Marketplace Ad** | `1080 x 1080` | `84px / 84px / 84px / 84px` | Headline `64-88px`, Body `28-36px` |

## MUST
1. **Land the hook by `t = 0.5s`.** Frame `0ms` must already show your visual stage (never a black screen waiting for a fade).
2. **Hold the final CTA card for >= 2.2s** so viewers can read the brand, offer, and location/URL comfortably.
3. **Ensure >= 4.5:1 caption contrast** over photography using a dark linear scrim (`rgba(0,0,0,0)` -> `rgba(0,0,0,0.8)`).
4. **Always wire `window.__nomiSeek(t_ms)`** so Nomi's MP4 exporter captures every exact frame cleanly.

## Out of scope
Motion easing and HTML code templates live in `video-motion-craft` and `video-composition`.
