---
name: video-hyperframes-composition
description: "Exact HTML/CSS/WAAPI video composition contract for Nomi: runtime links, [data-start]/[data-duration] scenes, CSS @keyframes / WAAPI seeking, _images/ media, and screenshot/MP4 pitfalls."
license: "Apache-2.0, Copyright 2026 HeyGen, Inc."
source: "https://github.com/heygen-com/hyperframes @574b5e3d3bbf526809d268a6728f9c5ce52e18bb"
---
# Nomi video composition format

> **In Nomi: link `_runtime/video/nomi-video.css` and `_runtime/video/nomi-video.js`, and animate with CSS `@keyframes`, WAAPI, or `window.__nomiRenderFrame`.** Never load GSAP (`cdn.jsdelivr.net`, etc.) — GSAP's licence is not cleared for Nomi, and offline MP4 export blocks all outbound network requests.

`index.html` is the entry composition. Headless Chromium loads `index.html?render=1`, calls `window.__nomiSeek(t_ms)` for every frame at `data-fps`, waits for `document.fonts.ready`, and captures PNGs into `ffmpeg` (`libx264`). `screenshot_preview` inspects the exact same sought keyframes.

## Minimal valid skeleton (`index.html`)

```html
<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Es Kopi Pandan Launch</title>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&family=Plus+Jakarta+Sans:wght@400;600;700&display=swap" />
  <link rel="stylesheet" href="_runtime/video/nomi-video.css" />
  <style>
    :root {
      --bg: #FAF7F2;
      --ink: #181615;
      --accent: #B5532A;
      --font-display: 'Instrument Serif', serif;
      --font-sans: 'Plus Jakarta Sans', sans-serif;
    }
    .scene {
      inset: 0;
      padding: 120px 88px;
      display: flex;
      flex-direction: column;
      justify-content: center;
      background: var(--bg);
      color: var(--ink);
      font-family: var(--font-sans);
    }
    .hero-title {
      font: 400 108px/0.98 var(--font-display);
      letter-spacing: -0.02em;
      margin: 0;
      animation: riseIn 0.7s cubic-bezier(0.16, 1, 0.3, 1) 0.1s both;
    }
    @keyframes riseIn {
      from { opacity: 0; transform: translateY(36px); }
      to { opacity: 1; transform: translateY(0); }
    }
  </style>
</head>
<body>
  <div id="root" data-composition-id="main" data-start="0" data-duration="10" data-width="1080" data-height="1920" data-fps="30">
    <section id="scene-hook" class="clip scene" data-title="Hook" data-start="0" data-duration="3.5">
      <h1 class="hero-title">Pagi yang tenang, kopi yang jujur.</h1>
    </section>
    <section id="scene-cta" class="clip scene" data-title="CTA" data-start="3.5" data-duration="6.5">
      <img src="_images/kopi-hero.jpg" alt="" style="position:absolute;inset:0;width:100%;height:100%;object-fit:cover;" />
      <h2 class="hero-title" style="position:relative;color:#fff;">Jl. Prawirotaman · Rp 26.000</h2>
    </section>
  </div>
  <script src="_runtime/video/nomi-video.js"></script>
</body>
</html>
```

## Contract rules

1. **Root attributes:** Keep `data-composition-id`, `data-start="0"`, `data-duration` (seconds), `data-width`, `data-height`, and `data-fps` on `#root`. Include `<meta name="viewport" ...>` so preview manifests pass cleanly.
2. **Runtime links:** Always link `<link rel="stylesheet" href="_runtime/video/nomi-video.css" />` in `<head>` and `<script src="_runtime/video/nomi-video.js"></script>` at the end of `<body>`. Do not duplicate `<script>` runtime code inline.
3. **Scene windows (`[data-start]`, `[data-duration]`):** Give each timed `.clip` scene `id`, optional `data-title`, `data-start="<sec>"`, and `data-duration="<sec>"`. `nomi-video.js` automatically shows/hides clips over `[start, start + duration)` and keeps the final frame visible at `t = data-duration` when the last clip reaches the end.
4. **Animations:**
   - **CSS `@keyframes`:** Prefer `animation: name 0.6s cubic-bezier(0.16, 1, 0.3, 1) 0.15s both;` inside a scene with `data-start`. `nomi-video.js` seeks child animations relative to the parent scene's `data-start` automatically (`tMs - sceneStartMs`), pauses them for CDP, and sets exact `currentTime`.
   - **Custom seekable canvas/JS:** Implement `window.__nomiRenderFrame = (tMs, tSec) => { ... }` to draw deterministic procedural shapes or staggered WAAPI states at any `tMs`. Never use `setInterval`, `setTimeout`, `Date.now()`, unseeded `Math.random()`, `repeat: Infinity`, or CSS `transition` (transitions run on wall clock and fail frame capture).
5. **Images & fonts:**
   - Use `_images/<file>` from `generate_image` (relative paths with no leading `/`). Always set `width` and `height` + `object-fit: cover` (photos) or `contain` (UI/logos). Never use placeholder `example.com` URLs or base64 blobs.
   - Link Google Fonts via standard `https://fonts.googleapis.com/css2?family=...` `<link>` in `<head>`; `nomi-render` strips the external URL and injects cached local `@font-face` files offline before launch.
6. **File modularity:** Keep everything self-contained in `index.html` (plus optional `.css` / `.js` files referenced relatively in the same version). Never use `<template>` HTML mounts, `data-composition-src`, or `npx hyperframes` CLI instructions — those do not exist in Nomi.

## Common bugs caught by `screenshot_preview`

| Diagnostic | Cause | Fix |
|---|---|---|
| All 5 keyframes identical | No CSS `@keyframes` / WAAPI or no `[data-start]` scene changes across duration | Add staggered `[data-start]` clips and CSS `@keyframes` with `animation-fill-mode: both` |
| Text clipped or out of 9:16 safe band | Title sits within top 220px or bottom 280px of 1080×1920, or outside 80% safe inset | Add generous padding (`padding: 240px 88px 300px` on 9:16; `96px 112px` on 16:9) |
| Blank frame or `Broken image` | Wrong `_images/...` filename, or missing closing scene window leaving a gap | Match exact `_images/<file>` path returned by `generate_image`; ensure contiguous `data-start` windows |

Adapted from hyperframes (Apache-2.0, HeyGen). Changed: rewritten for Nomi's `_runtime/video/nomi-video.js` Chromium+ffmpeg renderer.
