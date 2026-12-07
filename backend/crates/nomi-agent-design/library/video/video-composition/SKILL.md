---
name: video-composition
description: "Exact Nomi video runtime contract for kind: video previews and MP4 export: single self-contained index.html, deterministic window.__nomiSeek(t_ms), CSS @keyframes or WAAPI, _images/ paths, and zero GSAP."
license: "Written for Nomi"
source: "Nomi Design Library and backend/crates/nomi-render/src/video.rs"
---
# Video Composition Contract (Nomi Runtime)

Read this before every `save_preview` with `kind: "video"`. Nomi renders your HTML composition frame-by-frame in offline headless Chromium and encodes it to MP4 via `ffmpeg`.

## MUST
1. **Write one self-contained `index.html`** (inline `<style>` and `<script>`) with a root element declaring `data-composition-id`, `data-start="0"`, `data-width`, `data-height`, and `data-duration` (in seconds, e.g. `data-composition-id="main" data-start="0" data-width="1080" data-height="1920" data-duration="12"`). `save_preview` rejects video files missing these attributes.
2. **Expose deterministic seeking via `window.__nomiSeek(t_ms)`** AND drive animations with CSS `@keyframes` or the Web Animations API (`element.animate(...)`).
   - Nomi's renderer calls `window.__nomiSeek(t_ms)` at every frame timestamp (`0, 33.3, 66.7... ms`) and also pauses/seeks `document.getAnimations()`.
   - Inside `window.__nomiSeek(t_ms)`: clamp `t_ms` to `[0, DURATION_MS]`, set `anim.currentTime = t_ms` on all paused animations, and toggle scene visibility deterministically from `t_ms` (never rely on `setTimeout`, `setInterval`, or wall-clock `Date.now()`).
3. **Include live preview auto-play when opened in browser:** run a clean `requestAnimationFrame` loop calling `window.__nomiSeek(elapsed % DURATION_MS)` unless `window.__nomiManualSeek` is triggered (set a flag inside `window.__nomiSeek` when called externally so the preview pauses cleanly on scrubbed frames).
4. **Use `_images/...` for generated visuals** (from `generate_image`). Never link external CDNs or fake `assets/` paths.
5. **Define clear scene timing constants** at the top of `<script>` (`SCENES = [{ id, start, end }, ...]`) so every frame from `0ms` to `DURATION_MS` has intentional content with zero accidental blank frames.

## NEVER
- **NEVER import or reference GSAP** (licence not cleared for Nomi).
- **NEVER use external CLI workflows, `<template>` scene loaders, or non-existent bundled runtimes.**
- **NEVER drive scene changes with `setTimeout` or `setInterval`** (frame-by-frame MP4 capture will miss them!).

## Out of scope
Motion easing, beat sheets, and gold HTML/WAAPI exemplars live in `video-motion-craft`; aspect-ratio safe zones live in `video-formats`.
