---
name: video-composition
description: "How a video works in Nomi for kind: video previews and MP4 export: the root element's data attributes, deterministic window.__nomiSeek(t_ms), CSS @keyframes or WAAPI, and the areas each app covers on the screen."
license: "Written for Nomi"
source: "Nomi Design Library and backend/crates/nomi-render/src/video.rs"
---
# Video Composition (Nomi Runtime)

Read this before every `save_preview` with `kind: "video"`. Nomi renders the HTML composition frame by frame in headless Chromium and encodes it to MP4 with `ffmpeg`.

## Runtime contract
1. **One self-contained `index.html`** (inline `<style>` and `<script>`) with a root element that has `data-composition-id`, `data-start="0"`, `data-width`, `data-height` and `data-duration` in seconds, e.g. `data-composition-id="main" data-start="0" data-width="1080" data-height="1920" data-duration="12"`. `save_preview` rejects a video without them.
2. **Deterministic seeking with `window.__nomiSeek(t_ms)`**, with CSS `@keyframes`, WAAPI (`element.animate(...)`) or plain maths from `t_ms`.
   - The renderer calls `window.__nomiSeek(t_ms)` at every frame (`0, 33.3, 66.7... ms`) and pauses and seeks `document.getAnimations()`.
   - Clamp `t_ms` to `[0, DURATION_MS]` and compute each scene from it. Never use `setTimeout`, `setInterval` or `Date.now()`: the export would freeze.
3. **Play by itself in a browser:** a `requestAnimationFrame` loop calling `renderAt(elapsed % DURATION_MS)` until `window.__nomiSeek` is called from outside.
4. Pictures come from `_images/...`. No external files, `<template>` scene loaders or GSAP (its licence isn't cleared for Nomi).
5. The frame at `0ms` is the cover, so it already shows content.

## Canvas sizes and the areas an app covers
The app that shows the video puts its own buttons and text over these edges, so words there can't be read:

| Format | Canvas | Covered (`top / right / bottom / left`) |
|---|---|---|
| **9:16 Reels, TikTok, Shorts** | `1080 x 1920` | `260px / 140px / 380px / 72px` |
| **16:9 YouTube** | `1920 x 1080` | `96px / 120px / 96px / 120px` |
| **1:1 feed** | `1080 x 1080` | `84px / 84px / 84px / 84px` |
