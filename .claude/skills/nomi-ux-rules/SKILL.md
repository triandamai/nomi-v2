---
name: nomi-ux-rules
description: Nomi's product, design and honesty rules for any screen, flow, state or UI copy. Preloaded into ux-lead, pen-designer and ui-engineer. Use whenever reviewing, designing or building anything a Nomi user can see.
user-invocable: false
---

# Nomi UX rules

## Who we design for
Indonesian builders, freelancers, UMKM owners and non-coders. Technical users read
English UI without friction and distrust marketing polish. Non-coders need every
error to say what happened and what to do next, in plain words.

## The promise
A serious tool, and your work belongs to you. Never "magic".

## Visual rules (checkable)
- **Code is the source of truth** for tokens, primitives, motion, and accessibility (`frontend-new/src/lib/ds/INDEX.md` and `.claude/skills/design-system/SKILL.md`).
- **Minimal, modern, agentic aesthetic** (T3 Code / OpenCode speed and calm): thread-first canvas, collapsible rails, generous whitespace (`>= 2×` gap between groups vs. within groups) instead of heavy box-in-box divider grids.
- **Calibrated OKLCH neutrals + one brand accent (`< 10%` of screen):** dedicated warm-crisp light mode and calm obsidian charcoal dark mode (never `#000` or harsh `#FFF` glare). Verify `>= 4.5:1` WCAG AA contrast against the direct surface behind every text element.
- **Soft perceptual gradients ("Nomi Aura"):** interpolate exclusively `in oklab` or `in oklch` (never muddy `sRGB`). Allowed in four deliberate roles only: (1) Nomi Aura soft mesh backdrop on focal/hero/auth/empty surfaces (and subtle whisper wash in headers), (2) razor-thin `conic-gradient(in oklch)` active halo on the composer or status pill while the crew is actively streaming/building, (3) smooth easing scroll scrims on chat threads, and (4) balanced OKLab crew identity tints. No neon SaaS slop, no heavy glassmorphism, no 3D blobs, no emoji in UI chrome.
- **Two type families max:** Geist Sans for 98% of UI and prose (`14px` default UI, `15–16px` prose at `60–75ch`, `>= 12px` floor, `>= 16px` mobile inputs); Geist Mono strictly for `<Code>` (code blocks, diffs, terminal logs, raw technical IDs). Fraunces only for user app identity tiles.
- **Sentence case everywhere** (no ALL-CAPS section labels). Use `tabular-nums` in Geist Sans for prices (`Rp 249.000`), timestamps, counters, and tables. Smart punctuation (`…`, `’`, `“ ”`, `–`, `—`).
- **Concentric radii (`outer = inner + padding`) & 3-layer alpha shadows** for crisp card depth over any background. Lucide icons only (`1.5px` stroke), optically aligned.
- **Fast, purposeful, interruptible motion:** `0ms` frequent list hovers, `150ms` tooltips/exits, `220ms` dropdowns/tabs, `350ms` dialogs/sheets; compositor-only properties (`transform`, `opacity`, `clip-path`, `filter`); `motion-safe:` keeping opacity fades under reduced motion.
- No bento grids, no three-card triplets, no raw hex/arbitrary classes.

## Content rules
- No lorem ipsum. Indonesian context: `Rp 249.000`, `26 Jul 2026`, `bca-sep-2026.pdf`, Siti Rahayu.
- Numbers are consistent across frames of the same flow.
- Empty states say what to do next.

## Honesty rules (product-specific, never negotiable)
- Cost is always reachable. Estimate before any expensive action (big files, long runs).
- No fake progress bars. Unknown duration = elapsed time + current real step.
- Agent activity names the real tool and target: "Reading bca-sep-2026.pdf · page 4 of 12".
- The user always knows which provider and model will receive their data.
- Export/eject is never harder to find than upgrade.
- Banned in UI copy: magic, magical, effortless, "AI-powered" badge, sparkles.

## Every surface ships these states
1. Empty  2. Loading (layout skeleton)  3. Error (what, why, what to do)
4. Populated (realistic density)  5. Mobile (390 px)
Interactive elements also need: hover, focus-visible, active, disabled.
Desktop and mobile, light and dark. A flow is not done until all four exist.

## Flow completeness — the "missing part" test
For every flow, walk these and name the frame that covers each, or call it a gap:
- Entry: every way in (button, shortcut, drag, paste, deep link, mobile sheet).
- Before commit: validation, limits stated up front, cost/permission/provider shown.
- In progress: real progress, cancel, what happens if the user leaves.
- Failure: network, server, provider, permission, quota, unsupported input,
  partial success. Each with a recovery action.
- Result: success, partial result, and what the agent says about it.
- After: edit, undo, retry, delete, share, find it again later.
- Interrupts: offline, signed out, credits out, tab closed, second device.
- Access: keyboard path, focus order, screen-reader announcement for async changes.

## Pen file conventions (Nomi.pen)
- Screens: `App / <Area> / <Screen> — Dark|Light`.
- Flows: `Flow / <Area> — <Name>` (+ ` — Light`), mobile `Flow / Mobile <Area> — <Name>`.
- Each flow frame has a `Flow Header` (eyebrow, title, description) and numbered
  `Step N` frames with a caption: number / title / one-sentence rule.
- Reuse components (`Chat / *`, `Mobile / *`, `Workspace / *`, `Project / *`).
  New component only when no variant fits; name it `<Area> / <Thing> / <State>`.
- Never restyle Mario's reference frames. Extend; don't reinterpret.
