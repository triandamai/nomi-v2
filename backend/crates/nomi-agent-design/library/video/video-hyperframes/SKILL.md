---
name: video-hyperframes
description: "Read first for any video: how you plan, write, preview and inspect a Nomi motion composition for MP4 export, formats and sizes, pacing, motion, safe zones, and what breaks a headless render."
license: "Apache-2.0, Copyright 2026 HeyGen, Inc."
source: "https://github.com/heygen-com/hyperframes @574b5e3d3bbf526809d268a6728f9c5ce52e18bb"
---
# Video compositions in Nomi

Nomi turns HTML/CSS/WAAPI into H.264 MP4 video using deterministic frame capture. Headless Chromium runs `window.__nomiSeek(t_ms)` for every frame, captures a PNG screenshot, and `ffmpeg` encodes the sequence cleanly. Every visual change must therefore be a function of timeline time — never wall-clock timers, GSAP, or unseeded randomness.

## How it works in Nomi

1. Write `index.html` (plus optional `.css` / `.js` files) linking `_runtime/video/nomi-video.css` and `_runtime/video/nomi-video.js`.
2. Save the preview with `save_preview` (`kind: "video"`).
3. Inspect it with `screenshot_preview` (returns a 5-keyframe contact sheet at 0%, 25%, 50%, 75%, 95% plus motion/safe-zone/media diagnostics; pass `target: "t=2.5"` for one moment).
4. Once approved or requested, the Design Studio export endpoint renders `video.mp4` (`nomi-render`) with Google Fonts pre-cached and staged offline.

Read `video-hyperframes-composition` alongside this file for the exact markup contract. Read `references/motion.md` and `references/story-and-storyboard.md` for pacing, easing, and narrative beat structure.

## Formats and pacing

| Ask | Canvas (`data-width` × `data-height`) | Duration | Shape |
|---|---|---|---|
| Instagram Reels / TikTok promo | `1080` × `1920` (9:16) | 10–15 s | Hook in first 1s, 3–5 scenes of 2–3s, end card with clear action |
| Cafe / menu screen loop | `1920` × `1080` (16:9) | 20–45 s | One item per 5–8s, real dishes & prices, clean rhythm |
| Product / app launch video | `1920` × `1080` (16:9) or 9:16 | 15–35 s | Hook -> problem -> UI/product reveal -> proof -> CTA |
| Social feed motion card | `1080` × `1080` (1:1) or `1080` × `1350` | 6–12 s | Full-bleed imagery or bold typographic beat |
| Brand logo / mark sting | `1920` × `1080` or `1080` × `1080` | 3–6 s | Performs mark once, holds steady for final 1.5s |

- **fps:** `data-fps="30"` by default (24 for editorial film pacing; 60 only for fast UI sweeps).
- **Duration:** `data-duration` in seconds (clamped 0.5–60s).
- **Safe areas:** Keep visuals inside the 90% action-safe box and all text inside the 80% title-safe box. On vertical `1080×1920` video, keep headings and CTAs below `y = 220px` and above `y = 1640px` (`280px` from bottom) so social app UI chrome never covers text.

## Visual taste (no dark-void slop)

- **Follow Taste kinds (`taste-core`):** Cafes, bakeries, restaurants, salons, and local shops get warm real imagery (`generate_image` -> `_images/<file>`), crisp solid grounds, and editorial typography — never dark void floating blobs, neon glow, lens flares, purple-blue gradients, or particle gimmicks.
- **Software / SaaS / Fintech demos:** Lead with high-contrast framed UI panels, crisp typographic claims, subtle radial/tonal depth, and clean camera-like scale/pan choreography (`cubic-bezier(0.16, 1, 0.3, 1)`).
- **Typography & Google Fonts:** Link Google Fonts cleanly in `<head>` (Nomi pre-stages `.ttf`/`.otf` locally before offline export) with solid readable sizes (`>= 44px` titles on 1080p, `>= 28px` supporting text). Never rely on external CDN scripts (`gsap`, `lottie`, etc. — offline export blocks external JS/CSS besides pre-staged Google Fonts).
- **Images:** Call `generate_image` first and reference paths as `_images/<file>` (which both live preview and `nomi-render` MP4 export stage cleanly). Never invent `/assets/...` paths or SVG stock placeholders for photography.
- **Copy:** Max 6 words per headline line (4–5 on 9:16 Indonesian copy). Every claim holds onscreen at least `0.5s + 0.3s * word_count`; closing CTA holds at least `2s`. Real prices (`Rp 28.000`) and real venues only.
- **Audio note:** Today MP4 export encodes silent H.264 video (`nomi-render`); design visuals to stand 100% on visual storytelling and typography without requiring audio sync.

## Motion rules

- Use CSS `@keyframes` with `animation-fill-mode: both` and finite iteration counts (never `infinite`), or WAAPI `element.animate(..., { fill: 'both' })`, or a deterministic `window.__nomiRenderFrame(tMs, tSec)` callback.
- Scene containers with `data-start="<sec>"` and `data-duration="<sec>"` automatically hide outside their window and seek child CSS/WAAPI animations relative to `data-start` via `_runtime/video/nomi-video.js`.
- Use 1 hero ease (`cubic-bezier(0.16, 1, 0.3, 1)` for arrivals, `cubic-bezier(0.7, 0, 0.84, 0)` for brisk exits). Stagger related items 60–120 ms apart. Hold the end card cleanly through `t = data-duration`.

Adapted from hyperframes (Apache-2.0, HeyGen). Changed: rewritten for Nomi's `_runtime/video/nomi-video.js` Chromium+ffmpeg renderer.
