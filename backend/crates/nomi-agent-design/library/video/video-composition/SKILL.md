---
name: video-composition
description: "Exact Nomi video runtime contract and aspect-ratio safe zones for kind: video previews and MP4 export: deterministic window.__nomiSeek(t_ms), CSS @keyframes or WAAPI, 9:16/16:9/1:1 safe padding, instant t=0 hook, and zero GSAP."
license: "Written for Nomi"
source: "Nomi Design Library and backend/crates/nomi-render/src/video.rs"
---
# Video Composition Contract & Safe Zones (Nomi Runtime)

Read this alongside `video-motion-craft` before every `save_preview` with `kind: "video"`. Nomi renders your HTML composition frame-by-frame in headless Chromium and encodes it to MP4 via `ffmpeg`.

## 1. Runtime Contract (MUST)
1. **Write one self-contained `index.html`** (inline `<style>` and `<script>`) with a root element declaring `data-composition-id`, `data-start="0"`, `data-width`, `data-height`, and `data-duration` (in seconds, e.g. `data-composition-id="main" data-start="0" data-width="1080" data-height="1920" data-duration="12"`). `save_preview` rejects video files missing these attributes.
2. **Expose deterministic seeking via `window.__nomiSeek(t_ms)`** AND drive animations with CSS `@keyframes`, WAAPI (`element.animate(...)`), or pure deterministic math from `t_ms`.
   - Nomi's renderer calls `window.__nomiSeek(t_ms)` at every frame timestamp (`0, 33.3, 66.7... ms`) and pauses/seeks `document.getAnimations()`.
   - Inside `window.__nomiSeek(t_ms)`: clamp `t_ms` to `[0, DURATION_MS]` and compute exact scene opacity/transform deterministically from `t_ms` (never rely on `setTimeout`, `setInterval`, or wall-clock `Date.now()`).
3. **Include live preview auto-play when opened in browser:** run a clean `requestAnimationFrame` loop calling `renderAt(elapsed % DURATION_MS)` unless `window.__nomiSeek` has been called externally.
4. **Use `_images/...` for generated visuals** (from `generate_image`). Never link external CDNs or fake `assets/` paths.

## 2. Aspect Ratios & Mandatory Safe Areas (ZERO Right-Edge Clipping)
Never place headlines, prices, logos, or CTAs outside these safe zones, and ALWAYS set `max-width: 100%; overflow-wrap: break-word;` on display text inside `.safe`:

| Format | Canvas Size | Safe Padding (`top / right / bottom / left`) | Min Headline / Body Size |
|---|---|---|---|
| **9:16 Reels / TikTok / Shorts** | `1080 x 1920` | `260px / 140px (right UI icons) / 380px / 72px` | Headline `72-92px`, Body `34-44px` |
| **16:9 YouTube / Launch** | `1920 x 1080` | `96px / 120px / 96px / 120px` | Headline `72-100px`, Body `30-38px` |
| **1:1 Feed / Marketplace Ad** | `1080 x 1080` | `84px / 84px / 84px / 84px` | Headline `64-84px`, Body `28-36px` |

## 3. Continuous Payload Visibility (ZERO Dead Dark Frames)
1. **Land a readable visual hook by `t = 0.5s` (already visible at `t = 0ms`):** Frame `0ms` must already display the hero photo/stage AND legible opening headline (never start on a blank black screen waiting for a slow 1s fade).
2. **Keep commercial payload visible across `>= 80%` of the video:** Use crisp `180-240ms` cross-dissolves with overlapping scene windows (`s2.start = s1.end - 240`) so no sampled frame (`10%`, `30%`, `50%`, `70%`, `90%`) ever lands on an empty tinted gradient wash without headline, price, product name, or CTA.
3. **Hold the final CTA card for `>= 2.5s`** with high contrast (`>= 4.5:1`) showing brand name, offer/price, and location/URL clearly inside the safe zone.

## NEVER
- **NEVER import or reference GSAP** (licence not cleared for Nomi).
- **NEVER use external CLI workflows, `<template>` scene loaders, or non-existent bundled runtimes.**
- **NEVER drive scene changes with `setTimeout` or `setInterval`.**

## Out of scope
Motion easing curves, beat sheets, and gold HTML/WAAPI exemplars live in `video-motion-craft`.
