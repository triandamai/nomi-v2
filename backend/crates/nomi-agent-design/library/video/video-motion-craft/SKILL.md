---
name: video-motion-craft
description: "Studio-grade motion choreography for Nomi videos using window.__nomiSeek and WAAPI/CSS @keyframes: exact ease-out curves, no-bounce discipline, duration-by-size, GPU-only transforms, and 3 gold video exemplars."
license: "MIT / Apache-2.0 (adapted from Motion.Lab, Nomi DS v4 better-motion, and nomi-interface-craft)"
source: "Nomi Design Library (.claude/skills/better-motion and .claude/skills/nomi-interface-craft)"
---
# Video Motion Craft (Studio Choreography + DS v4 Motion Rules)

Read alongside `video-composition` before saving `kind: "video"`. Every video MUST expose deterministic `window.__nomiSeek(t_ms)` and animate only GPU-composited properties (`transform`, `opacity`, `clip-path`, `filter`) — never `top`/`left` or layout-thrashing properties.

## 1. Exact Motion Discipline (from `better-motion` & `nomi-interface-craft`)
- **Ease-out on entrances, never ease-in, never cartoon bounce:** Use crisp expo/quint ease-out (`cubic-bezier(0.16, 1, 0.3, 1)` or JS `1 - Math.pow(2, -10 * x)`). Exits are `20-30%` shorter and travel less distance than enters.
- **Duration follows element size:** Small badges/pills settle in `200-280ms`, display headlines rise in `360-480ms`, full-screen scene cuts cross-dissolve cleanly in `180-240ms` with overlapping windows so zero dark dead frames appear between scenes.
- **Scale shrinks as the element grows:** Hero cards/panels enter from `0.97 -> 1.0` (never `0.5 -> 1.0`), background photos drift gently with Ken Burns `scale(1.0 -> 1.08)` across the scene duration.
- **Stagger with restraint (`60-100ms`):** Stagger headline -> price/sub -> CTA by `80ms` on key reveals; keep opening frame `t = 0ms` already legible (`opacity >= 0.85`).
- **Direction shows origin:** Motion reinforces spatial continuity (upward `32-44px` editorial reveal, horizontal slide for step progression) — never random spinning or bouncing text.
- **Slow-motion verification mindset:** Inspect multiple timestamps (`10%`, `30%`, `50%`, `70%`, `90%`) via `screenshot_preview` to catch clipped right-edge text, faded-out blank frames, or unreadable contrast before presenting.

## 2. References (Read One Matching Your Video Format)
- `reels-product-promo` (12s 9:16 Indonesian F&B/product promo with instant `t=0` hook & strict `140px` right safe area)
- `saas-ui-walkthrough` (16s 16:9 dark SaaS product feature walkthrough)
- `kinetic-brand-sting` (5s 16:9 monochrome architectural brand sting)

## Out of scope
Exact safe-zone pixel insets and runtime contract live in `video-composition`.
